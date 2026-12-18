//! Scanner: elige qué objeto inspecciona el Hacker Mode y lo dibuja con contorno.

use crate::HackMode;
use bevy::prelude::*;
use codex_core::{Inspectable, Inspected};
use codex_world::Player;

/// Distancia máxima, en píxeles de mundo, a la que el Scanner alcanza un objeto (R-04, D-012).
/// Valor provisional: se afina jugando.
pub const SCAN_RADIUS: f32 = 280.;

/// Las claves de los objetos a `radius` o menos de `origin`, del más cercano al más lejano.
/// A igual distancia gana el `id` menor.
fn rank<K: Copy>(origin: Vec2, radius: f32, items: &[(K, Vec2, &str)]) -> Vec<K> {
    let mut near: Vec<_> = items
        .iter()
        .map(|(key, pos, id)| (origin.distance(*pos), *id, *key))
        .filter(|(distance, ..)| *distance <= radius)
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    near.into_iter().map(|(.., key)| key).collect()
}

/// Mueve `cursor` `delta` lugares con vuelta al llegar a los extremos.
fn step(len: usize, cursor: usize, delta: i32) -> usize {
    if len == 0 {
        return 0;
    }
    (cursor as i32 + delta).rem_euclid(len as i32) as usize
}

/// Objetos al alcance, del más cercano al más lejano, y cuál de ellos está seleccionado.
#[derive(Resource, Default)]
pub(crate) struct Selection {
    ranked: Vec<Entity>,
    cursor: usize,
}

pub(crate) struct ScannerPlugin;

impl Plugin for ScannerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Selection>().add_systems(
            Update,
            (
                scan.run_if(|mode: Res<HackMode>| *mode == HackMode::Closed),
                cycle.run_if(|mode: Res<HackMode>| *mode == HackMode::Open),
            ),
        );
    }
}

/// Deja `Inspected` solo en `target`. No reinserta si ya la tiene.
fn mark(
    commands: &mut Commands,
    target: Option<Entity>,
    current: &Query<Entity, With<Inspected>>,
) {
    for entity in current {
        if Some(entity) != target {
            commands.entity(entity).remove::<Inspected>();
        }
    }
    if let Some(target) = target
        && !current.contains(target)
    {
        commands.entity(target).insert(Inspected);
    }
}

/// Con el modo cerrado, marca el objeto más cercano al jugador. Sin jugador no toca nada.
fn scan(
    mut commands: Commands,
    mut selection: ResMut<Selection>,
    player: Query<&Transform, With<Player>>,
    objects: Query<(Entity, &Transform, &Inspectable)>,
    current: Query<Entity, With<Inspected>>,
) {
    let Ok(player) = player.single() else {
        return;
    };
    let items: Vec<_> = objects
        .iter()
        .map(|(entity, transform, object)| (entity, transform.translation.truncate(), object.id))
        .collect();
    let ranked = rank(player.translation.truncate(), SCAN_RADIUS, &items);
    mark(&mut commands, ranked.first().copied(), &current);
    selection.ranked = ranked;
    selection.cursor = 0;
}

