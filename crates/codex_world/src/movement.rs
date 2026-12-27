//! Movimiento del jugador en S0: caminar, saltar y chocar con cajas rectangulares.
//!
//! Es física a mano con cajas alineadas a los ejes (AABB), sin motor de física:
//! para S0 alcanza y se entiende entera. Más adelante se compara con un motor
//! (ver el CHANGELOG y `docs/06-production/team-plan.md`).
//!
//! Unidades: píxeles del mundo (la ventana de S0 mide 960 × 540) y segundos.
//! `+y` es hacia arriba.

use crate::{
    contact,
    respawn::Dead,
    sim_view::{SCENE, SimGrid},
};
use bevy::prelude::*;
use codex_core::{Collider, Happened, Health, PLAYER_START_HEARTS, Player, Simulation, Solid};
use codex_sim::Grid;

/// Velocidad al caminar, en píxeles por segundo.
pub const WALK_SPEED: f32 = 240.;
/// Velocidad vertical inicial del salto. Con `GRAVITY` da unos 136 px de altura.
pub const JUMP_SPEED: f32 = 700.;
pub(crate) const GRAVITY: f32 = 1800.;
pub(crate) const MAX_FALL_SPEED: f32 = 900.;
/// Tope del paso de tiempo: si el juego se traba un momento, el jugador no
/// atraviesa el piso en un solo paso.
pub(crate) const MAX_STEP: f32 = 1. / 30.;
/// Tolerancia para que apoyarse sobre una caja no cuente como atravesarla.
const EPSILON: f32 = 0.001;

/// Cuánto frena la arena al caminar sobre ella (multiplica la velocidad).
pub const SAND_WALK_FACTOR: f32 = 0.6;
/// Cuánto frena el agua al caminar con el cuerpo entero sumergido (a medias, la mitad de eso).
pub const WATER_WALK_SLOW: f32 = 0.5;
/// Fracción de la gravedad que el empuje del agua anula con el cuerpo entero sumergido: queda un
/// resto que hunde de a poco si no se nada.
pub const WATER_BUOYANCY: f32 = 0.9;
/// Frenado del agua sobre la velocidad vertical (por segundo, con el cuerpo entero sumergido).
pub const WATER_DRAG: f32 = 6.;
/// Aceleración hacia arriba al nadar (mantener salto), en px/s²: la misma con poca o mucha agua.
pub const SWIM_ACCEL: f32 = 1500.;

/// Cuánto frena caminar con la arena entre 2 y 4 celdas sobre los pies («pesado», D-168). Provisorio.
pub const HEAVY_WALK_FACTOR: f32 = 0.4;
/// Cuánto frena caminar enterrado (D-167). Provisorio.
pub const BURIED_WALK_FACTOR: f32 = 0.2;
/// Fracción de la gravedad que anula la arena que rodea al cuerpo enterrado: toda. Enterrado no se
/// hunde más: se queda donde está y sale cavando (con menos de 1 se iba al fondo de la pila).
pub const SAND_BUOYANCY: f32 = 1.;
/// Frenado de la arena sobre la velocidad vertical enterrado (por segundo): es el medio espeso.
pub const SAND_DRAG: f32 = 8.;
/// Velocidad del salto corto al cavar (tocar salto enterrado), en px/s.
pub const DIG_HOP_SPEED: f32 = 260.;
/// Aceleración hacia arriba al cavar (mantener salto enterrado), en px/s²: la brazada.
pub const DIG_ACCEL: f32 = 900.;
/// Cuánto se hunde un cuerpo quieto sobre la arena, como máximo, en píxeles (menos de 2 celdas).
pub const SINK_MAX: f32 = 5.;
/// Velocidad a la que se hunde parado, en px/s.
pub const SINK_SPEED: f32 = 6.;
/// Velocidad a la que sube caminando cuando está pesado (más que lo que sube una cuesta de arena
/// a paso pesado), en px/s.
pub const HEAVY_RISE_SPEED: f32 = 120.;
/// Velocidad a la que se libera caminando: lo que sube de la arena, en px/s.
pub const FREE_SPEED: f32 = 45.;
/// Con qué rapidez, por segundo, el cuerpo sigue hacia abajo la cima de la arena al bajar una
/// pendiente (suavizado exponencial): más alto, más pegado a los escalones de 3 px.
pub const DESCENT_RATE: f32 = 14.;

