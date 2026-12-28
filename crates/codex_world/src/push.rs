//! Peso y empuje de objetos ([D-189], A-PUSH): lo liviano se empuja fácil, lo pesado cuesta y algunas
//! cosas no se mueven; varias cajas juntas suman su peso hasta que ya no se pueden mover.
//!
//! [D-189]: ../../../docs/07-audit/decision-log.md
//!
//! - **Empujar:** caminar contra un objeto con [`Weight`] lo mueve. Las cajas que se tocan en fila se
//!   empujan juntas y suman el peso. Con peso total `p`, el jugador y la fila avanzan a
//!   `1 − p / PUSH_LIMIT` de la velocidad con la que caminaría; desde `PUSH_LIMIT` no se mueve.
//!   Sobre la arena o con agua encima ya camina más lento, y el objeto va con él.
//! - **Deslizarse:** un objeto con velocidad lateral (una patada se la da) avanza y se frena solo, y
//!   se detiene contra lo que tenga delante.
//! - **Tecla de prueba `F4`:** pone delante del jugador una caja liviana, un bloque pesado y un
//!   brasero que no se mueve, para probar patear, empujar y agarrar.
//!
//! Los pesos son valores de prueba ([Q-189](../../../docs/07-audit/open-questions.md)) y se ajustan
//! al probar.

use crate::{
    FLOOR_TOP, RoomObject, Velocity,
    grab::{Grabbable, Held},
    movement::MAX_STEP,
};
use bevy::prelude::*;
use codex_core::{Collider, PhysicalBody, Player, Simulation, Solid};

/// Peso total desde el que una fila de objetos no se puede empujar.
pub(crate) const PUSH_LIMIT: f32 = 6.;
/// Caja liviana de prueba.
pub(crate) const LIGHT_WEIGHT: f32 = 1.;
/// Bloque pesado de prueba: cuesta, pero se mueve.
pub(crate) const HEAVY_WEIGHT: f32 = 4.;
/// Cuánto frena el suelo a un objeto que se desliza, por segundo.
const SLIDE_FRICTION: f32 = 5.;
/// Por debajo de esta velocidad lateral se detiene.
const SLIDE_STOP: f32 = 8.;
/// Cuánto puede separar un objeto del jugador para que cuente como que lo está empujando.
const TOUCH_GAP: f32 = 3.;
/// Margen para decidir si dos cajas se superponen.
const EPSILON: f32 = 0.01;
/// Mitad del ancho de la sala: los objetos no salen de ella.
const WORLD_HALF_X: f32 = 480.;

/// Peso de un objeto, en unidades de prueba. `f32::INFINITY` es algo que no se mueve.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Weight(pub f32);

/// Cuánto de su velocidad conserva quien empuja una fila de peso total `total`: de 1 (sin peso) a 0
/// (no se mueve).
pub(crate) fn push_factor(total: f32) -> f32 {
    (1. - total / PUSH_LIMIT).clamp(0., 1.)
}

fn overlaps(a: Vec2, a_half: Vec2, b: Vec2, b_half: Vec2) -> bool {
    (a.x - b.x).abs() < a_half.x + b_half.x - EPSILON
        && (a.y - b.y).abs() < a_half.y + b_half.y - EPSILON
}

pub struct PushPlugin;

impl Plugin for PushPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                slide.run_if(resource_equals(Simulation::Running)),
                spawn_test_objects,
            ),
        );
    }
}

/// Dónde está el borde de una caja hacia `dir` y la altura que cubre.
fn edge_of(center: Vec2, half: Vec2, dir: f32) -> f32 {
    center.x + dir * half.x
}

