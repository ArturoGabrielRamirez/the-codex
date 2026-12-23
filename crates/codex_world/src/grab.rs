//! Agarrar y soltar con `E` ([D-189], A-PUSH): escribe `Hand::Grabbed` y `Hand::Empty` del
//! [contrato de la mano](../../../docs/05-technical/hand-contract.md) ([D-185]).
//!
//! [D-189]: ../../../docs/07-audit/decision-log.md
//! [D-185]: ../../../docs/07-audit/decision-log.md
//!
//! - **Agarrar:** con la mano vacía, `E` agarra lo [`Grabbable`] más cercano al alcance. Se agarra una
//!   sola cosa a la vez, y solo si pesa [`GRAB_MAX_WEIGHT`] o menos: lo grande se empuja.
//! - **Llevar:** lo agarrado va delante del jugador, a la altura de la cintura, y no estorba al
//!   caminar (deja de ser sólido). Caminar con peso es más lento ([`Carrying`]).
//! - **Soltar:** `E` otra vez lo deja caer donde está (cae por su peso, como todo objeto). Soltar no
//!   emite `DropInWorld`: eso es **Tirar**, desde el inventario ([D-185]).
//! - **Al morir** se suelta.
//!
//! Los botones creados todavía no se pueden agarrar: `E` ya los pulsa, y agarrarlos pide otro gesto
//! (queda por decidir). Con una caja y un botón al alcance a la vez, `E` hace las dos cosas.

use crate::{push::Weight, respawn::Dead};
use bevy::prelude::*;
use codex_core::{Collider, Hand, Player, Simulation, Solid};

/// Peso máximo de lo que se puede agarrar (de prueba, [Q-189](../../../docs/07-audit/open-questions.md)).
pub(crate) const GRAB_MAX_WEIGHT: f32 = 2.;
/// A cuánto del borde del jugador se puede agarrar algo, en píxeles.
const GRAB_REACH: f32 = 40.;
/// Cuánto se despega del piso lo que se lleva, en píxeles.
const CARRY_LIFT: f32 = 14.;
/// Cuánto frena a quien camina cada unidad de peso que lleva.
const CARRY_SLOWDOWN: f32 = 0.1;
/// Lo más lento que llega a caminar con algo en las manos, como fracción de lo normal.
const CARRY_MIN_FACTOR: f32 = 0.5;

/// Marca lo que se puede agarrar con `E`.
#[derive(Component, Debug, Clone, Copy)]
pub struct Grabbable;

/// Está en las manos del jugador: se acomoda delante de él, no cae y no estorba.
#[derive(Component, Debug, Clone, Copy)]
pub struct Held;

/// El jugador lleva algo: cuánto de su velocidad normal conserva al caminar.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Carrying(pub f32);

/// Cuánto camina de lo normal quien lleva algo de `weight`.
pub(crate) fn carry_factor(weight: f32) -> f32 {
    (1. - CARRY_SLOWDOWN * weight).clamp(CARRY_MIN_FACTOR, 1.)
}

pub struct GrabPlugin;

impl Plugin for GrabPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (grab_or_drop, sync_hand)
                .chain()
                .run_if(resource_equals(Simulation::Running)),
        );
    }
}

/// Hacia dónde mira el jugador: el dibujo mira a la derecha y se espeja al ir a la izquierda.
pub(crate) fn facing_of(sprite: &Sprite) -> f32 {
    if sprite.flip_x { -1. } else { 1. }
}