/// Segundos que dura un empujón sin poder caminar.
const KNOCK_SECS: f32 = 0.3;
/// Frenado horizontal del empujón, por segundo.
const KNOCK_DRAG: f32 = 4.;

/// Un golpe que empuja: cambia la velocidad de `target` y le quita el control un momento.
#[derive(Message, Debug, Clone, Copy)]
pub struct Knock {
    pub target: Entity,
    pub impulse: Vec2,
}

/// El jugador está siendo empujado: no camina hasta que se acaba el tiempo.
#[derive(Component, Debug)]
pub struct Knockback(pub f32);

/// Dónde nace el jugador, y adonde vuelve al morir.
pub const PLAYER_START: Vec2 = Vec2::new(-400., crate::FLOOR_TOP + PLAYER_HALF.y);

/// Mitad del ancho y del alto de la caja del jugador: 36 × 87 px, el cuerpo dibujado sin el pelo, que no cuenta para el daño ([D-168](../../../docs/07-audit/decision-log.md#d-168)).
pub const PLAYER_HALF: Vec2 = Vec2::new(18., 43.5);

/// Velocidad actual en píxeles por segundo.
#[derive(Component, Default, Debug)]
pub struct Velocity(pub Vec2);

/// `true` si en el último paso el cuerpo quedó apoyado sobre algo sólido.
#[derive(Component, Default, Debug)]
pub struct Grounded(pub bool);

/// Lo que el jugador tocó en el último paso: si pisa arena y cuánto de su cuerpo está en agua.
#[derive(Component, Default, Debug, Clone, Copy)]
pub struct Footing {
    /// Está parado sobre arena.
    pub on_sand: bool,
    /// Fracción del cuerpo cubierta por agua, de 0 a 1.
    pub water: f32,
    /// Hay agua justo bajo los pies (está sobre la superficie).
    pub water_below: bool,
    /// Cuánto lo cubre la arena: superficie, pesado o enterrado.
    pub zone: contact::Zone,
    /// Cuánto se hundió en la arena parado, en píxeles (de 0 a [`SINK_MAX`]).
    pub sunk: f32,
}

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Knock>()
            .add_message::<Happened>()
            .add_systems(Startup, spawn_player)
            .add_systems(
                Update,
                (
                    apply_knock,
                    control,
                    // Empujar mueve las cajas que el jugador tiene delante antes de que él se mueva.
                    crate::push::push_objects,
                    physics,
                    // Lo agarrado se acomoda delante del jugador ya movido.
                    crate::grab::hold_in_front,
                )
                    .chain()
                    .run_if(resource_equals(Simulation::Running)),
            );
    }
}

fn apply_knock(
    mut commands: Commands,
    mut knocks: MessageReader<Knock>,
    mut bodies: Query<&mut Velocity>,
) {
    for knock in knocks.read() {
        if let Ok(mut velocity) = bodies.get_mut(knock.target) {
            velocity.0 = knock.impulse;
            commands.entity(knock.target).insert(Knockback(KNOCK_SECS));
        }
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        Player,
        Health::hearts(PLAYER_START_HEARTS),
        crate::Air::default(),
        crate::Heat::default(),
        crate::Wet::default(),
        Velocity::default(),
        Grounded::default(),
        Footing::default(),
        crate::kick::Kicker::default(),
        Collider { half: PLAYER_HALF },
        Sprite::from_color(Color::srgb_u8(255, 196, 94), PLAYER_HALF * 2.),
        Transform::from_translation(PLAYER_START.extend(1.)),
    ));
}