/// Con el jugador caminando contra una fila de objetos, la mueve junto con él y lo frena según su
/// peso. Corre después de leer el teclado y antes de mover al jugador.
#[allow(clippy::type_complexity)]
pub(crate) fn push_objects(
    time: Res<Time>,
    mut player: Query<(&Transform, &Collider, &mut Velocity), With<Player>>,
    mut objects: Query<
        (Entity, &mut Transform, &Collider, &Weight),
        (With<PhysicalBody>, Without<Player>, Without<Held>),
    >,
    statics: Query<(&Transform, &Collider), (With<Solid>, Without<PhysicalBody>, Without<Player>)>,
) {
    let Ok((player_at, player_box, mut velocity)) = player.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(MAX_STEP);
    let vx = velocity.0.x;
    if vx == 0. || dt == 0. {
        return;
    }
    let dir = vx.signum();
    // La fila: cada objeto que toca al anterior, empezando por el jugador.
    let mut chain: Vec<Entity> = Vec::new();
    let mut total = 0.;
    let mut prev_center = player_at.translation.truncate();
    let mut prev_half = player_box.half;
    loop {
        let edge = edge_of(prev_center, prev_half, dir);
        let next = objects
            .iter()
            .filter(|(e, ..)| !chain.contains(e))
            .filter(|(_, t, c, _)| {
                let center = t.translation.truncate();
                let gap = (center.x - dir * c.half.x - edge) * dir;
                let vertical = (center.y - prev_center.y).abs() < c.half.y + prev_half.y - 2.;
                vertical && (-1. ..=TOUCH_GAP).contains(&gap)
            })
            .map(|(e, t, c, w)| (e, t.translation.truncate(), c.half, w.0))
            .min_by(|a, b| ((a.1.x - edge) * dir).total_cmp(&((b.1.x - edge) * dir)));
        let Some((entity, center, half, weight)) = next else {
            break;
        };
        chain.push(entity);
        total += weight;
        prev_center = center;
        prev_half = half;
    }
    if chain.is_empty() {
        return;
    }
    let factor = push_factor(total);
    velocity.0.x = vx * factor;
    if factor == 0. {
        return;
    }
    let step = velocity.0.x * dt;
    // ¿Alguno choca contra lo fijo o contra el borde de la sala al moverse?
    let blocked = chain.iter().any(|&e| {
        let Ok((_, t, c, _)) = objects.get(e) else {
            return true;
        };
        let moved = t.translation.truncate() + Vec2::new(step, 0.);
        moved.x.abs() + c.half.x > WORLD_HALF_X
            || statics
                .iter()
                .any(|(st, sc)| overlaps(moved, c.half, st.translation.truncate(), sc.half))
    });
    if blocked {
        velocity.0.x = 0.;
        return;
    }
    for e in chain {
        if let Ok((_, mut t, _, _)) = objects.get_mut(e) {
            t.translation.x += step;
        }
    }
}

/// Los objetos con velocidad lateral (una patada se la da) avanzan y se frenan solos; se detienen
/// contra lo que tengan delante.
#[allow(clippy::type_complexity)]
fn slide(
    time: Res<Time>,
    mut bodies: Query<
        (Entity, &mut Transform, &Collider, &mut Velocity),
        (With<PhysicalBody>, Without<Player>, Without<Held>),
    >,
    statics: Query<(&Transform, &Collider), (With<Solid>, Without<PhysicalBody>, Without<Player>)>,
) {
    let dt = time.delta_secs().min(MAX_STEP);
    let others: Vec<(Entity, Vec2, Vec2)> = bodies
        .iter()
        .map(|(e, t, c, _)| (e, t.translation.truncate(), c.half))
        .collect();
    for (entity, mut transform, collider, mut velocity) in &mut bodies {
        if velocity.0.x == 0. {
            continue;
        }
        let moved = transform.translation.truncate() + Vec2::new(velocity.0.x * dt, 0.);
        let hits_fixed = statics
            .iter()
            .any(|(st, sc)| overlaps(moved, collider.half, st.translation.truncate(), sc.half));
        let hits_other = others
            .iter()
            .any(|&(e, c, h)| e != entity && overlaps(moved, collider.half, c, h));
        if hits_fixed || hits_other || moved.x.abs() + collider.half.x > WORLD_HALF_X {
            velocity.0.x = 0.;
            continue;
        }
        transform.translation.x = moved.x;
        velocity.0.x *= (1. - SLIDE_FRICTION * dt).max(0.);
        if velocity.0.x.abs() < SLIDE_STOP {
            velocity.0.x = 0.;
        }
    }
}

