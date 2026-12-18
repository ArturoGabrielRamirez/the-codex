//! Movimiento del jugador en S0: caminar, saltar y chocar con cajas rectangulares.
//!
//! Es física a mano con cajas alineadas a los ejes (AABB), sin motor de física:
//! para S0 alcanza y se entiende entera. Más adelante se compara con un motor
//! (ver el CHANGELOG y `docs/06-production/team-plan.md`).
//!
//! Unidades: píxeles del mundo (la ventana de S0 mide 960 × 540) y segundos.
//! `+y` es hacia arriba.

use bevy::prelude::*;
use codex_core::Simulation;

/// Velocidad al caminar, en píxeles por segundo.
pub const WALK_SPEED: f32 = 240.;
/// Velocidad vertical inicial del salto. Con `GRAVITY` da unos 136 px de altura.
pub const JUMP_SPEED: f32 = 700.;
const GRAVITY: f32 = 1800.;
const MAX_FALL_SPEED: f32 = 900.;
/// Tope del paso de tiempo: si el juego se traba un momento, el jugador no
/// atraviesa el piso en un solo paso.
const MAX_STEP: f32 = 1. / 30.;
/// Tolerancia para que apoyarse sobre una caja no cuente como atravesarla.
const EPSILON: f32 = 0.001;

/// Mitad del ancho y del alto del jugador (36 × 66 px de rectángulo provisional).
pub const PLAYER_HALF: Vec2 = Vec2::new(18., 33.);

/// Marca al personaje controlado por el teclado.
#[derive(Component)]
pub struct Player;

/// Velocidad actual en píxeles por segundo.
#[derive(Component, Default, Debug)]
pub struct Velocity(pub Vec2);

/// `true` si en el último paso el cuerpo quedó apoyado sobre algo sólido.
#[derive(Component, Default, Debug)]
pub struct Grounded(pub bool);

/// Caja de colisión, centrada en el `Transform` de la entidad.
#[derive(Component, Clone, Copy, Debug)]
pub struct Collider {
    /// Mitad del ancho y del alto.
    pub half: Vec2,
}

/// Marca a las entidades con `Collider` que el jugador no puede atravesar.
#[derive(Component)]
pub struct Solid;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player).add_systems(
            Update,
            (control, physics)
                .chain()
                .run_if(resource_equals(Simulation::Running)),
        );
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        Velocity::default(),
        Grounded::default(),
        Collider { half: PLAYER_HALF },
        Sprite::from_color(Color::srgb_u8(255, 196, 94), PLAYER_HALF * 2.),
        Transform::from_xyz(-250., crate::FLOOR_TOP + PLAYER_HALF.y, 1.),
    ));
}

/// Traduce el teclado en velocidad: izquierda/derecha caminan y salta solo si hay piso.
fn control(
    keys: Res<ButtonInput<KeyCode>>,
    player: Single<(&mut Velocity, &Grounded), With<Player>>,
) {
    let (mut velocity, grounded) = player.into_inner();
    let left = keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]);
    let right = keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]);
    velocity.0.x = (right as i8 - left as i8) as f32 * WALK_SPEED;
    if grounded.0 && keys.any_just_pressed([KeyCode::Space, KeyCode::KeyW, KeyCode::ArrowUp]) {
        velocity.0.y = JUMP_SPEED;
    }
}

/// Las cajas sólidas del mundo, sin contar al jugador (así las dos consultas no se pisan).
type WorldSolids = (With<Solid>, Without<Player>);

/// Mueve al jugador y lo frena contra las cajas sólidas.
fn physics(
    time: Res<Time>,
    player: Single<(&mut Transform, &mut Velocity, &mut Grounded, &Collider), With<Player>>,
    solids: Query<(&Transform, &Collider), WorldSolids>,
) {
    let (mut transform, mut velocity, mut grounded, collider) = player.into_inner();
    let solids: Vec<(Vec2, Vec2)> = solids
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.half))
        .collect();
    let mut body = Body {
        pos: transform.translation.truncate(),
        vel: velocity.0,
        half: collider.half,
    };
    grounded.0 = step(&mut body, &solids, time.delta_secs().min(MAX_STEP));
    transform.translation.x = body.pos.x;
    transform.translation.y = body.pos.y;
    velocity.0 = body.vel;
}

/// Un cuerpo para simular: posición del centro, velocidad y mitad de su caja.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub pos: Vec2,
    pub vel: Vec2,
    pub half: Vec2,
}

fn overlaps(a: Vec2, a_half: Vec2, b: Vec2, b_half: Vec2) -> bool {
    (a.x - b.x).abs() < a_half.x + b_half.x - EPSILON
        && (a.y - b.y).abs() < a_half.y + b_half.y - EPSILON
}

