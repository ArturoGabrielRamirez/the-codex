use bevy::prelude::*;
use codex_core::Simulation;
use codex_hack::HackPlugin;
use codex_world::WorldPlugin;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "THE CODEX | S0".into(),
            resolution: (960, 540).into(),
            resizable: false,
            ..default()
        }),
        ..default()
    }));
    mount_scene(&mut app);
    app.run();
}

fn mount_scene(app: &mut App) {
    app.init_resource::<Simulation>()
        .add_plugins((WorldPlugin, HackPlugin))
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
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )));
        mount_scene(&mut app);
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
    fn world_objects_show_the_html_that_forms_them() {
        let mut app = scene();
        let world = app.world_mut();
        let html_of = |world: &mut World, id: &str| -> String {
            world
                .query::<(&Inspectable, &codex_core::HtmlSource)>()
                .iter(world)
                .find(|(inspectable, _)| inspectable.id == id)
                .map(|(_, html)| html.0.to_string())
                .unwrap_or_else(|| panic!("{id} sin HtmlSource"))
        };
        assert_eq!(
            html_of(world, "WOOD_BOX_001"),
            r#"<div id="WOOD_BOX_001" data-material="wood"></div>"#
        );
        // El panel dice qué `id` espera, pero esconde su estructura hasta que se crea (D-140).
        let listens = world
            .query::<(&Inspectable, &codex_core::Listens)>()
            .iter(world)
            .find(|(inspectable, _)| inspectable.id == "light-panel")
            .map(|(_, listens)| listens.0.to_string());
        assert_eq!(listens.as_deref(), Some(codex_core::LIGHT_BUTTON_ID));
        assert_eq!(
            html_of(world, "light-panel"),
            r#"<div id="light-panel">???</div>"#
        );
    }

    #[test]
    fn inspection_reads_the_live_object() {
        let mut app = scene();
        // El jugador nace junto al panel de luz: el Scanner lo marca al final del primer fotograma.
        app.update();
        assert!(readout(app.world_mut()).contains("light-panel"));
        press_tab(&mut app);
        let world = app.world_mut();
        let mut object = world
            .query_filtered::<&mut Inspectable, With<Inspected>>()
            .single_mut(world)
            .unwrap();
        assert_eq!(&*object.id, "light-panel");
        object.hardness = 40;
        app.update();
        let text = readout(app.world_mut());
        // La fila `energy: 10` del panel también lleva un 10: no cuenta como dureza vieja.
        let text = text.replace("energy: 10", "");
        assert!(text.contains("Circuito") && text.contains("40") && !text.contains("10"));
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

    /// Recorrido completo del editor: escribir el botón, aplicarlo, pulsarlo y ver la sala.
    ///
    /// `InputLine`, `Energy` y `LastResult` son privados de `codex_hack`: la línea se escribe
    /// como la escribe el jugador (mensajes `KeyboardInput`) y el resultado y la Energy se leen
    /// en las filas `resultado:` y `energy:` del panel.
    mod editor {
        use super::*;
        use bevy::input::{
            ButtonState,
            keyboard::{Key, KeyboardInput},
        };
        use codex_core::LightPanelState;

        const RIGHT_ID: &str = "<button id=\"light-btn\">Luz</button>";
        const WRONG_ID: &str = "<button id=\"lightbtn\">Luz</button>";

        /// Pulsa todas las teclas juntas durante un fotograma y las suelta.
        fn chord(app: &mut App, keys: &[KeyCode]) {
            {
                let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                for key in keys {
                    input.press(*key);
                }
            }
            app.update();
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            for key in keys {
                input.reset(*key);
            }
        }

        /// Escribe `text` en la línea del panel, carácter por carácter.
        fn type_text(app: &mut App, text: &str) {
            for ch in text.chars() {
                let s = ch.to_string();
                app.world_mut().write_message(KeyboardInput {
                    key_code: KeyCode::KeyA,
                    logical_key: Key::Character(s.as_str().into()),
                    state: ButtonState::Pressed,
                    text: Some(s.as_str().into()),
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
            }
            app.update();
        }

        /// Abre el Hacker Mode, escribe la línea, la aplica con `Ctrl+Enter` y cierra con `Esc`.
        /// Devuelve el texto de la interfaz con el panel todavía abierto.
        fn write_and_apply(app: &mut App, line: &str) -> String {
            press_tab(app);
            // La línea anterior se conserva al reabrir: se borra para escribir la nueva.
            for _ in 0..80 {
                app.world_mut().write_message(KeyboardInput {
                    key_code: KeyCode::Backspace,
                    logical_key: Key::Backspace,
                    state: ButtonState::Pressed,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
            }
            type_text(app, line);
            chord(app, &[KeyCode::ControlLeft, KeyCode::Enter]);
            app.update();
            let shown = readout(app.world_mut());
            press_esc(app);
            shown
        }

        /// Pulsa `E` y deja pasar los fotogramas hasta que la pulsación se resuelve.
        fn press_e(app: &mut App) {
            chord(app, &[KeyCode::KeyE]);
            for _ in 0..4 {
                app.update();
            }
        }

        fn light(app: &mut App) -> LightPanelState {
            let world = app.world_mut();
            *world.query::<&LightPanelState>().single(world).unwrap()
        }

        /// Botones que creó el jugador: los únicos `Inspectable` con material `Interfaz`.
        fn created_count(app: &mut App) -> usize {
            let world = app.world_mut();
            world
                .query::<&Inspectable>()
                .iter(world)
                .filter(|i| i.material == "Interfaz")
                .count()
        }

        /// Velos oscuros en la sala: el único sprite del tamaño de la ventana.
        fn veils(app: &mut App) -> usize {
            let world = app.world_mut();
            world
                .query::<&Sprite>()
                .iter(world)
                .filter(|s| s.custom_size == Some(Vec2::new(960., 540.)))
                .count()
        }

        #[test]
        fn the_wrong_id_gives_no_effect_and_the_light_stays_off() {
            let mut app = scene();
            app.update();
            assert_eq!(veils(&mut app), 1);
            let shown = write_and_apply(&mut app, WRONG_ID);
            assert!(shown.contains("resultado: Applied"), "{shown}");
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::Off);
            assert_eq!(veils(&mut app), 1);
            let text = readout(app.world_mut());
            assert!(text.contains("resultado: NoEffect"), "{text}");
            assert!(text.contains("lightbtn: NoEffect"), "{text}");
        }

        #[test]
        fn correcting_the_id_costs_one_and_the_old_button_stays() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, WRONG_ID);
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::Off);

            let shown = write_and_apply(&mut app, RIGHT_ID);
            assert!(shown.contains("resultado: Applied"), "{shown}");
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::On);
            assert_eq!(veils(&mut app), 0);
            let text = readout(app.world_mut());
            assert!(text.contains("energy: 8"), "{text}");
            assert!(!text.contains("NoEffect"), "{text}");
            // El botón equivocado sigue en el mundo.
            assert_eq!(created_count(&mut app), 2);
        }

        #[test]
        fn two_wrong_ids_and_then_the_right_one_still_lights_the_room() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, WRONG_ID);
            write_and_apply(&mut app, "<button id=\"lightbutton\">Luz</button>");
            let shown = write_and_apply(&mut app, RIGHT_ID);
            assert!(shown.contains("energy: 7"), "{shown}");
            // Los tres botones quedan apilados en el mismo lugar; `E` pulsa el último escrito.
            assert_eq!(created_count(&mut app), 3);
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::On);
        }

        #[test]
        fn the_light_panel_completes_its_html_when_its_button_is_created() {
            let mut app = scene();
            app.update();
            let html = |app: &mut App| -> String {
                let world = app.world_mut();
                world
                    .query::<(&Inspectable, &codex_core::HtmlSource)>()
                    .iter(world)
                    .find(|(i, _)| i.id == "light-panel")
                    .map(|(_, h)| h.0.to_string())
                    .unwrap()
            };
            write_and_apply(&mut app, WRONG_ID);
            assert_eq!(html(&mut app), r#"<div id="light-panel">???</div>"#);
            write_and_apply(&mut app, RIGHT_ID);
            app.update();
            assert_eq!(
                html(&mut app),
                r#"<div id="light-panel"><button id="light-btn"></button></div>"#
            );
        }

        #[test]
        fn a_div_costs_nothing_and_does_not_block_the_player() {
            let mut app = scene();
            app.update();
            let shown = write_and_apply(&mut app, "<div></div>");
            assert!(shown.contains("resultado: Applied"), "{shown}");
            assert!(shown.contains("energy: 10"), "{shown}");
            // Un `div` sin material no es un botón ni lleva colisión: el jugador no se frena.
            let world = app.world_mut();
            let blocking = world
                .query::<(&Inspectable, &codex_core::Solid)>()
                .iter(world)
                .filter(|(i, _)| i.material == "Estructura")
                .count();
            assert_eq!(blocking, 0);
            // `E` junto al `div` no enciende nada.
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::Off);
        }

        #[test]
        fn the_right_id_first_try_lights_the_room() {
            let mut app = scene();
            app.update();
            assert_eq!(light(&mut app), LightPanelState::Off);
            let shown = write_and_apply(&mut app, RIGHT_ID);
            assert!(shown.contains("resultado: Applied"), "{shown}");
            assert!(shown.contains("energy: 9"), "{shown}");
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::On);
            assert_eq!(veils(&mut app), 0);
            assert!(readout(app.world_mut()).contains("energy: 9"));
        }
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