/// `E` agarra lo más cercano al alcance, o suelta lo que se lleva.
#[allow(clippy::type_complexity)]
fn grab_or_drop(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut player: Query<(Entity, &Transform, &Collider, &mut Hand, Has<Dead>), With<Player>>,
    grabbable: Query<
        (Entity, &Transform, &Collider, &Weight),
        (With<Grabbable>, Without<Held>, Without<Player>),
    >,
) {
    let Ok((player_entity, at, player_box, mut hand, dead)) = player.single_mut() else {
        return;
    };
    if dead {
        // Muerto no agarra nada: lo que llevaba se suelta.
        if matches!(*hand, Hand::Grabbed(_)) {
            *hand = Hand::Empty;
        }
        return;
    }
    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    match *hand {
        Hand::Grabbed(_) => *hand = Hand::Empty,
        Hand::Equipped(_) => {}
        Hand::Empty => {
            let origin = at.translation.truncate();
            let nearest = grabbable
                .iter()
                .filter(|(_, _, _, w)| w.0 <= GRAB_MAX_WEIGHT)
                .filter(|(_, t, c, _)| {
                    let center = t.translation.truncate();
                    let gap = (center.x - origin.x).abs() - player_box.half.x - c.half.x;
                    let vertical = (center.y - origin.y).abs() < player_box.half.y + c.half.y;
                    vertical && gap <= GRAB_REACH
                })
                .min_by(|a, b| {
                    let d = |t: &Transform| (t.translation.x - origin.x).abs();
                    d(a.1).total_cmp(&d(b.1))
                });
            if let Some((entity, _, _, weight)) = nearest {
                *hand = Hand::Grabbed(entity);
                // Lo agarrado no estorba: se saca de lo sólido mientras está en las manos.
                commands.entity(entity).remove::<Solid>().insert(Held);
                commands
                    .entity(player_entity)
                    .insert(Carrying(carry_factor(weight.0)));
            }
        }
    }
}

/// Lo que ya no está en la mano (se soltó, se murió, se despawneó) deja de estar `Held` y vuelve a
/// ser sólido; y el jugador deja de cargar.
fn sync_hand(
    mut commands: Commands,
    player: Query<(Entity, &Hand, Has<Carrying>), With<Player>>,
    held: Query<Entity, With<Held>>,
) {
    let Ok((player_entity, hand, carrying)) = player.single() else {
        return;
    };
    let grabbed = match hand {
        Hand::Grabbed(e) => Some(*e),
        _ => None,
    };
    for entity in &held {
        if Some(entity) != grabbed {
            commands.entity(entity).remove::<Held>().insert(Solid);
        }
    }
    if grabbed.is_none() && carrying {
        commands.entity(player_entity).remove::<Carrying>();
    }
}

