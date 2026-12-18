use bevy::prelude::*;
use codex_core::Simulation;
use codex_hack::HackPlugin;
use codex_world::{SimViewPlugin, WorldPlugin};

mod measure;

fn main() {
    let grid = measure::grid_size_from_env();
    let bench = measure::bench_seconds_from_env();
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "THE CODEX | S1".into(),
            resolution: (960, 540).into(),
            resizable: false,
            // Al medir no se limita a los FPS del monitor.
            present_mode: if bench.is_some() {
                bevy::window::PresentMode::AutoNoVsync
            } else {
                bevy::window::PresentMode::AutoVsync
            },
            ..default()
        }),
        ..default()
    }));
    mount_scene(&mut app, grid, bench.is_some());
    app.add_plugins(measure::MeasurePlugin {
        grid,
        bench_seconds: bench,
        stress: measure::stress_from_env(),
    });
    app.run();
}

fn mount_scene(app: &mut App, grid: (usize, usize), redraw_every_frame: bool) {
    app.init_resource::<Simulation>()
        .add_plugins((
            WorldPlugin,
            SimViewPlugin {
                width: grid.0,
                height: grid.1,
                redraw_every_frame,
            },
            HackPlugin,
        ))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use codex_core::{Inspectable, Inspected};
    use std::time::Duration;

    fn scene() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )));
        mount_scene(&mut app, measure::DEFAULT_GRID, false);
        app.update();
        app
    }

    fn press_tab(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Tab);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::Tab);
    }

    fn press_esc(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::Escape);
    }

    /// Todo el texto de la interfaz, junto.
    fn readout(world: &mut World) -> String {
        world
            .query::<&Text>()
            .iter(world)
            .map(|t| t.0.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn inspection_reads_the_live_object() {
        let mut app = scene();
        assert!(readout(app.world_mut()).contains("WOOD_BOX_001"));
        press_tab(&mut app);
        let world = app.world_mut();
        let mut object = world
            .query_filtered::<&mut Inspectable, With<Inspected>>()
            .single_mut(world)
            .unwrap();
        assert_eq!(object.id, "WOOD_BOX_001");
        object.hardness = 40;
        app.update();
        let text = readout(app.world_mut());
        assert!(text.contains("Madera") && text.contains("40") && !text.contains("25"));
    }

    #[test]
    fn tab_stops_motion_immediately_then_resumes() {
        fn positions(world: &mut World) -> Vec<Vec3> {
            world
                .query_filtered::<&Transform, With<Sprite>>()
                .iter(world)
                .map(|t| t.translation)
                .collect()
        }
        let mut app = scene();
        let before = positions(app.world_mut());
        press_tab(&mut app);
        assert_eq!(*app.world().resource::<Simulation>(), Simulation::Paused);
        app.update();
        assert_eq!(positions(app.world_mut()), before);
        press_esc(&mut app);
        assert_eq!(*app.world().resource::<Simulation>(), Simulation::Running);
        assert_ne!(positions(app.world_mut()), before);
    }

    mod player {
        use super::*;
        use codex_world::{
            FLOOR_TOP, Grounded, JUMP_SPEED, PEDESTAL_TOP, PLAYER_HALF, Player, Velocity,
        };

        /// Y del centro del jugador cuando está de pie sobre el piso.
        const STANDING_Y: f32 = FLOOR_TOP + PLAYER_HALF.y;

        fn tap(app: &mut App, key: KeyCode) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset(key);
        }

        fn hold(app: &mut App, key: KeyCode) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
        }

        fn release(app: &mut App, key: KeyCode) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset(key);
        }

        fn run(app: &mut App, frames: usize) {
            for _ in 0..frames {
                app.update();
            }
        }

        fn pos(app: &mut App) -> Vec2 {
            let world = app.world_mut();
            world
                .query_filtered::<&Transform, With<Player>>()
                .single(world)
                .unwrap()
                .translation
                .truncate()
        }

        fn velocity(app: &mut App) -> Vec2 {
            let world = app.world_mut();
            world.query::<&Velocity>().single(world).unwrap().0
        }

        fn grounded(app: &mut App) -> bool {
            let world = app.world_mut();
            world.query::<&Grounded>().single(world).unwrap().0
        }

        fn teleport(app: &mut App, to: Vec2) {
            let world = app.world_mut();
            world
                .query_filtered::<&mut Transform, With<Player>>()
                .single_mut(world)
                .unwrap()
                .translation = to.extend(1.);
        }

        #[test]
        fn starts_standing_on_the_floor() {
            let mut app = scene();
            run(&mut app, 5);
            assert!(grounded(&mut app));
            assert!((pos(&mut app).y - STANDING_Y).abs() < 0.01);
        }

        #[test]
        fn walks_with_arrows_and_with_a_d() {
            let mut app = scene();
            let start = pos(&mut app).x;
            hold(&mut app, KeyCode::KeyD);
            run(&mut app, 10);
            assert!(pos(&mut app).x > start + 50.);
            release(&mut app, KeyCode::KeyD);
            hold(&mut app, KeyCode::ArrowLeft);
            run(&mut app, 10);
            assert!(pos(&mut app).x < start + 10.);
        }

        #[test]
        fn stops_when_the_key_is_released() {
            let mut app = scene();
            hold(&mut app, KeyCode::KeyD);
            run(&mut app, 5);
            release(&mut app, KeyCode::KeyD);
            run(&mut app, 2);
            let stopped = pos(&mut app).x;
            run(&mut app, 10);
            assert_eq!(pos(&mut app).x, stopped);
        }

        #[test]
        fn jumps_and_lands_back_on_the_floor() {
            let mut app = scene();
            run(&mut app, 3);
            tap(&mut app, KeyCode::Space);
            run(&mut app, 3);
            assert!(pos(&mut app).y > STANDING_Y + 20.);
            assert!(!grounded(&mut app));
            run(&mut app, 60);
            assert!(grounded(&mut app));
            assert!((pos(&mut app).y - STANDING_Y).abs() < 0.01);
        }

        #[test]
        fn cannot_jump_again_in_the_air() {
            let mut app = scene();
            run(&mut app, 3);
            tap(&mut app, KeyCode::Space);
            run(&mut app, 5);
            let before = velocity(&mut app).y;
            tap(&mut app, KeyCode::Space);
            assert!(velocity(&mut app).y < before);
            assert!(velocity(&mut app).y < JUMP_SPEED);
        }

        #[test]
        fn the_pedestal_blocks_walking_at_floor_level() {
            let mut app = scene();
            hold(&mut app, KeyCode::KeyD);
            run(&mut app, 120);
            // Cara izquierda del pedestal (x = -108) menos la mitad del jugador.
            assert!((pos(&mut app).x - (-108. - PLAYER_HALF.x)).abs() < 0.5);
            assert!(grounded(&mut app));
        }

        #[test]
        fn jumps_onto_the_pedestal_and_stops_at_the_crate() {
            let mut app = scene();
            teleport(&mut app, Vec2::new(-140., STANDING_Y));
            run(&mut app, 3);
            hold(&mut app, KeyCode::KeyD);
            tap(&mut app, KeyCode::Space);
            run(&mut app, 60);
            let at = pos(&mut app);
            assert!(grounded(&mut app));
            assert!((at.y - (PEDESTAL_TOP + PLAYER_HALF.y)).abs() < 0.01);
            // Cara izquierda de la caja (x = -48) menos la mitad del jugador.
            assert!((at.x - (-48. - PLAYER_HALF.x)).abs() < 0.5);
        }

        #[test]
        fn can_stand_on_top_of_the_crate() {
            let mut app = scene();
            teleport(&mut app, Vec2::new(0., 150.));
            run(&mut app, 60);
            assert!(grounded(&mut app));
            // Cara superior de la caja: 36 px.
            assert!((pos(&mut app).y - (36. + PLAYER_HALF.y)).abs() < 0.01);
        }

        #[test]
        fn pause_freezes_the_player_in_the_air() {
            let mut app = scene();
            run(&mut app, 3);
            tap(&mut app, KeyCode::Space);
            run(&mut app, 4);
            press_tab(&mut app);
            let frozen = pos(&mut app);
            hold(&mut app, KeyCode::KeyD);
            run(&mut app, 10);
            assert_eq!(pos(&mut app), frozen);
            release(&mut app, KeyCode::KeyD);
        }

        #[test]
        fn the_jump_continues_after_closing_the_inspector() {
            let mut app = scene();
            run(&mut app, 3);
            tap(&mut app, KeyCode::Space);
            run(&mut app, 4);
            let rising = velocity(&mut app).y;
            press_tab(&mut app);
            press_esc(&mut app);
            assert!(velocity(&mut app).y < rising, "la caída debe retomarse");
            run(&mut app, 60);
            assert!(grounded(&mut app));
        }

        #[test]
        fn a_jump_pressed_during_the_pause_is_not_dragged_along() {
            let mut app = scene();
            run(&mut app, 3);
            press_tab(&mut app);
            tap(&mut app, KeyCode::Space);
            press_esc(&mut app);
            run(&mut app, 5);
            assert!(grounded(&mut app));
            assert!((pos(&mut app).y - STANDING_Y).abs() < 0.01);
        }

        fn world_things(app: &mut App) -> Vec<Vec3> {
            let world = app.world_mut();
            world
                .query_filtered::<&Transform, (With<Sprite>, Without<Player>)>()
                .iter(world)
                .map(|t| t.translation)
                .collect()
        }

        #[test]
        fn esc_resumes_the_world_like_tab() {
            let mut app = scene();
            press_tab(&mut app);
            assert_eq!(*app.world().resource::<Simulation>(), Simulation::Paused);
            let frozen = world_things(&mut app);
            press_esc(&mut app);
            assert_eq!(*app.world().resource::<Simulation>(), Simulation::Running);
            assert_ne!(world_things(&mut app), frozen);
        }

        #[test]
        fn esc_in_the_air_keeps_the_jump() {
            let mut app = scene();
            run(&mut app, 3);
            tap(&mut app, KeyCode::Space);
            run(&mut app, 4);
            let rising = velocity(&mut app).y;
            press_tab(&mut app);
            press_esc(&mut app);
            assert!(velocity(&mut app).y < rising, "la caída debe retomarse");
            run(&mut app, 60);
            assert!(grounded(&mut app));
        }

        #[test]
        fn keys_pressed_while_open_do_not_drag_into_the_world() {
            let mut app = scene();
            run(&mut app, 3);
            let start = pos(&mut app);
            press_tab(&mut app);
            tap(&mut app, KeyCode::Space);
            tap(&mut app, KeyCode::KeyD);
            press_esc(&mut app);
            run(&mut app, 5);
            assert!(grounded(&mut app));
            assert_eq!(pos(&mut app), start);
        }

        #[test]
        fn esc_while_running_does_not_pause() {
            let mut app = scene();
            press_esc(&mut app);
            assert_eq!(*app.world().resource::<Simulation>(), Simulation::Running);
        }
    }
}