/// Cuánto camina de lo normal según lo que pisa: más lento sobre arena, pesado o enterrado, y con el
/// agua encima. Es el mismo para el jugador y los enemigos ([D-175](../../../docs/07-audit/decision-log.md#d-175)).
pub(crate) fn walk_factor(footing: &Footing) -> f32 {
    let ground = match footing.zone {
        contact::Zone::Buried => BURIED_WALK_FACTOR,
        contact::Zone::Heavy => HEAVY_WALK_FACTOR,
        contact::Zone::Surface if footing.on_sand => SAND_WALK_FACTOR,
        contact::Zone::Surface => 1.,
    };
    ground * (1. - WATER_WALK_SLOW * footing.water)
}

/// Traduce el teclado en velocidad: izquierda/derecha caminan (más lento sobre arena o con agua
/// encima), salta solo si hay piso y, dentro del agua, mantener salto nada hacia arriba.
#[allow(clippy::type_complexity)]
pub(crate) fn control(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut happened: MessageWriter<Happened>,
    player: Single<
        (
            Entity,
            &mut Velocity,
            &Grounded,
            &Footing,
            Has<Dead>,
            Option<&mut Knockback>,
            Option<&crate::grab::Carrying>,
        ),
        With<Player>,
    >,
) {
    let (entity, mut velocity, grounded, footing, dead, knock, carrying) = player.into_inner();
    if let Some(mut knock) = knock {
        knock.0 -= time.delta_secs();
        if knock.0 <= 0. {
            commands.entity(entity).remove::<Knockback>();
        } else {
            // Empujado: sigue de largo y se va frenando, sin caminar ni saltar.
            velocity.0.x *= (1. - KNOCK_DRAG * time.delta_secs()).max(0.);
            return;
        }
    }
    if dead {
        // Sin vida no se camina ni se salta: solo se cae donde se está.
        velocity.0.x = 0.;
        return;
    }
    let left = keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]);
    let right = keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]);
    let jump_keys = [KeyCode::Space, KeyCode::KeyW, KeyCode::ArrowUp];
    // Llevar algo en las manos lo hace caminar más lento, según lo que pese ([D-189]).
    let carry = carrying.map_or(1., |c| c.0);
    velocity.0.x = (right as i8 - left as i8) as f32 * WALK_SPEED * walk_factor(footing) * carry;
    let in_water = footing.water > 0. || footing.water_below;
    if footing.zone == contact::Zone::Buried && !in_water {
        // Enterrado se cava: un toque es un salto corto y mantener es la brazada. Siempre avanza.
        if keys.any_just_pressed(jump_keys) {
            velocity.0.y = velocity.0.y.max(DIG_HOP_SPEED);
        } else if keys.any_pressed(jump_keys) {
            velocity.0.y += DIG_ACCEL * time.delta_secs().min(MAX_STEP);
        }
    } else if (grounded.0 || in_water) && keys.any_just_pressed(jump_keys) {
        // También desde el fondo de un charco o sobre la superficie del agua (sin piso abajo): es lo
        // que permite salir por la orilla. Saltar repetido dentro del agua también sirve de brazada.
        velocity.0.y = JUMP_SPEED;
        if !in_water {
            happened.write(Happened::PlayerJumped);
        }
    } else if footing.water > 0.2 && keys.any_pressed(jump_keys) {
        // La brazada no depende de cuánto cuerpo esté sumergido: en aguas poco profundas, con medio
        // cuerpo adentro, el empuje es poco y una brazada proporcional no vencería a la gravedad.
        velocity.0.y += SWIM_ACCEL * time.delta_secs().min(MAX_STEP);
    }
}

/// Las cajas sólidas del mundo, sin contar al jugador (así las dos consultas no se pisan).
type WorldSolids = (With<Solid>, Without<Player>);