/// Acomoda lo que se lleva delante del jugador, a la cintura. Corre después de mover al jugador.
#[allow(clippy::type_complexity)]
pub(crate) fn hold_in_front(
    player: Query<(&Transform, &Collider, &Sprite), With<Player>>,
    mut held: Query<
        (&mut Transform, &Collider, Option<&mut crate::Velocity>),
        (With<Held>, Without<Player>),
    >,
) {
    let Ok((at, player_box, sprite)) = player.single() else {
        return;
    };
    let dir = facing_of(sprite);
    for (mut transform, collider, velocity) in &mut held {
        transform.translation.x =
            at.translation.x + dir * (player_box.half.x + collider.half.x + 2.);
        transform.translation.y =
            at.translation.y - player_box.half.y + collider.half.y + CARRY_LIFT;
        if let Some(mut velocity) = velocity {
            velocity.0 = Vec2::ZERO;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FLOOR_TOP, SimViewPlugin, WorldPlugin, push::LIGHT_WEIGHT};
    use bevy::time::TimeUpdateStrategy;
    use codex_core::PhysicalBody;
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

    fn put_player(app: &mut App, x: f32) -> Entity {
        let p = player(app);
        let mut e = app.world_mut().entity_mut(p);
        e.get_mut::<Transform>().unwrap().translation =
            Vec3::new(x, FLOOR_TOP + crate::PLAYER_HALF.y, 1.);
        e.get_mut::<Sprite>().unwrap().flip_x = false;
        p
    }

    fn object(app: &mut App, x: f32, weight: f32, grabbable: bool) -> Entity {
        let half = Vec2::new(16., 16.);
        let mut e = app.world_mut().spawn((
            PhysicalBody { density: 1.5 },
            Collider { half },
            Solid,
            Weight(weight),
            Transform::from_xyz(x, FLOOR_TOP + half.y, 1.),
        ));
        if grabbable {
            e.insert(Grabbable);
        }
        e.id()
    }

    fn tap_e(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::KeyE);
        keys.clear();
        app.update();
    }

    fn hand(app: &App, p: Entity) -> Hand {
        *app.world().get::<Hand>(p).unwrap()
    }

    #[test]
    fn e_grabs_a_light_box_that_is_in_reach() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        let b = object(&mut app, -250., LIGHT_WEIGHT, true);
        app.update();
        tap_e(&mut app);
        assert_eq!(hand(&app, p), Hand::Grabbed(b));
        assert!(app.world().get::<Held>(b).is_some());
        assert!(
            app.world().get::<Solid>(b).is_none(),
            "estorba mientras se lleva"
        );
        assert!(app.world().get::<Carrying>(p).is_some());
    }

    /// Lo lejano, lo pesado y lo que no es agarrable se quedan.
    #[test]
    fn it_does_not_grab_what_is_far_heavy_or_not_grabbable() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        object(&mut app, -100., LIGHT_WEIGHT, true);
        object(&mut app, -260., GRAB_MAX_WEIGHT + 1., true);
        object(&mut app, -340., LIGHT_WEIGHT, false);
        app.update();
        tap_e(&mut app);
        assert_eq!(hand(&app, p), Hand::Empty);
    }

    /// Una sola cosa a la vez: con las manos ocupadas, `E` suelta, no agarra otra.
    #[test]
    fn e_while_carrying_drops_instead_of_grabbing_another() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        let a = object(&mut app, -258., LIGHT_WEIGHT, true);
        let b = object(&mut app, -340., LIGHT_WEIGHT, true);
        app.update();
        tap_e(&mut app);
        assert!(matches!(hand(&app, p), Hand::Grabbed(_)));
        tap_e(&mut app);
        assert_eq!(hand(&app, p), Hand::Empty);
        for e in [a, b] {
            assert!(app.world().get::<Held>(e).is_none());
            assert!(
                app.world().get::<Solid>(e).is_some(),
                "no volvió a ser sólido"
            );
        }
        assert!(app.world().get::<Carrying>(p).is_none());
    }

    /// Lo que se lleva sigue al jugador delante de él, y al soltarlo cae al piso.
    #[test]
    fn what_is_carried_follows_the_player_and_falls_when_dropped() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        let b = object(&mut app, -258., LIGHT_WEIGHT, true);
        app.update();
        tap_e(&mut app);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        for _ in 0..30 {
            app.update();
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyD);
        app.update();
        let (px, bx) = (
            app.world().get::<Transform>(p).unwrap().translation.x,
            app.world().get::<Transform>(b).unwrap().translation.x,
        );
        assert!(px > -290., "no caminó: {px}");
        assert!(
            (bx - px - 18. - 16. - 2.).abs() < 1.,
            "no va delante: {}",
            bx - px
        );
        let lifted = app.world().get::<Transform>(b).unwrap().translation.y;
        assert!(lifted > FLOOR_TOP + 16. + 5., "va por el piso: {lifted}");
        tap_e(&mut app);
        for _ in 0..60 {
            app.update();
        }
        let rest = app.world().get::<Transform>(b).unwrap().translation.y;
        assert!(
            (rest - (FLOOR_TOP + 16.)).abs() < 1.,
            "no cayó al piso: {rest}"
        );
    }

    /// Llevar peso lo hace caminar más lento.
    #[test]
    fn carrying_slows_the_player_down() {
        let walk = |carry: bool| {
            let mut app = app();
            let p = put_player(&mut app, -300.);
            if carry {
                object(&mut app, -258., GRAB_MAX_WEIGHT, true);
                app.update();
                tap_e(&mut app);
            }
            let start = app.world().get::<Transform>(p).unwrap().translation.x;
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyD);
            for _ in 0..30 {
                app.update();
            }
            app.world().get::<Transform>(p).unwrap().translation.x - start
        };
        let (free, loaded) = (walk(false), walk(true));
        assert!(
            loaded < free * 0.95 && loaded > free * 0.4,
            "libre {free}, cargado {loaded}"
        );
    }

    /// Con peso ligero se camina más rápido que con peso máximo; nunca baja del mínimo.
    #[test]
    fn the_carry_factor_is_bounded() {
        assert!(carry_factor(0.5) > carry_factor(GRAB_MAX_WEIGHT));
        assert_eq!(carry_factor(100.), CARRY_MIN_FACTOR);
        assert_eq!(carry_factor(0.), 1.);
    }

    /// Morir suelta lo que se lleva.
    #[test]
    fn dying_lets_go_of_what_is_carried() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        let b = object(&mut app, -258., LIGHT_WEIGHT, true);
        app.update();
        tap_e(&mut app);
        app.world_mut().entity_mut(p).insert(Dead);
        app.update();
        app.update();
        assert_eq!(hand(&app, p), Hand::Empty);
        assert!(app.world().get::<Held>(b).is_none());
    }
}