/// Avanza `dt` segundos aplicando gravedad y choques. Devuelve si quedó apoyado.
///
/// Cada eje se mueve y se resuelve por separado: primero `x` y después `y`.
/// Así, al chocar de costado no se pierde el movimiento vertical, y viceversa.
/// `solids` son pares (centro, mitad de la caja).
pub fn step(body: &mut Body, solids: &[(Vec2, Vec2)], dt: f32) -> bool {
    body.vel.y = (body.vel.y - GRAVITY * dt).max(-MAX_FALL_SPEED);

    body.pos.x += body.vel.x * dt;
    for &(center, half) in solids {
        if overlaps(body.pos, body.half, center, half) {
            body.pos.x = if body.vel.x > 0. {
                center.x - half.x - body.half.x
            } else {
                center.x + half.x + body.half.x
            };
            body.vel.x = 0.;
        }
    }

    let mut grounded = false;
    body.pos.y += body.vel.y * dt;
    for &(center, half) in solids {
        if overlaps(body.pos, body.half, center, half) {
            if body.vel.y <= 0. {
                body.pos.y = center.y + half.y + body.half.y;
                grounded = true;
            } else {
                body.pos.y = center.y - half.y - body.half.y;
            }
            body.vel.y = 0.;
        }
    }
    grounded
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1. / 60.;
    /// Piso ancho cuya cara superior está en y = 0.
    const FLOOR: (Vec2, Vec2) = (Vec2::new(0., -100.), Vec2::new(500., 100.));

    fn body_at(x: f32, y: f32) -> Body {
        Body {
            pos: Vec2::new(x, y),
            vel: Vec2::ZERO,
            half: PLAYER_HALF,
        }
    }

    fn settle(body: &mut Body, solids: &[(Vec2, Vec2)]) -> bool {
        let mut grounded = false;
        for _ in 0..240 {
            grounded = step(body, solids, DT);
        }
        grounded
    }

    #[test]
    fn falls_and_lands_on_the_floor() {
        let mut body = body_at(0., 300.);
        assert!(settle(&mut body, &[FLOOR]));
        assert_eq!(body.pos.y, PLAYER_HALF.y);
        assert_eq!(body.vel.y, 0.);
    }

    #[test]
    fn stays_grounded_while_standing() {
        let mut body = body_at(0., PLAYER_HALF.y);
        for _ in 0..120 {
            assert!(step(&mut body, &[FLOOR], DT));
            assert_eq!(body.pos.y, PLAYER_HALF.y);
        }
    }

    #[test]
    fn is_not_grounded_in_the_air() {
        let mut body = body_at(0., 300.);
        assert!(!step(&mut body, &[FLOOR], DT));
    }

    #[test]
    fn walking_into_a_wall_stops_at_its_face() {
        let wall = (Vec2::new(200., 100.), Vec2::new(20., 100.));
        let mut body = body_at(0., PLAYER_HALF.y);
        body.vel.x = WALK_SPEED;
        for _ in 0..240 {
            body.vel.x = WALK_SPEED;
            step(&mut body, &[FLOOR, wall], DT);
        }
        assert_eq!(body.pos.x, 200. - 20. - PLAYER_HALF.x);
    }

    #[test]
    fn walking_on_the_floor_does_not_snag_on_it() {
        let mut body = body_at(0., PLAYER_HALF.y);
        for _ in 0..60 {
            body.vel.x = WALK_SPEED;
            assert!(step(&mut body, &[FLOOR], DT));
        }
        assert!((body.pos.x - WALK_SPEED).abs() < 0.1);
    }

    #[test]
    fn jump_reaches_the_expected_height_and_comes_back() {
        let mut body = body_at(0., PLAYER_HALF.y);
        body.vel.y = JUMP_SPEED;
        let mut peak = body.pos.y;
        for _ in 0..120 {
            step(&mut body, &[FLOOR], DT);
            peak = peak.max(body.pos.y);
        }
        let height = peak - PLAYER_HALF.y;
        assert!((height - 136.).abs() < 8., "altura del salto: {height}");
        assert_eq!(body.pos.y, PLAYER_HALF.y);
    }

    #[test]
    fn hitting_a_ceiling_cancels_the_rise() {
        let ceiling = (Vec2::new(0., 180.), Vec2::new(500., 20.));
        let mut body = body_at(0., PLAYER_HALF.y);
        body.vel.y = JUMP_SPEED;
        for _ in 0..20 {
            step(&mut body, &[FLOOR, ceiling], DT);
        }
        assert!(body.pos.y + PLAYER_HALF.y <= 160. + EPSILON);
        assert!(body.vel.y <= 0.);
    }

    #[test]
    fn lands_on_top_of_a_box() {
        let crate_box = (Vec2::new(0., 48.), Vec2::splat(48.));
        let mut body = body_at(0., 300.);
        assert!(settle(&mut body, &[FLOOR, crate_box]));
        assert_eq!(body.pos.y, 96. + PLAYER_HALF.y);
    }

    #[test]
    fn a_long_frame_does_not_tunnel_through_the_floor() {
        let mut body = body_at(0., 50.);
        body.vel.y = -MAX_FALL_SPEED;
        step(&mut body, &[FLOOR], MAX_STEP);
        assert_eq!(body.pos.y, PLAYER_HALF.y);
    }
}