/// Mueve al jugador, lo frena contra las cajas sólidas y lo hace pisar la arena y flotar en el agua.
pub(crate) fn physics(
    time: Res<Time>,
    grid: Option<Res<SimGrid>>,
    player: Single<
        (
            &mut Transform,
            &mut Velocity,
            &mut Grounded,
            &mut Footing,
            &Collider,
        ),
        With<Player>,
    >,
    solids: Query<(&Transform, &Collider), WorldSolids>,
) {
    let (mut transform, mut velocity, mut grounded, mut footing, collider) = player.into_inner();
    let solids: Vec<(Vec2, Vec2)> = solids
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.half))
        .collect();
    let mut body = Body {
        pos: transform.translation.truncate(),
        vel: velocity.0,
        half: collider.half,
    };
    let dt = time.delta_secs().min(MAX_STEP);
    step_in_world(
        &mut body,
        &mut footing,
        &mut grounded.0,
        &solids,
        grid.as_deref().map(|g| &g.0),
        dt,
        1.,
    );
    transform.translation.x = body.pos.x;
    transform.translation.y = body.pos.y;
    velocity.0 = body.vel;
}

/// El paso de física de un cuerpo con el mundo: lo frena contra las cajas sólidas, lo hace flotar en
/// el agua, pisar la arena, hundirse y salir cavando. Lo usan el jugador y los enemigos, con el mismo
/// contacto ([D-175](../../../docs/07-audit/decision-log.md#d-175)); quien lo llama pone antes la
/// velocidad que quiere (caminar, saltar, nadar) y después lee `footing`. `water_lift` multiplica el
/// empuje del agua: 1 es el del jugador, que se hunde despacio; más de 1.1 flota.
pub(crate) fn step_in_world(
    body: &mut Body,
    footing: &mut Footing,
    grounded: &mut bool,
    solids: &[(Vec2, Vec2)],
    grid: Option<&Grid>,
    dt: f32,
    water_lift: f32,
) {
    let before = body.pos;
    let (water, before_zone) = grid.map_or((0., contact::Zone::Surface), |g| {
        let c = contact::sample(g, body.pos, body.half);
        (c.water, c.zone)
    });
    let sunk = footing.sunk;
    let was_grounded = *grounded;
    let was_on_sand = footing.on_sand;
    let buried = before_zone == contact::Zone::Buried;
    // Enterrado, el medio es la arena entera (no la fracción del cuerpo que cubre: así no se hunde
    // por la parte que asoma); el agua que haya se suma.
    let sand = if buried { 1. } else { 0. };
    let buoyancy = (water * WATER_BUOYANCY * water_lift + sand * SAND_BUOYANCY).min(1.2);
    let drag = water * WATER_DRAG + sand * SAND_DRAG;
    *grounded = step_medium(body, solids, dt, buoyancy, drag);
    *footing = Footing {
        on_sand: false,
        water,
        water_below: false,
        zone: before_zone,
        sunk,
    };
    if let Some(grid) = grid {
        // Apoyado y quieto sobre arena no cae por la gravedad: la arena lo sostiene. Si la de abajo
        // desapareció, sí cae.
        if was_on_sand && was_grounded && body.vel.y <= 0. && !buried {
            let held = Vec2::new(body.pos.x, before.y);
            if contact::sample(grid, held, body.half).sand_below {
                body.pos.y = before.y;
                body.vel.y = 0.;
            } else if let Some(drop) = contact::surroundings(
                grid,
                held,
                body.half,
                contact::STEP_UP_CELLS as f32 * SCENE.y / grid.height() as f32,
            )
            .sand_below
            {
                // Caminando cuesta abajo, la arena queda más de una celda por debajo de los pies de un
                // paso al otro: en vez de caer en el aire (y aterrizar a saltitos) baja pegado a ella,
                // suavizado, como un escalón hacia abajo.
                let alpha = 1. - (-DESCENT_RATE * dt).exp();
                body.pos.y = before.y - if drop < 0.05 { drop } else { drop * alpha };
                body.vel.y = 0.;
                // Sigue apoyado en la arena para el cuadro siguiente: si no, el paso siguiente ya
                // no se ve «caminando por la pendiente» y cae en el aire.
                *grounded = true;
                footing.on_sand = true;
            }
        }
        let mut touch = contact::sample(grid, body.pos, body.half);
        // Una pared de arena más alta que un escalón frena el paso, como una caja; enterrado no.
        if !buried && touch.lift_cells > contact::STEP_UP_CELLS && body.pos.x != before.x {
            body.pos.x = before.x;
            body.vel.x = 0.;
            touch = contact::sample(grid, body.pos, body.half);
        }
        let walking = body.vel.x.abs() > 1.;
        let cell = SCENE.y / grid.height() as f32;
        let bottom = body.pos.y - body.half.y;
        // Caer sobre la arena no entierra: aterriza sobre la cima aunque haya entrado varias celdas.
        let landing = !was_grounded && !buried && body.vel.y <= 0. && touch.lift_cells > 0;
        match (touch.zone, touch.support) {
            (_, Some(support)) if landing && support > bottom => {
                body.pos.y = support + body.half.y;
                footing.sunk = 0.;
            }
            // Superficie: se apoya en la cima exacta (K-01) y, quieto, se hunde de a poco; al caminar
            // se libera. Idempotente: parado no oscila.
            (contact::Zone::Surface, Some(support)) => {
                let still_on_top = touch.sand_below && body.vel.y <= 0.;
                footing.sunk = if still_on_top && !walking {
                    (footing.sunk + SINK_SPEED * dt).min(SINK_MAX)
                } else if walking {
                    (footing.sunk - FREE_SPEED * dt).max(0.)
                } else {
                    footing.sunk
                };
                // No se hunde más allá de lo que lo sostiene: con una capa fina de arena sobre el
                // piso, hundirse 5 px lo metía en el piso, y el choque de costado con un piso de
                // 1200 px lo mandaba al otro extremo del cuarto.
                let solid_ground = solids
                    .iter()
                    .filter(|&&(c, h)| {
                        (body.pos.x - c.x).abs() < body.half.x + h.x && c.y + h.y < body.pos.y
                    })
                    .map(|&(c, h)| c.y + h.y)
                    .fold(f32::MIN, f32::max);
                let target = (support - footing.sunk).max(solid_ground);
                footing.sunk = (support - target).max(0.);
                // Quieto y apoyado, la arena que llega (de arriba o por abajo) no lo sube (I-39):
                // solo lo baja al hundirse. Si camina o viene cayendo, sube hasta la cima.
                let may_rise = walking || !was_grounded;
                if may_rise && target > bottom {
                    // Subiendo una pendiente, la cima sube de a una celda cada tanto: un escalón chico
                    // se sigue suavizado (como al bajar); en el aire o uno grande (aterrizar) de golpe.
                    let rise = target - bottom;
                    let alpha = 1. - (-DESCENT_RATE * dt).exp();
                    body.pos.y += if !was_grounded
                        || rise > contact::STEP_UP_CELLS as f32 * cell
                        || rise < 0.05
                    {
                        rise
                    } else {
                        rise * alpha
                    };
                } else if bottom - target <= contact::STEP_UP_CELLS as f32 * cell
                    && target < bottom
                    && body.vel.y <= 0.
                {
                    // Bajando la pendiente, la cima de la arena baja de a una celda (3 px) cada tanto y
                    // seguirla de golpe hacía bajar a saltitos. Se la sigue suavizado: baja fluido, con
                    // un retraso de pocos píxeles.
                    let alpha = 1. - (-DESCENT_RATE * dt).exp();
                    let drop = bottom - target;
                    body.pos.y -= if drop < 0.05 { drop } else { drop * alpha };
                }
            }
            // Pesado: no lo sube la arena que le cae encima (I-39); al caminar se va liberando.
            (contact::Zone::Heavy, Some(support)) => {
                if walking && support > bottom {
                    body.pos.y = (bottom + HEAVY_RISE_SPEED * dt).min(support) + body.half.y;
                }
            }
            _ => {}
        }
        if touch.zone == contact::Zone::Surface && touch.support.is_none() {
            footing.sunk = 0.;
        }
        if touch.zone != contact::Zone::Buried && touch.sand_below && body.vel.y <= 0. {
            body.vel.y = 0.;
            *grounded = true;
            footing.on_sand = true;
        }
        footing.water = touch.water;
        footing.water_below = touch.water_below;
        footing.zone = touch.zone;
    }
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
#[cfg(test)]
pub fn step(body: &mut Body, solids: &[(Vec2, Vec2)], dt: f32) -> bool {
    step_in(body, solids, dt, 0.)
}

/// Como [`step`], con el cuerpo sumergido en agua en la fracción `water` (de 0 a 1): el empuje
/// anula parte de la gravedad y el agua frena la caída y la subida.
#[cfg(test)]
pub fn step_in(body: &mut Body, solids: &[(Vec2, Vec2)], dt: f32, water: f32) -> bool {
    step_medium(body, solids, dt, WATER_BUOYANCY * water, WATER_DRAG * water)
}

/// Como [`step`], dentro de un medio: `buoyancy` (de 0 a 1) es la fracción de la gravedad que anula
/// y `drag` el frenado vertical por segundo. El agua y la arena enterrada son dos medios.
pub fn step_medium(
    body: &mut Body,
    solids: &[(Vec2, Vec2)],
    dt: f32,
    buoyancy: f32,
    drag: f32,
) -> bool {
    let gravity = GRAVITY * (1. - buoyancy);
    body.vel.y -= gravity * dt;
    body.vel.y *= (1. - drag * dt).max(0.);
    body.vel.y = body.vel.y.max(-MAX_FALL_SPEED);

    // Si subía antes de resolver los choques: el primero que lo frena pone `vel.y` en cero y los
    // siguientes ya no sabrían de qué se trataba.
    let rising = body.vel.y > 0.;

    let step_x = body.vel.x * dt;
    body.pos.x += step_x;
    for &(center, half) in solids {
        if overlaps(body.pos, body.half, center, half) {
            let depth_x = body.half.x + half.x - (body.pos.x - center.x).abs();
            let depth_y = body.half.y + half.y - (body.pos.y - center.y).abs();
            // Si se mete más de lo que avanzó en este paso, no fue él quien chocó: algo se le
            // encimó (una caja que flota y sube un poco, una segunda caja recién creada, un hundimiento
            // en la arena). Se resuelve por el eje por el que menos se metió: si es el vertical, lo
            // arregla el paso vertical (lo sube sobre la caja) y no se lo empuja de costado, que con
            // una caja ancha lo mandaba lejísimos.
            let overlapped_before = depth_x > step_x.abs() + 0.5;
            if overlapped_before && depth_y < depth_x {
                continue;
            }
            // Se lo saca por el lado en el que tiene su centro: nunca cruza la caja de punta a
            // punta, ni sabiendo de qué lado venía (el primer choque deja `vel.x` en cero).
            body.pos.x = if body.pos.x < center.x {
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
            let depth_x = body.half.x + half.x - (body.pos.x - center.x).abs();
            let depth_y = body.half.y + half.y - (body.pos.y - center.y).abs();
            if depth_x < depth_y {
                // Rozó la caja por un costado (cayendo o subiendo junto a ella): se lo aparta de
                // costado. Antes lo subía sobre la caja aunque apenas la tocara, y en un salto
                // corriendo lo traía de vuelta hacia ella.
                if body.pos.x < center.x {
                    body.pos.x = center.x - half.x - body.half.x;
                    body.vel.x = body.vel.x.min(0.);
                } else {
                    body.pos.x = center.x + half.x + body.half.x;
                    body.vel.x = body.vel.x.max(0.);
                }
            } else if body.pos.y > center.y {
                // Con el centro por encima del de la caja, la pisa: aterriza sobre ella. Subiendo
                // por el borde no se le corta el salto.
                body.pos.y = center.y + half.y + body.half.y;
                if !rising {
                    grounded = true;
                    body.vel.y = 0.;
                }
            } else {
                // Con el centro por debajo, es un techo: lo frena. Antes, un cuerpo que subía y se
                // encimaba con una caja quedaba debajo de ella, hasta dentro del piso.
                body.pos.y = center.y - half.y - body.half.y;
                body.vel.y = 0.;
            }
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

    /// Visto jugando: parado sobre una caja que flota y se mueve una fracción de píxel, el cuerpo
    /// quedaba empujado hacia un costado.
    #[test]
    fn a_box_that_rises_a_little_under_the_feet_does_not_shove_the_body_sideways() {
        let mut body = body_at(0., 24. + 24. + PLAYER_HALF.y);
        for frame in 0..120 {
            let wobble = if frame % 2 == 0 { 0.3 } else { -0.2 };
            let crate_box = (Vec2::new(0., 24. + wobble), Vec2::splat(24.));
            step(&mut body, &[FLOOR, crate_box], DT);
            assert_eq!(body.pos.x, 0., "empujado de costado en el cuadro {frame}");
        }
        assert!((body.pos.y - (48. + PLAYER_HALF.y)).abs() < 1.);
    }

    #[test]
    fn walking_along_the_top_of_a_wobbling_box_does_not_snag() {
        let mut body = body_at(-10., 24. + 24. + PLAYER_HALF.y);
        for frame in 0..30 {
            let wobble = if frame % 2 == 0 { 0.3 } else { -0.2 };
            let crate_box = (Vec2::new(0., 24. + wobble), Vec2::splat(24.));
            body.vel.x = WALK_SPEED / 4.;
            step(&mut body, &[FLOOR, crate_box], DT);
        }
        assert!(body.pos.x > 0., "se trabó en x = {}", body.pos.x);
    }

    /// Visto jugando: al crear una segunda caja encima de la primera con el jugador pegado, quedaba
    /// encimado con las dos, y el primer empujón dejaba `vel.x` en cero, el segundo lo sacaba por el
    /// lado contrario y lo cruzaba de punta a punta.
    #[test]
    fn a_body_overlapping_two_boxes_is_pushed_out_the_same_side_by_both() {
        let low = (Vec2::new(32., 24.), Vec2::splat(24.));
        let high = (Vec2::new(38., 72.), Vec2::splat(24.));
        let mut body = body_at(-4., 24. + PLAYER_HALF.y + 20.);
        body.vel.x = 8. / DT;
        step(&mut body, &[FLOOR, high, low], DT);
        assert!(body.pos.x < 0., "lo cruzó al otro lado: x = {}", body.pos.x);
    }

    /// Una caja que aparece encima del jugador quieto no lo manda al otro lado del cuarto.
    #[test]
    fn a_box_that_appears_inside_a_still_body_pushes_it_out_by_its_nearest_side() {
        let boxes = [
            (Vec2::new(30., 24.), Vec2::splat(24.)),
            (Vec2::new(36., 72.), Vec2::splat(24.)),
        ];
        let mut body = body_at(0., PLAYER_HALF.y);
        step(&mut body, &[FLOOR, boxes[0], boxes[1]], DT);
        assert!(body.pos.x.abs() < 100., "x = {}", body.pos.x);
        assert!(body.pos.y >= PLAYER_HALF.y - 1., "y = {}", body.pos.y);
    }

    #[test]
    fn rising_into_a_box_from_above_its_center_does_not_end_up_under_it() {
        let crate_box = (Vec2::new(0., 24.), Vec2::splat(24.));
        let mut body = body_at(0., 48. + PLAYER_HALF.y - 7.);
        body.vel.y = 300.;
        step(&mut body, &[FLOOR, crate_box], DT);
        assert!(
            body.pos.y > 48.,
            "quedó debajo de la caja: y = {}",
            body.pos.y
        );
    }

    /// Visto jugando: corriendo y saltando, al rozar el borde de una caja lo traía de vuelta
    /// sobre ella. Rozarla por un costado lo aparta de costado, no lo sube.
    #[test]
    fn clipping_the_corner_of_a_box_while_falling_pushes_aside_instead_of_pulling_on_top() {
        let crate_box = (Vec2::new(0., 24.), Vec2::splat(24.));
        // Cae junto a la caja: se mete 2 px de ancho y 15 de alto.
        let mut body = body_at(-40., 48. + PLAYER_HALF.y - 12.);
        body.vel.y = -300.;
        body.vel.x = 240.;
        step(&mut body, &[FLOOR, crate_box], DT);
        assert!(body.pos.x <= -42. + 0.01, "x = {}", body.pos.x);
        assert!(body.pos.y < 48. + PLAYER_HALF.y - 1., "y = {}", body.pos.y);
    }

    /// Parado en el borde de una caja que sube una fracción de píxel, no se lo manda al otro lado.
    #[test]
    fn standing_near_the_edge_of_a_rising_box_is_not_sent_across_it() {
        let mut body = body_at(12., 48. + PLAYER_HALF.y);
        body.vel.x = 4. / DT;
        for frame in 0..60 {
            let wobble = if frame % 2 == 0 { 1.4 } else { -0.4 };
            let crate_box = (Vec2::new(0., 24. + wobble), Vec2::splat(24.));
            step(&mut body, &[FLOOR, crate_box], DT);
            assert!(body.pos.x >= 12., "retrocedió a x = {}", body.pos.x);
        }
    }

    #[test]
    fn walking_into_the_side_of_a_low_box_is_still_blocked() {
        let low_box = (Vec2::new(100., 12.), Vec2::new(12., 12.));
        let mut body = body_at(0., PLAYER_HALF.y);
        for _ in 0..240 {
            body.vel.x = WALK_SPEED;
            step(&mut body, &[FLOOR, low_box], DT);
        }
        assert_eq!(body.pos.x, 100. - 12. - PLAYER_HALF.x);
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
    fn water_slows_the_fall_and_sinks_slowly_instead_of_dropping() {
        let mut dry = body_at(0., 300.);
        let mut wet = body_at(0., 300.);
        for _ in 0..30 {
            step_in(&mut dry, &[FLOOR], DT, 0.);
            step_in(&mut wet, &[FLOOR], DT, 1.);
        }
        assert!(wet.vel.y > dry.vel.y, "en el agua cae más lento");
        // Con el tiempo se queda en una velocidad de hundimiento chica (no acelera sin tope).
        for _ in 0..240 {
            step_in(&mut wet, &[FLOOR], DT, 1.);
            if wet.pos.y > 150. {
                continue;
            }
        }
        let mut deep = body_at(0., 300.);
        for _ in 0..200 {
            step_in(&mut deep, &[], DT, 1.);
        }
        assert!(
            deep.vel.y > -60. && deep.vel.y < 0.,
            "velocidad de hundimiento: {}",
            deep.vel.y
        );
    }

    #[test]
    fn half_submerged_water_buoys_less_than_full_water() {
        let mut half = body_at(0., 300.);
        let mut full = body_at(0., 300.);
        for _ in 0..30 {
            step_in(&mut half, &[], DT, 0.5);
            step_in(&mut full, &[], DT, 1.);
        }
        assert!(full.vel.y > half.vel.y);
    }

    #[test]
    fn a_long_frame_does_not_tunnel_through_the_floor() {
        let mut body = body_at(0., 50.);
        body.vel.y = -MAX_FALL_SPEED;
        step(&mut body, &[FLOOR], MAX_STEP);
        assert_eq!(body.pos.y, PLAYER_HALF.y);
    }
}