/// Con el modo abierto, `←` y `→` pasan al objeto anterior o siguiente de los que había al abrir.
fn cycle(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut selection: ResMut<Selection>,
    current: Query<Entity, With<Inspected>>,
    alive: Query<(), With<Inspectable>>,
) {
    let delta = i32::from(keys.just_pressed(KeyCode::ArrowRight))
        - i32::from(keys.just_pressed(KeyCode::ArrowLeft));
    if delta == 0 {
        return;
    }
    let next = step(selection.ranked.len(), selection.cursor, delta);
    let Some(&target) = selection.ranked.get(next) else {
        return;
    };
    if next == selection.cursor || !alive.contains(target) {
        return;
    }
    selection.cursor = next;
    mark(&mut commands, Some(target), &current);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<(u32, Vec2, &'static str)> {
        vec![
            (1, Vec2::new(10., 0.), "A"),
            (2, Vec2::new(50., 0.), "B"),
            (3, Vec2::new(30., 0.), "C"),
        ]
    }

    #[test]
    fn rank_orders_by_distance() {
        assert_eq!(rank(Vec2::ZERO, SCAN_RADIUS, &items()), vec![1, 3, 2]);
    }

    #[test]
    fn rank_excludes_outside_radius_and_keeps_the_boundary() {
        let items = [
            (1, Vec2::new(SCAN_RADIUS, 0.), "A"),
            (2, Vec2::new(SCAN_RADIUS + 1., 0.), "B"),
        ];
        assert_eq!(rank(Vec2::ZERO, SCAN_RADIUS, &items), vec![1]);
    }

    #[test]
    fn rank_tie_breaks_by_id() {
        let items = [(1, Vec2::new(20., 0.), "B"), (2, Vec2::new(-20., 0.), "A")];
        assert_eq!(rank(Vec2::ZERO, SCAN_RADIUS, &items), vec![2, 1]);
    }

    #[test]
    fn step_wraps_both_ways() {
        assert_eq!(step(3, 2, 1), 0);
        assert_eq!(step(3, 0, -1), 2);
    }

    #[test]
    fn step_with_zero_or_one_item_stays() {
        assert_eq!(step(0, 0, 1), 0);
        assert_eq!(step(1, 0, -1), 0);
    }

    mod systems {
        use super::*;
        use crate::{HackMode, HackPlugin};
        use codex_core::{Inspectable, Inspected, Simulation};
        use codex_world::Player;

        fn app() -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<Simulation>()
                .add_plugins(HackPlugin);
            app
        }

        fn player(app: &mut App, x: f32) -> Entity {
            app.world_mut()
                .spawn((Player, Transform::from_xyz(x, 0., 0.)))
                .id()
        }

        fn object(app: &mut App, id: &'static str, x: f32) -> Entity {
            app.world_mut()
                .spawn((
                    Inspectable {
                        id,
                        material: "Madera",
                        hardness: 1,
                    },
                    Transform::from_xyz(x, 0., 0.),
                ))
                .id()
        }

        fn marked(app: &mut App) -> Vec<&'static str> {
            let world = app.world_mut();
            let mut ids: Vec<_> = world
                .query_filtered::<&Inspectable, With<Inspected>>()
                .iter(world)
                .map(|o| o.id)
                .collect();
            ids.sort();
            ids
        }

        fn tap(app: &mut App, keys: &[KeyCode]) {
            for key in keys {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(*key);
            }
            app.update();
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            for key in keys {
                input.release(*key);
            }
            input.clear();
        }

        /// Tres objetos en el radio, jugador en 0, y el panel abierto sobre el más cercano.
        fn open_with_three() -> App {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "A", 10.);
            object(&mut app, "B", 20.);
            object(&mut app, "C", 30.);
            app.update();
            tap(&mut app, &[KeyCode::Tab]);
            assert_eq!(*app.world().resource::<HackMode>(), HackMode::Open);
            app
        }

        #[test]
        fn scan_marks_the_nearest_object() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "NEAR", 50.);
            object(&mut app, "FAR", 100.);
            app.update();
            assert_eq!(marked(&mut app), vec!["NEAR"]);
        }

        #[test]
        fn scan_moves_the_mark_when_the_player_moves() {
            let mut app = app();
            let who = player(&mut app, 0.);
            object(&mut app, "LEFT", -100.);
            object(&mut app, "RIGHT", 100.);
            app.update();
            app.world_mut().get_mut::<Transform>(who).unwrap().translation.x = 90.;
            app.update();
            assert_eq!(marked(&mut app), vec!["RIGHT"]);
        }

        #[test]
        fn scan_clears_the_mark_when_nothing_is_in_range() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "FAR", SCAN_RADIUS + 1.);
            app.update();
            assert!(marked(&mut app).is_empty());
        }

        #[test]
        fn scan_without_a_player_leaves_marks_untouched() {
            let mut app = app();
            let e = object(&mut app, "KEPT", 0.);
            app.world_mut().entity_mut(e).insert(Inspected);
            app.update();
            assert_eq!(marked(&mut app), vec!["KEPT"]);
        }

        #[test]
        fn scan_survives_the_marked_object_despawning() {
            let mut app = app();
            player(&mut app, 0.);
            let near = object(&mut app, "NEAR", 10.);
            object(&mut app, "OTHER", 50.);
            app.update();
            app.world_mut().despawn(near);
            app.update();
            assert_eq!(marked(&mut app), vec!["OTHER"]);
        }

        #[test]
        fn scan_does_not_run_while_open() {
            let mut app = open_with_three();
            let who = app
                .world_mut()
                .query_filtered::<Entity, With<Player>>()
                .single(app.world())
                .unwrap();
            app.world_mut().get_mut::<Transform>(who).unwrap().translation.x = 1000.;
            app.update();
            assert_eq!(marked(&mut app), vec!["A"]);
        }

        #[test]
        fn arrows_cycle_while_open_and_wrap() {
            let mut app = open_with_three();
            for (key, expected) in [
                (KeyCode::ArrowRight, "B"),
                (KeyCode::ArrowRight, "C"),
                (KeyCode::ArrowRight, "A"),
                (KeyCode::ArrowLeft, "C"),
            ] {
                tap(&mut app, &[key]);
                assert_eq!(marked(&mut app), vec![expected]);
            }
        }

        #[test]
        fn arrows_with_one_object_change_nothing() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "ONLY", 10.);
            app.update();
            tap(&mut app, &[KeyCode::Tab]);
            tap(&mut app, &[KeyCode::ArrowRight]);
            tap(&mut app, &[KeyCode::ArrowLeft]);
            assert_eq!(marked(&mut app), vec!["ONLY"]);
        }

        #[test]
        fn both_arrows_together_cancel_out() {
            let mut app = open_with_three();
            tap(&mut app, &[KeyCode::ArrowLeft, KeyCode::ArrowRight]);
            assert_eq!(marked(&mut app), vec!["A"]);
        }

        #[test]
        fn arrows_do_nothing_while_closed() {
            let mut app = app();
            player(&mut app, 0.);
            object(&mut app, "A", 10.);
            object(&mut app, "B", 20.);
            app.update();
            tap(&mut app, &[KeyCode::ArrowRight]);
            assert_eq!(marked(&mut app), vec!["A"]);
        }
    }
}