/// `F4`: pone delante del jugador una caja liviana (se agarra y se empuja fácil), un bloque pesado
/// (se empuja, cuesta) y un brasero que no se mueve, más un bloque débil que se rompe a patadas del
/// otro lado. Placeholders de colores ([art-pending]).
///
/// [art-pending]: ../../../docs/00-overview/art-pending.md
fn spawn_test_objects(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
) {
    if !keys.just_pressed(KeyCode::F4) {
        return;
    }
    let Ok(at) = player.single() else { return };
    let side = if at.translation.x > 0. { -1. } else { 1. };
    let base = at.translation.x + side * 140.;
    let objects = [
        (
            0.,
            Vec2::new(16., 16.),
            LIGHT_WEIGHT,
            Color::srgb_u8(205, 170, 110),
            true,
        ),
        (
            120.,
            Vec2::new(24., 24.),
            HEAVY_WEIGHT,
            Color::srgb_u8(120, 120, 130),
            false,
        ),
        (
            240.,
            Vec2::new(20., 28.),
            f32::INFINITY,
            Color::srgb_u8(120, 50, 40),
            false,
        ),
    ];
    for (offset, half, weight, color, grabbable) in objects {
        let x = (base + side * offset).clamp(-440., 440.);
        let mut object = commands.spawn((
            RoomObject,
            PhysicalBody { density: 1.5 },
            Collider { half },
            Solid,
            Weight(weight),
            Sprite::from_color(color, half * 2.),
            Transform::from_xyz(x, FLOOR_TOP + half.y + 4., 1.),
        ));
        if grabbable {
            object.insert(Grabbable);
        }
    }
    // Un bloque débil de piedra (3 patadas simples, 1 piedra), del otro lado del jugador (A-DROP,
    // D-200). La caja grande que se rompe a patadas es la `WOOD_BOX_001` de la sala.
    let breakables = [(
        0.,
        Vec2::new(18., 18.),
        Color::srgb_u8(150, 150, 160),
        crate::breakable::Breakable::weak_block(codex_core::Material::Stone),
    )];
    for (offset, half, color, breakable) in breakables {
        let x = (at.translation.x - side * (140. + offset)).clamp(-440., 440.);
        commands.spawn((
            RoomObject,
            PhysicalBody { density: 1.5 },
            Collider { half },
            Solid,
            Weight(f32::INFINITY),
            breakable,
            Sprite::from_color(color, half * 2.),
            Transform::from_xyz(x, FLOOR_TOP + half.y + 4., 1.),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SimViewPlugin, WorldPlugin};
    use bevy::time::TimeUpdateStrategy;
    use codex_sim::Cell;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .add_plugins((
                WorldPlugin,
                SimViewPlugin {
                    width: 320,
                    height: 180,
                    redraw_every_frame: false,
                },
            ));
        app.update();
        // Sala limpia: sin material ni enemigos que estorben.
        let (w, h) = {
            let g = &app.world().resource::<crate::SimGrid>().0;
            (g.width(), g.height())
        };
        app.world_mut()
            .resource_mut::<crate::SimGrid>()
            .0
            .fill_rect(0, 0, w, h * 366 / 540, Cell::Empty);
        let enemies: Vec<Entity> = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<crate::enemies::Body>>()
                .iter(world)
                .collect()
        };
        for e in enemies {
            app.world_mut().entity_mut(e).despawn();
        }
        app
    }

    fn player(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<Player>>()
            .single(world)
            .unwrap()
    }

    /// Pone al jugador en el piso en `x`, mirando hacia `dir`.
    fn put_player(app: &mut App, x: f32, dir: f32) -> Entity {
        let p = player(app);
        let mut e = app.world_mut().entity_mut(p);
        e.get_mut::<Transform>().unwrap().translation =
            Vec3::new(x, FLOOR_TOP + crate::PLAYER_HALF.y, 1.);
        e.get_mut::<Sprite>().unwrap().flip_x = dir < 0.;
        p
    }

    fn crate_at(app: &mut App, x: f32, weight: f32) -> Entity {
        let half = Vec2::new(16., 16.);
        app.world_mut()
            .spawn((
                PhysicalBody { density: 1.5 },
                Collider { half },
                Solid,
                Weight(weight),
                Transform::from_xyz(x, FLOOR_TOP + half.y, 1.),
            ))
            .id()
    }

    fn x_of(app: &App, e: Entity) -> f32 {
        app.world().get::<Transform>(e).unwrap().translation.x
    }

    fn walk_right(app: &mut App, frames: usize) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        for _ in 0..frames {
            app.update();
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyD);
    }

    #[test]
    fn the_push_factor_goes_from_free_to_stuck() {
        assert_eq!(push_factor(0.), 1.);
        assert!(push_factor(LIGHT_WEIGHT) > push_factor(HEAVY_WEIGHT));
        assert!(push_factor(HEAVY_WEIGHT) > 0.);
        assert_eq!(push_factor(PUSH_LIMIT), 0.);
        assert_eq!(push_factor(f32::INFINITY), 0.);
    }

    /// Una caja liviana se mueve al caminar contra ella, y va junto al jugador.
    #[test]
    fn walking_into_a_light_box_pushes_it() {
        let mut app = app();
        let p = put_player(&mut app, -300., 1.);
        let b = crate_at(&mut app, -300. + 18. + 16. + 1., LIGHT_WEIGHT);
        app.update();
        let start = x_of(&app, b);
        walk_right(&mut app, 40);
        let moved = x_of(&app, b) - start;
        assert!(moved > 40., "casi no se movió: {moved}");
        // Sigue pegada al jugador, no quedó atrás ni se le subió encima.
        let gap = x_of(&app, b) - x_of(&app, p) - 18. - 16.;
        assert!((-1. ..=4.).contains(&gap), "se separó o se metió: {gap}");
    }

    /// Lo pesado cuesta: va más lento que lo liviano.
    #[test]
    fn a_heavy_block_is_pushed_slower_than_a_light_one() {
        let travel = |weight: f32| {
            let mut app = app();
            put_player(&mut app, -300., 1.);
            let b = crate_at(&mut app, -300. + 18. + 16. + 1., weight);
            app.update();
            let start = x_of(&app, b);
            walk_right(&mut app, 40);
            x_of(&app, b) - start
        };
        let (light, heavy) = (travel(LIGHT_WEIGHT), travel(HEAVY_WEIGHT));
        assert!(heavy > 0., "el pesado no se movió");
        assert!(heavy < light * 0.7, "liviano {light}, pesado {heavy}");
    }

    /// Algunas cosas no se mueven, y el jugador se queda contra ellas.
    #[test]
    fn something_immovable_does_not_budge() {
        let mut app = app();
        let p = put_player(&mut app, -300., 1.);
        let b = crate_at(&mut app, -300. + 18. + 16. + 1., f32::INFINITY);
        app.update();
        let start = x_of(&app, b);
        walk_right(&mut app, 40);
        assert_eq!(x_of(&app, b), start, "se movió");
        assert!(x_of(&app, p) < start - 30., "atravesó la caja");
    }

    /// Varias cajas en fila suman su peso: con pocas se mueven, con muchas ya no.
    #[test]
    fn a_row_of_boxes_adds_up_its_weight() {
        let travel = |count: usize| {
            let mut app = app();
            put_player(&mut app, -300., 1.);
            let first = -300. + 18. + 16. + 1.;
            let boxes: Vec<Entity> = (0..count)
                .map(|i| crate_at(&mut app, first + i as f32 * 33., LIGHT_WEIGHT))
                .collect();
            app.update();
            let start = x_of(&app, boxes[0]);
            walk_right(&mut app, 40);
            x_of(&app, boxes[0]) - start
        };
        let (one, three, six) = (travel(1), travel(3), travel(6));
        assert!(three > 0. && three < one, "una {one}, tres {three}");
        assert_eq!(six, 0., "seis cajas livianas se movieron: {six}");
    }

    /// No se empuja una caja contra una pared: se queda y el jugador se frena.
    #[test]
    fn a_box_against_a_wall_cannot_be_pushed_through() {
        let mut app = app();
        put_player(&mut app, 400., 1.);
        let b = crate_at(&mut app, 400. + 18. + 16. + 1., LIGHT_WEIGHT);
        app.update();
        walk_right(&mut app, 80);
        assert!(
            x_of(&app, b) + 16. <= 480.,
            "salió de la sala: {}",
            x_of(&app, b)
        );
    }

    /// Una patada le da velocidad lateral a un objeto y se frena solo.
    #[test]
    fn a_sliding_object_slows_down_by_itself() {
        let mut app = app();
        // Lejos del pedestal de la sala, que es fijo.
        let b = crate_at(&mut app, -300., LIGHT_WEIGHT);
        app.update();
        app.world_mut().get_mut::<Velocity>(b).unwrap().0.x = 300.;
        for _ in 0..90 {
            app.update();
        }
        let v = app.world().get::<Velocity>(b).unwrap().0.x;
        assert_eq!(v, 0., "no se frenó");
        let x = x_of(&app, b);
        assert!(x > -260. && x < -108., "x = {x}");
    }

    /// `F4` pone los tres objetos de prueba delante del jugador y un bloque débil del otro lado.
    #[test]
    fn the_test_key_spawns_three_objects_and_a_weak_block() {
        let mut app = app();
        put_player(&mut app, -400., 1.);
        let count = |app: &mut App| {
            let world = app.world_mut();
            world.query::<&Weight>().iter(world).count()
        };
        let before = count(&mut app);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::F4);
        app.update();
        assert_eq!(count(&mut app), before + 4);
        let world = app.world_mut();
        let weak = world
            .query::<&crate::breakable::Breakable>()
            .iter(world)
            .filter(|b| b.yields == codex_core::Material::Stone)
            .count();
        assert_eq!(weak, 1, "el bloque débil de piedra");
    }
}
