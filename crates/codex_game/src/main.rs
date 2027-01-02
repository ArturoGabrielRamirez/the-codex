use bevy::{
    camera::{ScalingMode, Viewport},
    prelude::*,
    window::{PrimaryWindow, WindowMode},
};
use codex_book::BookPlugin;
use codex_core::Simulation;
use codex_hack::HackPlugin;
use codex_navi::NaviPlugin;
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
            resizable: true,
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
    // Solo con ventana real (los tests montan la escena sin ventana ni teclado).
    app.add_systems(Update, (toggle_fullscreen, fit_viewport));
    app.add_plugins(measure::MeasurePlugin {
        grid,
        bench_seconds: bench,
        stress: measure::stress_from_env(),
        scene: measure::scene_from_env(),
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
            BookPlugin,
            NaviPlugin,
        ))
        .insert_resource(ClearColor(Color::BLACK))
        .add_systems(Startup, |mut commands: Commands| {
            // La escena mide siempre 960×540 unidades; la ventana la escala con `fit_viewport`.
            commands.spawn((
                Camera2d,
                Projection::Orthographic(OrthographicProjection {
                    scaling_mode: ScalingMode::Fixed {
                        width: SCENE_WIDTH,
                        height: SCENE_HEIGHT,
                    },
                    ..OrthographicProjection::default_2d()
                }),
            ));
        });
}

const SCENE_WIDTH: f32 = 960.;
const SCENE_HEIGHT: f32 = 540.;
/// Ancho y alto del lienzo nativo, en píxeles de arte (la escena es este lienzo ×3).
const CANVAS: UVec2 = UVec2::new(320, 180);

/// El rectángulo de pantalla (posición y tamaño, en píxeles físicos) donde se dibuja la escena:
/// el mayor múltiplo entero del lienzo nativo que entra en la ventana, centrado. Así cada píxel de
/// arte ocupa siempre un número entero de píxeles de pantalla y sobra negro alrededor en lugar de
/// deformar. Si la ventana es más chica que el lienzo, se usa el factor 1.
fn integer_fit(window: UVec2) -> (UVec2, UVec2) {
    let factor = (window / CANVAS).min_element().max(1);
    let size = CANVAS * factor;
    (window.saturating_sub(size) / 2, size)
}

/// Ajusta la cámara y la escala de la interfaz a la ventana (ver [`integer_fit`]).
fn fit_viewport(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Camera>,
    mut ui_scale: ResMut<UiScale>,
) {
    let (Ok(window), Ok(mut camera)) = (windows.single(), cameras.single_mut()) else {
        return;
    };
    let (position, size) = integer_fit(UVec2::new(
        window.physical_width(),
        window.physical_height(),
    ));
    let viewport = Viewport {
        physical_position: position,
        physical_size: size,
        ..default()
    };
    if camera
        .viewport
        .as_ref()
        .map(|v| (v.physical_position, v.physical_size))
        != Some((position, size))
    {
        camera.viewport = Some(viewport);
    }
    // La interfaz se maqueta en 960×540 lógicos, como la escena.
    let scale = size.x as f32 / SCENE_WIDTH / window.scale_factor();
    if (ui_scale.0 - scale).abs() > f32::EPSILON {
        ui_scale.0 = scale;
    }
}

/// `F11` alterna pantalla completa sin bordes.
fn toggle_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !keys.just_pressed(KeyCode::F11) {
        return;
    }
    if let Ok(mut window) = windows.single_mut() {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_world::{Footing, SimGrid};

    #[test]
    fn the_scene_scales_by_whole_numbers_and_stays_centered() {
        let fit = |w, h| integer_fit(UVec2::new(w, h));
        assert_eq!(fit(960, 540), (UVec2::ZERO, UVec2::new(960, 540)));
        assert_eq!(fit(1920, 1080), (UVec2::ZERO, UVec2::new(1920, 1080)));
        // Pantalla 16:10: barras negras arriba y abajo, nunca deformada.
        assert_eq!(fit(1920, 1200), (UVec2::new(0, 60), UVec2::new(1920, 1080)));
        // Ventana que no es múltiplo (factor 4): centra y deja margen negro.
        assert_eq!(fit(1366, 768), (UVec2::new(43, 24), UVec2::new(1280, 720)));
        // Más chica que el lienzo: factor 1.
        assert_eq!(fit(300, 100).1, UVec2::new(320, 180));
    }

    use bevy::time::TimeUpdateStrategy;
    use codex_core::{Inspectable, Inspected, Player};
    use std::time::Duration;

    /// La sala ya empezada: con la bienvenida cerrada, que hasta entonces frena el teclado.
    fn scene() -> App {
        let mut app = new_room();
        while app
            .world()
            .resource::<codex_navi::Bubble>()
            .page()
            .is_some()
        {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyQ);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::KeyQ);
            keys.clear();
        }
        app
    }

    /// La sala recién arrancada.
    fn new_room() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )));
        mount_scene(&mut app, measure::DEFAULT_GRID, false);
        app.update();
        app
    }

    #[test]
    fn navi_greets_when_the_room_starts() {
        let mut app = new_room();
        app.update();
        let bubble = app.world().resource::<codex_navi::Bubble>();
        assert!(bubble.page().unwrap().contains("¿H-hola?"));
        assert_eq!(*app.world().resource::<Simulation>(), Simulation::Paused);
    }

    /// Saca a Naranjoso de la escena: si el jugador pasa cerca la persigue y le baja la vida, y estas
    /// pruebas miden la arena o el movimiento, no a Naranjoso.
    fn without_naranjoso(app: &mut App) {
        let world = app.world_mut();
        let naranjoso = world
            .query_filtered::<Entity, With<codex_world::Naranjoso>>()
            .single(world)
            .unwrap();
        world.entity_mut(naranjoso).despawn();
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
    /// Todo lo escrito en pantalla: cada texto con sus tramos, uno por línea.
    fn readout(world: &mut World) -> String {
        let mut texts = world.query::<(&Text, Option<&Children>)>();
        texts
            .iter(world)
            .map(|(text, children)| {
                let spans = children.into_iter().flat_map(|c| c.iter());
                let spans = spans.filter_map(|c| world.get::<TextSpan>(c));
                text.0.clone() + &spans.map(|s| s.0.as_str()).collect::<String>()
            })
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
        // El jugador nace junto al panel de luz, que está oculto hasta que lo revela con `/scan`
        // (D-153). Acá importa leer el objeto en vivo, así que ya viene revelado.
        let world = app.world_mut();
        let panel = world
            .query_filtered::<Entity, With<codex_core::LightPanelState>>()
            .single(world)
            .unwrap();
        world
            .entity_mut(panel)
            .remove::<codex_core::Unscanned>()
            .insert(Visibility::Inherited);
        // El Scanner lo marca en el primer fotograma y la interfaz lo muestra en el siguiente.
        app.update();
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
        // El número de la Energy del HUD también es un 10: no cuenta como dureza vieja.
        let mut energy_skipped = false;
        let text = text
            .lines()
            .filter(|line| *line != "10" || std::mem::replace(&mut energy_skipped, true))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Circuito") && text.contains("40") && !text.contains("10"));
    }

    #[test]
    fn tab_stops_motion_immediately_then_resumes() {
        // Solo lo que ya estaba en la sala y solo `x` e `y`: lo que agrega el modo (su fondo se
        // mueve en pausa) y la capa del jugador no son movimiento del mundo.
        fn positions(world: &mut World, of: &[Entity]) -> Vec<Vec2> {
            of.iter()
                .map(|&e| world.get::<Transform>(e).unwrap().translation.truncate())
                .collect()
        }
        let mut app = scene();
        let world = app.world_mut();
        let room: Vec<Entity> = world
            .query_filtered::<Entity, (With<Transform>, With<Sprite>)>()
            .iter(world)
            .collect();
        let before = positions(app.world_mut(), &room);
        press_tab(&mut app);
        assert_eq!(*app.world().resource::<Simulation>(), Simulation::Paused);
        app.update();
        assert_eq!(positions(app.world_mut(), &room), before);
        press_esc(&mut app);
        assert_eq!(*app.world().resource::<Simulation>(), Simulation::Running);
        assert_ne!(positions(app.world_mut(), &room), before);
    }

    /// Con el modo abierto se convierte todo lo visible, también lo que está lejos; el fondo y los
    /// velos no.
    #[test]
    fn everything_on_screen_turns_into_code_except_the_scenery() {
        let mut app = scene();
        let world = app.world_mut();
        let mut own = world.query_filtered::<Entity, With<Sprite>>();
        let before: Vec<Entity> = own.iter(world).collect();
        press_tab(&mut app);
        for _ in 0..8 {
            app.update();
        }
        let world = app.world_mut();
        let naranjoso = world
            .query_filtered::<Entity, With<codex_world::Naranjoso>>()
            .single(world)
            .unwrap();
        let parents: Vec<Entity> = world
            .query_filtered::<(Entity, &ChildOf), With<Sprite>>()
            .iter(world)
            .filter(|(e, _)| !before.contains(e))
            .map(|(_, c)| c.parent())
            .collect();
        assert!(
            parents.contains(&naranjoso),
            "Naranjoso está lejos pero a la vista"
        );
        let materials = world
            .query_filtered::<Entity, With<codex_core::MaterialView>>()
            .single(world)
            .unwrap();
        assert!(parents.contains(&materials), "los materiales");
        let mut scenery = world.query_filtered::<Entity, With<codex_core::NoCode>>();
        let scenery: Vec<Entity> = scenery.iter(world).collect();
        assert!(!scenery.is_empty());
        assert!(scenery.iter().all(|e| !parents.contains(e)));
    }

    /// Morir con el modo abierto rehace la sala: no quedan imágenes de la sala vieja y el
    /// jugador vuelve a su capa al cerrar.
    #[test]
    fn restarting_the_room_with_the_mode_open_leaves_nothing_behind() {
        fn player(app: &mut App) -> (Entity, f32) {
            let world = app.world_mut();
            world
                .query_filtered::<(Entity, &Transform), With<Player>>()
                .single(world)
                .map(|(e, t)| (e, t.translation.z))
                .unwrap()
        }
        fn child_sprites(app: &mut App) -> Vec<Entity> {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, (With<ChildOf>, With<Sprite>)>()
                .iter(world)
                .collect()
        }
        let mut app = scene();
        let (entity, z) = player(&mut app);
        // Junto a la caja: desde el punto de partida el Scanner no alcanza nada.
        app.world_mut()
            .get_mut::<Transform>(entity)
            .unwrap()
            .translation
            .x = -100.;
        app.update();
        let before = child_sprites(&mut app);
        app.world_mut().write_message(codex_core::Damage {
            target: entity,
            quarters: u8::MAX,
        });
        app.update();
        press_tab(&mut app);
        for _ in 0..8 {
            app.update();
        }
        let world = app.world_mut();
        let old = world
            .query_filtered::<Entity, With<codex_world::Naranjoso>>()
            .single(world)
            .unwrap();
        // El Naranjoso se rehace con la sala: su imagen tiene que irse con el viejo.
        let images: Vec<Entity> = child_sprites(&mut app)
            .into_iter()
            .filter(|&e| !before.contains(&e))
            .filter(|&e| app.world().get::<ChildOf>(e).unwrap().parent() == old)
            .collect();
        assert!(
            !images.is_empty(),
            "no hubo nada convertido antes del reinicio"
        );
        for _ in 0..30 {
            app.update();
        }
        assert!(images.iter().all(|&e| app.world().get_entity(e).is_err()));
        press_esc(&mut app);
        assert_eq!(player(&mut app).1, z);
    }

    /// Recorrido completo del editor: escribir el botón, aplicarlo, pulsarlo y ver la sala.
    ///
    /// `InputLine` y `LastResult` son privados de `codex_hack`: la línea se escribe como la
    /// escribe el jugador (mensajes `KeyboardInput`) y el resultado se lee en la consola.
    mod editor {
        use super::*;
        use bevy::input::{
            ButtonState,
            keyboard::{Key, KeyboardInput},
        };
        use codex_core::LightPanelState;

        const RIGHT_ID: &str = "<button id=\"light-btn\">Luz</button>";
        const WRONG_ID: &str = "<button id=\"lightbtn\">Luz</button>";

        fn energy(app: &App) -> u32 {
            app.world().resource::<codex_hack::Energy>().0
        }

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

        /// Velos oscuros en la sala: los sprites del tamaño de la ventana con el color del velo
        /// (la vista de la simulación y la neblina miden lo mismo, pero no tienen ese color).
        fn veils(app: &mut App) -> usize {
            let world = app.world_mut();
            world
                .query::<&Sprite>()
                .iter(world)
                .filter(|s| {
                    s.custom_size == Some(Vec2::new(960., 540.))
                        && s.color == Color::srgba(0.01, 0.02, 0.05, 0.82)
                })
                .count()
        }

        #[test]
        fn the_wrong_id_gives_no_effect_and_the_light_stays_off() {
            let mut app = scene();
            app.update();
            assert_eq!(veils(&mut app), 1);
            let shown = write_and_apply(&mut app, WRONG_ID);
            assert!(shown.contains("Applied · "), "{shown}");
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::Off);
            assert_eq!(veils(&mut app), 1);
            let text = readout(app.world_mut());
            assert!(text.lines().any(|line| line == "NoEffect"), "{text}");
            assert!(text.contains("lightbtn: NoEffect"), "{text}");
        }

        #[test]
        fn a_wrong_id_teaches_no_effect_in_the_codex() {
            let mut app = scene();
            app.update();
            let knows = |app: &App| {
                app.world()
                    .resource::<codex_book::Codex>()
                    .is_unlocked("result.no-effect")
            };
            write_and_apply(&mut app, WRONG_ID);
            assert!(!knows(&app));
            press_e(&mut app);
            assert!(knows(&app));
        }

        #[test]
        fn correcting_the_id_costs_one_and_the_old_button_stays() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, WRONG_ID);
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::Off);

            let shown = write_and_apply(&mut app, RIGHT_ID);
            assert!(shown.contains("Applied · "), "{shown}");
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::On);
            assert_eq!(veils(&mut app), 0);
            let text = readout(app.world_mut());
            assert_eq!(energy(&app), 8);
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
            write_and_apply(&mut app, RIGHT_ID);
            assert_eq!(energy(&app), 7);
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
            assert!(shown.contains("Applied · "), "{shown}");
            assert_eq!(energy(&app), 10);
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

        /// Pone en la mano del jugador un recipiente lleno de `material`, o la deja vacía con `None`.
        fn hold(app: &mut App, material: Option<codex_core::PourMaterial>) {
            use codex_core::{Container, ContainerKind, Fill, Hand, PourMaterial};
            let world = app.world_mut();
            let mut hand = world
                .query_filtered::<&mut Hand, With<codex_core::Player>>()
                .single_mut(world)
                .unwrap();
            *hand = match material {
                None => Hand::Empty,
                Some(material) => Hand::Equipped(Container {
                    kind: if material == PourMaterial::Water {
                        ContainerKind::Jar
                    } else {
                        ContainerKind::Bag
                    },
                    fill: Some(Fill {
                        material,
                        drops: codex_core::CONTAINER_DROPS,
                    }),
                }),
            };
        }

        /// Celdas de `cell` que hay en la grilla de la simulación.
        fn cells_of(app: &App, cell: codex_sim::Cell) -> usize {
            app.world()
                .resource::<SimGrid>()
                .0
                .cells()
                .iter()
                .filter(|c| **c == cell)
                .count()
        }

        #[test]
        fn a_div_of_water_pours_into_the_simulation_and_then_spreads() {
            let mut app = scene();
            app.update();
            let before = cells_of(&app, codex_sim::Cell::Water);
            hold(&mut app, Some(codex_core::PourMaterial::Water));
            let shown = write_and_apply(&mut app, "<div data-material=\"water\"></div>");
            // El frasco se guarda, así no junta lo derramado mientras se mide.
            hold(&mut app, None);
            assert!(shown.contains("Applied · -3 Energy"), "{shown}");
            assert_eq!(energy(&app), 7);
            // Se derramó una caja de 48 px (16 × 16 celdas de la grilla de 320 × 180) menos lo
            // que ya ocupaba un sólido: el panel de luz está justo ahí.
            let poured = cells_of(&app, codex_sim::Cell::Water) - before;
            assert!((100..=16 * 16).contains(&poured), "{poured}");
            // No queda ningún elemento `div` en el mundo: el material es lo que hay.
            assert_eq!(created_count(&mut app), 0);
            // Con el mundo en marcha el agua se mueve, y no se crea ni se pierde.
            let poured = cells_of(&app, codex_sim::Cell::Water);
            let snapshot = app.world().resource::<SimGrid>().0.cells().to_vec();
            press_esc(&mut app);
            for _ in 0..40 {
                app.update();
            }
            assert_eq!(cells_of(&app, codex_sim::Cell::Water), poured);
            assert_ne!(
                app.world().resource::<SimGrid>().0.cells(),
                snapshot.as_slice()
            );
        }

        #[test]
        fn a_div_of_sand_costs_the_same_and_an_unknown_material_costs_nothing() {
            let mut app = scene();
            app.update();
            let before = cells_of(&app, codex_sim::Cell::Sand);
            hold(&mut app, Some(codex_core::PourMaterial::Sand));
            write_and_apply(&mut app, "<div data-material=\"sand\"></div>");
            hold(&mut app, None);
            assert_eq!(energy(&app), 7);
            let poured = cells_of(&app, codex_sim::Cell::Sand) - before;
            assert!((100..=16 * 16).contains(&poured), "{poured}");
            let shown = write_and_apply(&mut app, "<div data-material=\"lava\"></div>");
            assert!(shown.contains("Unsupported · no gastó Energy"), "{shown}");
            assert_eq!(energy(&app), 7);
        }

        #[test]
        fn a_div_of_ash_pours_into_the_simulation_and_none_is_lost() {
            let mut app = scene();
            app.update();
            hold(&mut app, Some(codex_core::PourMaterial::Ash));
            let shown = write_and_apply(&mut app, "<div data-material=\"ash\"></div>");
            hold(&mut app, None);
            assert!(shown.contains("Applied · -3 Energy"), "{shown}");
            assert_eq!(energy(&app), 7);
            assert_eq!(created_count(&mut app), 0);
            let poured = cells_of(&app, codex_sim::Cell::Ash);
            assert!((100..=16 * 16).contains(&poured), "{poured}");
            let snapshot = app.world().resource::<SimGrid>().0.cells().to_vec();
            press_esc(&mut app);
            for _ in 0..40 {
                app.update();
            }
            assert_eq!(cells_of(&app, codex_sim::Cell::Ash), poured);
            assert_ne!(
                app.world().resource::<SimGrid>().0.cells(),
                snapshot.as_slice()
            );
        }

        #[test]
        fn the_right_id_first_try_lights_the_room() {
            let mut app = scene();
            app.update();
            assert_eq!(light(&mut app), LightPanelState::Off);
            let shown = write_and_apply(&mut app, RIGHT_ID);
            assert!(shown.contains("Applied · "), "{shown}");
            assert_eq!(energy(&app), 9);
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::On);
            assert_eq!(veils(&mut app), 0);
            assert_eq!(energy(&app), 9);
        }

        fn panel_visibility(app: &mut App) -> Visibility {
            let world = app.world_mut();
            *world
                .query_filtered::<&Visibility, With<LightPanelState>>()
                .single(world)
                .unwrap()
        }

        /// Abre el Hacker Mode, escribe `/scan`, lo ejecuta y cierra el modo. Devuelve el texto de
        /// la interfaz tal como estaba con el panel abierto.
        fn scan_and_close(app: &mut App) -> String {
            press_tab(app);
            type_text(app, "/scan");
            chord(app, &[KeyCode::ControlLeft, KeyCode::Enter]);
            app.update();
            app.update();
            let shown = readout(app.world_mut());
            press_esc(app);
            shown
        }

        /// Lee lo que muestra el Hacker Mode y lo cierra.
        fn peek(app: &mut App) -> String {
            press_tab(app);
            app.update();
            let shown = readout(app.world_mut());
            press_esc(app);
            shown
        }

        #[test]
        fn the_hacker_mode_does_not_read_the_hidden_panel_before_scanning() {
            let mut app = scene();
            for _ in 0..3 {
                app.update();
            }
            let shown = peek(&mut app);
            assert!(!shown.contains("light-panel"), "{shown}");
            assert_eq!(panel_visibility(&mut app), Visibility::Hidden);
        }

        #[test]
        fn scanning_alone_neither_shows_nor_lets_the_hacker_mode_read_the_panel() {
            let mut app = scene();
            for _ in 0..3 {
                app.update();
            }
            let shown = scan_and_close(&mut app);
            assert!(!shown.contains("light-panel"), "{shown}");
            assert_eq!(panel_visibility(&mut app), Visibility::Hidden);
            let shown = peek(&mut app);
            assert!(!shown.contains("light-panel"), "{shown}");
        }

        #[test]
        fn e_after_scanning_reveals_the_panel_and_then_the_hacker_mode_reads_it() {
            let mut app = scene();
            for _ in 0..3 {
                app.update();
            }
            scan_and_close(&mut app);
            press_e(&mut app);
            assert_eq!(panel_visibility(&mut app), Visibility::Inherited);
            assert_eq!(light(&mut app), LightPanelState::Off);
            let shown = peek(&mut app);
            assert!(shown.contains("light-panel"), "{shown}");
            assert!(shown.contains("light-btn"), "{shown}");
        }

        #[test]
        fn pressing_e_before_scanning_does_nothing_and_leaves_the_panel_hidden() {
            let mut app = scene();
            app.update();
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::Off);
            assert_eq!(panel_visibility(&mut app), Visibility::Hidden);
        }

        #[test]
        fn the_whole_route_works_scan_reveal_read_create_press() {
            let mut app = scene();
            for _ in 0..3 {
                app.update();
            }
            scan_and_close(&mut app);
            press_e(&mut app);
            write_and_apply(&mut app, RIGHT_ID);
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::On);
            assert_eq!(panel_visibility(&mut app), Visibility::Inherited);
            assert_eq!(veils(&mut app), 0);
        }

        #[test]
        fn without_scanning_the_right_button_lights_the_room_and_its_pulse_reveals_the_panel() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, RIGHT_ID);
            press_e(&mut app);
            assert_eq!(light(&mut app), LightPanelState::On);
            assert_eq!(veils(&mut app), 0);
            // El pulso recorre el piso hasta el panel y, al llegar, lo revela (D-174).
            for _ in 0..120 {
                app.update();
            }
            assert_eq!(panel_visibility(&mut app), Visibility::Inherited);
            let world = app.world_mut();
            let hidden = world
                .query_filtered::<Has<codex_core::Unscanned>, With<LightPanelState>>()
                .single(world)
                .unwrap();
            assert!(!hidden, "revelado, el Scanner ya lo puede elegir");
        }

        fn unlocked(app: &App) -> Vec<String> {
            app.world()
                .resource::<codex_book::Codex>()
                .unlocked()
                .to_vec()
        }

        #[test]
        fn the_codex_starts_with_the_skills_and_the_first_element() {
            let mut app = scene();
            app.update();
            assert_eq!(
                unlocked(&app),
                [
                    "skill.hacker-mode",
                    "skill.scanner",
                    "skill.write-code",
                    "html.element"
                ]
            );
        }

        #[test]
        fn creating_a_button_unlocks_it_and_shows_the_notice() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, RIGHT_ID);
            app.update();
            assert!(unlocked(&app).contains(&"html.button".to_string()));
            assert!(readout(app.world_mut()).contains("Codex: nueva entrada [C]"));
        }

        #[test]
        fn reading_the_revealed_panel_unlocks_attribute_and_id() {
            let mut app = scene();
            for _ in 0..3 {
                app.update();
            }
            scan_and_close(&mut app);
            press_e(&mut app);
            peek(&mut app);
            let found = unlocked(&app);
            assert!(found.contains(&"html.attribute".to_string()), "{found:?}");
            assert!(found.contains(&"html.id".to_string()), "{found:?}");
        }

        #[test]
        fn lighting_the_room_unlocks_first_creation() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, RIGHT_ID);
            press_e(&mut app);
            app.update();
            assert!(unlocked(&app).contains(&"finding.first-creation".to_string()));
        }

        #[test]
        fn the_whole_route_fills_the_codex_with_what_was_found_and_nothing_else() {
            let mut app = scene();
            for _ in 0..3 {
                app.update();
            }
            scan_and_close(&mut app);
            press_e(&mut app);
            peek(&mut app);
            write_and_apply(&mut app, RIGHT_ID);
            press_e(&mut app);
            app.update();
            let mut found = unlocked(&app);
            found.sort();
            assert_eq!(
                found,
                [
                    "finding.first-creation",
                    "html.attribute",
                    "html.button",
                    "html.element",
                    "html.id",
                    "skill.hacker-mode",
                    "skill.scanner",
                    "skill.write-code",
                    "world.waiting-mechanisms"
                ]
            );
        }

        const GATE_RIGHT: &str = "<button id=\"gate-btn\">Abrir</button>";
        const GATE_WRONG: &str = "<button id=\"gatebtn\">Abrir</button>";

        fn gate(app: &mut App) -> codex_core::GateState {
            let world = app.world_mut();
            *world
                .query::<&codex_core::GateState>()
                .single(world)
                .unwrap()
        }

        #[test]
        fn gate_btn_opens_the_gate_even_in_the_dark() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, GATE_RIGHT);
            press_e(&mut app);
            assert_eq!(gate(&mut app), codex_core::GateState::Open);
            assert_eq!(veils(&mut app), 1, "la sala sigue oscura");
        }

        #[test]
        fn gatebtn_gives_no_effect_and_the_gate_stays_closed() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, GATE_WRONG);
            press_e(&mut app);
            assert_eq!(gate(&mut app), codex_core::GateState::Closed);
            let text = readout(app.world_mut());
            assert!(text.contains("gatebtn: NoEffect"), "{text}");
        }

        #[test]
        fn the_gate_stays_open_after_dying() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, GATE_RIGHT);
            press_e(&mut app);
            app.world_mut().write_message(codex_core::RoomReset);
            for _ in 0..5 {
                app.update();
            }
            assert_eq!(gate(&mut app), codex_core::GateState::Open);
        }

        #[test]
        fn the_gate_completes_its_html_when_its_button_is_created() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, GATE_RIGHT);
            app.update();
            let world = app.world_mut();
            let html = world
                .query::<(&Inspectable, &codex_core::HtmlSource)>()
                .iter(world)
                .find(|(i, _)| i.id == "GATE_01")
                .map(|(_, h)| h.0.to_string());
            assert_eq!(
                html.as_deref(),
                Some(r#"<div id="GATE_01"><button id="gate-btn"></button></div>"#)
            );
        }

        /// Lleva al jugador junto a la compuerta y abre el Hacker Mode a oscuras. Naranjoso sale
        /// de la escena: persigue al jugador y el Scanner elegiría lo más cercano.
        fn inspect_gate(app: &mut App) -> String {
            app.update();
            let world = app.world_mut();
            let naranjoso = world
                .query_filtered::<Entity, With<codex_world::Naranjoso>>()
                .single(world)
                .unwrap();
            world.entity_mut(naranjoso).despawn();
            world
                .query_filtered::<&mut Transform, With<codex_core::Player>>()
                .single_mut(world)
                .unwrap()
                .translation
                .x = 360.;
            app.update();
            peek(app)
        }

        #[test]
        fn the_scanner_picks_the_gate_in_the_dark() {
            let mut app = scene();
            let shown = inspect_gate(&mut app);
            assert_eq!(veils(&mut app), 1, "sigue oscuro");
            for wanted in ["GATE_01", "click → abrir", "script ???"] {
                assert!(shown.contains(wanted), "falta {wanted}: {shown}");
            }
            assert!(!shown.contains("getElementById"), "{shown}");
        }

        #[test]
        fn inspecting_the_gate_unlocks_waiting_mechanisms() {
            let mut app = scene();
            inspect_gate(&mut app);
            app.update();
            let found = unlocked(&app);
            assert!(
                found.contains(&"world.waiting-mechanisms".to_string()),
                "{found:?}"
            );
            assert!(!found.iter().any(|id| id.starts_with("js.")), "{found:?}");
        }

        #[test]
        fn c_opens_the_codex_and_pauses_the_world_and_c_resumes_it() {
            let mut app = scene();
            app.update();
            let tap_c = |app: &mut App| {
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::KeyC);
                app.update();
                app.world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .reset(KeyCode::KeyC);
            };
            tap_c(&mut app);
            assert_eq!(*app.world().resource::<Simulation>(), Simulation::Paused);
            assert!(readout(app.world_mut()).contains("Elemento y etiqueta"));
            tap_c(&mut app);
            assert_eq!(*app.world().resource::<Simulation>(), Simulation::Running);
        }

        #[test]
        fn the_codex_survives_a_room_reset() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, RIGHT_ID);
            app.update();
            let before = unlocked(&app);
            app.world_mut().write_message(codex_core::RoomReset);
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(unlocked(&app), before);
        }

        fn sign_parts(app: &mut App) -> (Entity, Visibility, bool) {
            let world = app.world_mut();
            let (entity, visibility) = world
                .query::<(Entity, &Inspectable, &Visibility)>()
                .iter(world)
                .find(|(_, i, _)| i.id == "SIGN_01")
                .map(|(e, _, v)| (e, *v))
                .unwrap();
            // `Located` es privado de `codex_hack`: se lo busca por el nombre del componente.
            let located = world
                .inspect_entity(entity)
                .unwrap()
                .any(|c| c.name().to_string().contains("Located"));
            (entity, visibility, located)
        }

        fn walk_player_to(app: &mut App, x: f32) {
            let world = app.world_mut();
            let mut query = world.query_filtered::<&mut Transform, With<codex_core::Player>>();
            query.single_mut(world).unwrap().translation.x = x;
            // El Scanner vuelve a elegir el objeto más cercano con el modo cerrado.
            app.update();
            app.update();
        }

        #[test]
        fn the_sign_is_invisible_and_unreadable_in_the_dark() {
            let mut app = scene();
            for _ in 0..3 {
                app.update();
            }
            walk_player_to(&mut app, -200.);
            let shown = peek(&mut app);
            assert!(!shown.contains("SIGN_01"), "{shown}");
            assert_eq!(sign_parts(&mut app).1, Visibility::Hidden);
        }

        #[test]
        fn scanning_in_the_dark_does_not_locate_or_reveal_the_sign() {
            let mut app = scene();
            for _ in 0..3 {
                app.update();
            }
            walk_player_to(&mut app, -200.);
            scan_and_close(&mut app);
            press_e(&mut app);
            let (_, visibility, located) = sign_parts(&mut app);
            assert_eq!(visibility, Visibility::Hidden);
            assert!(!located);
        }

        #[test]
        fn lighting_the_room_makes_the_sign_visible() {
            let mut app = scene();
            app.update();
            write_and_apply(&mut app, RIGHT_ID);
            press_e(&mut app);
            assert_eq!(sign_parts(&mut app).1, Visibility::Inherited);
        }

        fn light_the_room(app: &mut App) {
            write_and_apply(app, RIGHT_ID);
            press_e(app);
        }

        #[test]
        fn inspecting_the_sign_unlocks_both_codex_entries() {
            let mut app = scene();
            app.update();
            light_the_room(&mut app);
            walk_player_to(&mut app, -200.);
            let shown = peek(&mut app);
            assert!(shown.contains("SIGN_01"), "{shown}");
            let found = unlocked(&app);
            assert!(found.contains(&"finding.sign-01".to_string()), "{found:?}");
            assert!(
                found.contains(&"css.unknown-property".to_string()),
                "{found:?}"
            );
        }

        #[test]
        fn the_sign_entries_survive_a_room_reset() {
            let mut app = scene();
            app.update();
            light_the_room(&mut app);
            walk_player_to(&mut app, -200.);
            peek(&mut app);
            let before = unlocked(&app);
            app.world_mut().write_message(codex_core::RoomReset);
            for _ in 0..3 {
                app.update();
            }
            assert_eq!(unlocked(&app), before);
            assert!(before.contains(&"finding.sign-01".to_string()));
        }

        #[test]
        fn the_sign_does_not_change_energy_or_block_the_player() {
            let mut app = scene();
            app.update();
            light_the_room(&mut app);
            walk_player_to(&mut app, -200.);
            peek(&mut app);
            let world = app.world_mut();
            let (entity, ..) = sign_parts_world(world);
            assert!(world.get::<codex_core::Solid>(entity).is_none());
            assert_eq!(energy(&app), 9);
        }

        fn sign_parts_world(world: &mut World) -> (Entity,) {
            let e = world
                .query::<(Entity, &Inspectable)>()
                .iter(world)
                .find(|(_, i)| i.id == "SIGN_01")
                .map(|(e, _)| e)
                .unwrap();
            (e,)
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
            world
                .query_filtered::<&Velocity, With<Player>>()
                .single(world)
                .unwrap()
                .0
        }

        fn grounded(app: &mut App) -> bool {
            let world = app.world_mut();
            world
                .query_filtered::<&Grounded, With<Player>>()
                .single(world)
                .unwrap()
                .0
        }

        fn teleport(app: &mut App, to: Vec2) {
            let world = app.world_mut();
            world
                .query_filtered::<&mut Transform, With<Player>>()
                .single_mut(world)
                .unwrap()
                .translation = to.extend(1.);
        }

        /// Las pruebas a ojo de Naranjoso, el Mímico y el santuario necesitan que el jugador llegue
        /// a todos los lados de la sala: caminando y saltando, sin teletransportarse, tiene que
        /// poder cruzar el montículo, el pedestal y la caja, y bajar del otro lado.
        #[test]
        fn the_player_can_walk_and_jump_to_the_right_side_of_the_room() {
            let mut app = scene();
            hold(&mut app, KeyCode::KeyD);
            let mut furthest = f32::MIN;
            for frame in 0..400 {
                if frame % 15 == 0 {
                    tap(&mut app, KeyCode::Space);
                } else {
                    app.update();
                }
                furthest = furthest.max(pos(&mut app).x);
                if furthest > 250. {
                    break;
                }
            }
            assert!(furthest > 250., "llegó hasta x = {furthest}");
        }

        /// El montículo de arena de la demo: su cima está a unos 70 px sobre el piso, en x = -200.
        #[test]
        fn stands_on_top_of_the_sand_instead_of_sinking_into_it() {
            let mut app = scene();
            teleport(&mut app, Vec2::new(-200., STANDING_Y + 150.));
            run(&mut app, 30);
            assert!(grounded(&mut app));
            let y = pos(&mut app).y;
            assert!(y > STANDING_Y + 40., "tiene que quedar sobre la arena: {y}");
            let on_sand = app
                .world_mut()
                .query_filtered::<&Footing, With<Player>>()
                .single(app.world())
                .unwrap()
                .on_sand;
            assert!(on_sand);
        }

        /// K-01: parado sobre el montículo, la altura no vibra. Antes oscilaba 2 px cada 3 cuadros.
        #[test]
        fn standing_on_the_sand_does_not_jitter() {
            let mut app = scene();
            teleport(&mut app, Vec2::new(-200., STANDING_Y + 150.));
            run(&mut app, 60);
            let (mut low, mut high) = (f32::MAX, f32::MIN);
            for _ in 0..200 {
                app.update();
                let y = pos(&mut app).y;
                low = low.min(y);
                high = high.max(y);
            }
            assert!(high - low < 0.5, "la altura varió {} px", high - low);
        }

        fn footing(app: &mut App) -> Footing {
            let world = app.world_mut();
            *world
                .query_filtered::<&Footing, With<Player>>()
                .single(world)
                .unwrap()
        }

        /// Parado quieto sobre arena se hunde de a poco, hasta menos de 2 celdas, y ahí se queda.
        #[test]
        fn standing_still_on_sand_sinks_a_little_and_stays() {
            let mut app = scene();
            without_naranjoso(&mut app);
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                sim.0.fill_rect(0, 0, 320, 122, codex_sim::Cell::Empty);
                sim.0.fill_rect(200, 112, 300, 122, codex_sim::Cell::Sand);
            }
            teleport(&mut app, Vec2::new(750. - 480., STANDING_Y + 60.));
            run(&mut app, 180);
            let sunk = footing(&mut app).sunk;
            assert!(
                sunk > 1. && sunk <= codex_world::SINK_MAX,
                "hundido {sunk} px"
            );
            assert_eq!(footing(&mut app).zone, codex_world::Zone::Surface);
            // La cima de la arena está en y = -66: los pies quedan `sunk` px por debajo.
            let feet = pos(&mut app).y - PLAYER_HALF.y;
            assert!(
                (feet - (-66. - sunk)).abs() < 0.6,
                "pies en {feet} con {sunk} px hundido"
            );
            let (mut low, mut high) = (f32::MAX, f32::MIN);
            for _ in 0..100 {
                app.update();
                let y = pos(&mut app).y;
                low = low.min(y);
                high = high.max(y);
            }
            assert!(
                high - low < 0.5,
                "tiene que quedarse quieto: {}",
                high - low
            );
        }

        /// I-39: la arena que cae sobre el jugador parado no lo lanza hacia arriba: lo entierra.
        #[test]
        fn sand_falling_on_the_player_buries_them_instead_of_launching_them() {
            let mut app = scene();
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                sim.0.fill_rect(0, 0, 320, 122, codex_sim::Cell::Empty);
            }
            teleport(&mut app, Vec2::new(250., STANDING_Y));
            run(&mut app, 5);
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                sim.0.fill_rect(233, 40, 253, 90, codex_sim::Cell::Sand);
            }
            let mut highest = f32::MIN;
            for _ in 0..200 {
                app.update();
                highest = highest.max(pos(&mut app).y);
            }
            assert!(
                highest - STANDING_Y < 6.,
                "la arena lo subió {} px",
                highest - STANDING_Y
            );
            assert_eq!(footing(&mut app).zone, codex_world::Zone::Buried);
        }

        /// Visto jugando: arriba de una gran pila, un poco de arena que le cae encima lo hundía hasta
        /// el fondo de la pila. Enterrado en la arena que ya estaba ahí no hay por qué bajar.
        #[test]
        fn a_little_sand_on_top_of_a_big_pile_does_not_sink_the_player_into_it() {
            let mut app = scene();
            without_naranjoso(&mut app);
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                sim.0.fill_rect(0, 0, 320, 122, codex_sim::Cell::Empty);
                sim.0.fill_rect(200, 82, 300, 122, codex_sim::Cell::Sand);
            }
            teleport(&mut app, Vec2::new(250., FLOOR_TOP + 120. + 100.));
            run(&mut app, 120);
            let top = pos(&mut app).y;
            assert!(
                top > FLOOR_TOP + 100.,
                "tiene que estar arriba de la pila: {top}"
            );
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                sim.0.fill_rect(240, 60, 258, 72, codex_sim::Cell::Sand);
            }
            let mut lowest = f32::MAX;
            for _ in 0..300 {
                app.update();
                lowest = lowest.min(pos(&mut app).y);
            }
            assert!(
                top - lowest < 30.,
                "se hundió {} px en la pila",
                top - lowest
            );
        }

        /// Visto jugando: al caer sobre la caja de madera creada, el jugador no se quedaba arriba:
        /// lo empujaba hacia un costado.
        #[test]
        fn the_player_can_stand_on_a_created_wooden_box() {
            let mut app = scene();
            let plank = app
                .world_mut()
                .spawn((
                    codex_core::PhysicalBody { density: 0.6 },
                    codex_core::Material::Wood,
                    codex_core::Solid,
                    codex_core::Collider {
                        half: Vec2::splat(24.),
                    },
                    Transform::from_xyz(300., FLOOR_TOP + 24. + 6., 2.),
                ))
                .id();
            run(&mut app, 60);
            let box_top = app.world().get::<Transform>(plank).unwrap().translation.y + 24.;
            teleport(&mut app, Vec2::new(300., box_top + PLAYER_HALF.y + 80.));
            let (mut lowest, mut drift) = (f32::MAX, 0f32);
            for _ in 0..90 {
                app.update();
                let at = pos(&mut app);
                lowest = lowest.min(at.y);
                drift = drift.max((at.x - 300.).abs());
            }
            let at = pos(&mut app);
            assert!(drift < 1., "lo empujó {drift} px hacia un costado");
            assert!(
                (at.y - (box_top + PLAYER_HALF.y)).abs() < 1.,
                "tiene que quedar encima: y = {}, esperado {}",
                at.y,
                box_top + PLAYER_HALF.y
            );
        }

        /// Una capa fina de arena sobre el piso: hundirse parado no lo mete en el piso (antes lo
        /// mandaba al otro extremo del cuarto por el choque de costado con el piso).
        #[test]
        fn standing_on_a_thin_layer_of_sand_does_not_sink_into_the_floor() {
            let mut app = scene();
            without_naranjoso(&mut app);
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                sim.0.fill_rect(0, 0, 320, 122, codex_sim::Cell::Empty);
                sim.0.fill_rect(200, 121, 300, 122, codex_sim::Cell::Sand);
            }
            teleport(&mut app, Vec2::new(250., STANDING_Y + 20.));
            let mut lowest = f32::MAX;
            for _ in 0..300 {
                app.update();
                let at = pos(&mut app);
                lowest = lowest.min(at.y);
                assert!((at.x - 250.).abs() < 1., "se movió a x = {}", at.x);
            }
            assert!(
                lowest >= STANDING_Y - 0.01,
                "se hundió en el piso: y = {lowest}"
            );
        }

        /// Visto jugando: bajando una pendiente de arena caminando, el jugador bajaba a saltitos
        /// (un escalón de una celda y frenado, y otro): la cima de la arena baja de a 3 px y se la
        /// seguía de golpe. Baja fluido: ningún cuadro frenado a mitad de la bajada.
        #[test]
        fn walking_down_a_sand_slope_is_smooth_not_a_staircase() {
            for key in [KeyCode::KeyA, KeyCode::KeyD] {
                let mut app = scene();
                without_naranjoso(&mut app);
                teleport(&mut app, Vec2::new(-200., 0.));
                run(&mut app, 40);
                hold(&mut app, key);
                let mut ys = vec![pos(&mut app).y];
                for _ in 0..40 {
                    app.update();
                    ys.push(pos(&mut app).y);
                }
                let bottom = *ys.last().unwrap();
                // Mientras todavía le queda bajada (más de 6 px por recorrer), cada cuadro baja.
                let stalls = ys
                    .windows(2)
                    .filter(|w| w[0] > bottom + 6. && (w[1] - w[0]).abs() < 0.05)
                    .count();
                assert!(
                    stalls <= 1,
                    "{key:?}: {stalls} cuadros frenados a mitad de la bajada"
                );
                release(&mut app, key);
            }
        }

        /// Subiendo la pendiente tampoco hay escalones: la cima sube de a 3 px y se la seguía de golpe.
        #[test]
        fn walking_up_a_sand_slope_is_smooth_not_a_staircase() {
            let mut app = scene();
            without_naranjoso(&mut app);
            hold(&mut app, KeyCode::KeyD);
            let mut ys = vec![pos(&mut app).y];
            for _ in 0..90 {
                app.update();
                ys.push(pos(&mut app).y);
            }
            let top = ys.iter().cloned().fold(f32::MIN, f32::max);
            assert!(top > STANDING_Y + 20., "no subió la pendiente ({top})");
            // Mientras sube (entre 3 y 20 px sobre el piso) cada cuadro avanza: sin escalones frenados.
            let stalls = ys
                .windows(2)
                .filter(|w| {
                    w[0] > STANDING_Y + 3. && w[0] < STANDING_Y + 20. && (w[1] - w[0]).abs() < 0.05
                })
                .count();
            assert!(
                stalls <= 1,
                "{stalls} cuadros frenados a mitad de la subida"
            );
        }

        /// Visto en el video de Arturo (60 fps): bajando una pendiente de arena caminando, en cada
        /// escalón de la arena el cuerpo se soltaba y caía en el aire unos cuadros (cada vez más
        /// rápido) hasta aterrizar: los «saltitos». Baja pegado a la arena, sin caer en el aire.
        #[test]
        fn walking_down_a_sand_slope_at_60_fps_never_free_falls() {
            for ms in [16u64, 17] {
                let mut app = scene();
                app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    ms,
                )));
                without_naranjoso(&mut app);
                teleport(&mut app, Vec2::new(-200., 0.));
                run(&mut app, 60);
                hold(&mut app, KeyCode::KeyA);
                let start = pos(&mut app).y;
                let (mut airborne, mut worst) = (0, 0.0f32);
                let mut last = start;
                for _ in 0..100 {
                    app.update();
                    let y = pos(&mut app).y;
                    // Mientras todavía baja la pendiente (a más de 6 px del piso).
                    if y > STANDING_Y + 6. {
                        if !grounded(&mut app) {
                            airborne += 1;
                        }
                        worst = worst.min(y - last);
                    }
                    last = y;
                }
                assert!(
                    airborne <= 2,
                    "{ms} ms: {airborne} cuadros en el aire bajando la pendiente"
                );
                assert!(worst > -3.2, "{ms} ms: bajó {worst} px en un cuadro");
                release(&mut app, KeyCode::KeyA);
            }
        }

        /// Q-155: desde cualquier pila hay salida; cavar siempre avanza.
        #[test]
        fn digging_always_gets_the_player_out_of_a_pile() {
            for height in [8usize, 20, 40] {
                let mut app = scene();
                {
                    let mut sim = app.world_mut().resource_mut::<SimGrid>();
                    sim.0.fill_rect(0, 0, 320, 122, codex_sim::Cell::Empty);
                    sim.0
                        .fill_rect(220, 122 - height, 270, 122, codex_sim::Cell::Sand);
                }
                teleport(&mut app, Vec2::new(250., STANDING_Y));
                run(&mut app, 2);
                hold(&mut app, KeyCode::Space);
                let pile_top = FLOOR_TOP + height as f32 * 3.;
                let mut out_at = None;
                for frame in 0..240 {
                    app.update();
                    let feet = pos(&mut app).y - PLAYER_HALF.y;
                    if feet >= pile_top - 4. {
                        out_at = Some(frame);
                        break;
                    }
                }
                let frame = out_at.unwrap_or_else(|| panic!("pila de {height} celdas: no salió"));
                // Los pasos de física se cortan a 1/30 s: son frames / 30 segundos de juego.
                assert!(
                    (frame as f32) / 30. < codex_world::AIR_SECS,
                    "pila de {height}: salió en {} s, el aire dura {}",
                    frame as f32 / 30.,
                    codex_world::AIR_SECS
                );
            }
        }

        #[test]
        fn walks_up_the_sand_slope_without_pushing_it_away() {
            let mut app = scene();
            let before =
                app.world()
                    .resource::<SimGrid>()
                    .0
                    .count_in(0, 0, 320, 122, codex_sim::Cell::Sand);
            hold(&mut app, KeyCode::KeyD);
            run(&mut app, 90);
            let at = pos(&mut app);
            assert!(at.y > STANDING_Y + 20., "tendría que haber subido: {at}");
            let after =
                app.world()
                    .resource::<SimGrid>()
                    .0
                    .count_in(0, 0, 320, 122, codex_sim::Cell::Sand);
            assert_eq!(after, before, "el jugador ya no aparta ni come arena");
        }

        #[test]
        fn a_wall_of_sand_taller_than_a_step_blocks_the_way() {
            let mut app = scene();
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                // Pared de arena de 20 celdas (60 px) con el mismo piso: no se sube caminando.
                sim.0.fill_rect(0, 0, 320, 122, codex_sim::Cell::Empty);
                sim.0.fill_rect(140, 102, 146, 122, codex_sim::Cell::Sand);
            }
            teleport(&mut app, Vec2::new(-180., STANDING_Y));
            hold(&mut app, KeyCode::KeyD);
            run(&mut app, 60);
            // Antes de la pared (x = -60 ... el borde izquierdo está en la columna 140: x = -60).
            assert!(
                pos(&mut app).x < -60.,
                "frenado por la pared: {}",
                pos(&mut app).x
            );
        }

        #[test]
        fn falling_into_water_ends_up_submerged_on_the_bottom() {
            let mut app = scene();
            // Charco de la demo: x entre 200 y 440, 36 px de alto.
            teleport(&mut app, Vec2::new(300., STANDING_Y + 120.));
            run(&mut app, 120);
            let footing = *app
                .world_mut()
                .query_filtered::<&Footing, With<Player>>()
                .single(app.world())
                .unwrap();
            assert!(
                footing.water > 0.3,
                "tendría que estar metido en el agua: {}",
                footing.water
            );
            assert!(pos(&mut app).y <= STANDING_Y + 1.);
        }

        #[test]
        fn can_jump_and_swim_out_of_a_shallow_pool() {
            let mut app = scene();
            // Charco de la demo: x entre 200 y 440, 36 px de alto; se arranca en el fondo.
            teleport(&mut app, Vec2::new(300., STANDING_Y));
            run(&mut app, 5);
            hold(&mut app, KeyCode::Space);
            let mut highest = f32::MIN;
            for _ in 0..40 {
                run(&mut app, 1);
                highest = highest.max(pos(&mut app).y);
            }
            // Los pies tienen que pasar la superficie del agua (36 px sobre el piso).
            let feet = highest - PLAYER_HALF.y;
            assert!(
                feet > FLOOR_TOP + 36.,
                "no logró salir del agua: pies en {feet}"
            );
        }

        #[test]
        fn can_jump_from_the_surface_of_deep_water_with_no_floor_in_reach() {
            let mut app = scene();
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                // Una capa de agua de 22 celdas (66 px) en todo el ancho, para que no se derrame de
                // costado: el piso queda lejos de los pies.
                sim.0.fill_rect(0, 0, 320, 122, codex_sim::Cell::Empty);
                sim.0.fill_rect(0, 100, 320, 122, codex_sim::Cell::Water);
            }
            // Los pies justo en la superficie (y = -96 + 66).
            teleport(&mut app, Vec2::new(-360., -30. + PLAYER_HALF.y));
            run(&mut app, 2);
            assert!(!grounded(&mut app), "no hay piso bajo los pies");
            let before = pos(&mut app).y;
            tap(&mut app, KeyCode::Space);
            run(&mut app, 8);
            assert!(
                pos(&mut app).y > before + 10.,
                "no pudo saltar desde el agua"
            );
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
            // Este test es del salto, no de la arena: se limpia el montículo de la demo.
            app.world_mut().resource_mut::<SimGrid>().0.fill_rect(
                0,
                0,
                320,
                120,
                codex_sim::Cell::Empty,
            );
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

    /// Recoger y juntar con el juego entero armado: el frente de código pide y el mundo responde
    /// (D-185).
    mod hand {
        use super::*;
        use codex_core::{Container, ContainerKind, Hand, Inventory, LooseUnit, Material, Player};
        use codex_sim::Cell;

        fn tap(app: &mut App, key: KeyCode) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset(key);
        }

        fn player(app: &mut App) -> Entity {
            let w = app.world_mut();
            w.query_filtered::<Entity, With<Player>>()
                .single(w)
                .unwrap()
        }

        fn water(app: &App) -> usize {
            let grid = &app.world().resource::<SimGrid>().0;
            grid.cells().iter().filter(|c| **c == Cell::Water).count()
        }

        fn sand(app: &App) -> usize {
            let grid = &app.world().resource::<SimGrid>().0;
            grid.cells().iter().filter(|c| **c == Cell::Sand).count()
        }

        #[test]
        fn f7_drops_a_wood_that_g_picks_up() {
            let mut app = scene();
            without_naranjoso(&mut app);
            tap(&mut app, KeyCode::F7);
            for _ in 0..20 {
                app.update();
            }
            let w = app.world_mut();
            assert_eq!(w.query::<&LooseUnit>().iter(w).count(), 1);
            tap(&mut app, KeyCode::KeyG);
            let w = app.world_mut();
            assert_eq!(w.query::<&LooseUnit>().iter(w).count(), 0);
            let p = player(&mut app);
            assert_eq!(
                app.world().get::<Inventory>(p).unwrap().units,
                vec![(Material::Wood, 1)]
            );
        }

        #[test]
        fn holding_v_pours_the_jar_into_the_world_at_about_the_set_rate() {
            let mut app = scene();
            without_naranjoso(&mut app);
            let p = player(&mut app);
            app.update();
            let before = water(&app);
            *app.world_mut().get_mut::<Hand>(p).unwrap() = Hand::Equipped(Container {
                kind: ContainerKind::Jar,
                fill: Some(codex_core::Fill {
                    material: codex_core::PourMaterial::Water,
                    drops: codex_core::CONTAINER_DROPS,
                }),
            });
            // 1 s de `V` (20 cuadros de 50 ms) y 2 s más para que las gotas en vuelo aterricen.
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
            for _ in 0..20 {
                app.update();
            }
            // El ritmo se mide antes de soltar: después el frasco vuelve a juntar solo lo que tenga
            // a su altura, y cuánto depende de dónde caiga cada gota.
            let Some(Hand::Equipped(jar)) = app.world().get::<Hand>(p).copied() else {
                panic!("el frasco sigue en la mano");
            };
            let poured = codex_core::CONTAINER_DROPS - jar.fill.map_or(0, |f| f.drops);
            assert!(
                (110..=150).contains(&poured),
                "unas 150 gotas en 1 s: {poured}"
            );
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .reset(MouseButton::Left);
            for _ in 0..80 {
                app.update();
            }
            let Some(Hand::Equipped(jar)) = app.world().get::<Hand>(p).copied() else {
                panic!("el frasco sigue en la mano");
            };
            let left = jar.fill.map_or(0, |f| usize::from(f.drops));
            let out = usize::from(codex_core::CONTAINER_DROPS) - left;
            assert_eq!(water(&app) - before, out, "el agua no se crea ni se pierde");
        }

        #[test]
        fn standing_in_sand_with_z_held_fills_the_bag_without_creating_or_losing_any() {
            let mut app = scene();
            without_naranjoso(&mut app);
            let p = player(&mut app);
            let feet = {
                let t = app.world().get::<Transform>(p).unwrap().translation;
                Vec2::new(t.x, t.y - 43.5)
            };
            // Arena en el piso, a la altura de los pies: más abajo que la mano, y aun así se junta.
            {
                let grid = &mut app.world_mut().resource_mut::<SimGrid>().0;
                let (w, h) = (grid.width() as f32, grid.height() as f32);
                let col = |x: f32| ((x + 480.) / 960. * w) as usize;
                let row = |y: f32| ((270. - y) / 540. * h) as usize;
                for y in row(feet.y)..row(feet.y - 6.) {
                    for x in col(feet.x - 30.)..col(feet.x + 30.) {
                        if grid.get(x, y) == Cell::Empty {
                            grid.set(x, y, Cell::Sand);
                        }
                    }
                }
            }
            app.update();
            let before = sand(&app);
            *app.world_mut().get_mut::<Hand>(p).unwrap() = Hand::Equipped(Container {
                kind: ContainerKind::Bag,
                fill: None,
            });
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyE);
            for _ in 0..20 {
                app.update();
            }
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset(KeyCode::KeyE);
            for _ in 0..40 {
                app.update();
            }
            let Some(Hand::Equipped(bag)) = app.world().get::<Hand>(p).copied() else {
                panic!("la bolsa sigue en la mano");
            };
            let held = bag.fill.map_or(0, |f| usize::from(f.drops));
            assert!(held > 0, "parado en la arena con Z, la bolsa junta");
            assert_eq!(
                before - sand(&app),
                held,
                "la arena no se crea ni se pierde"
            );
        }

        #[test]
        fn a_pile_of_ash_holds_the_player_and_the_bag_takes_it() {
            let mut app = scene();
            without_naranjoso(&mut app);
            let p = player(&mut app);
            app.update();
            let floor = app.world().get::<Transform>(p).unwrap().translation;
            {
                // Un montículo de 8 celdas de alto bajo el jugador, que le cae encima.
                let grid = &mut app.world_mut().resource_mut::<SimGrid>().0;
                let col = ((floor.x + 480.) / 3.) as usize;
                let row = ((270. - (floor.y - 43.5)) / 3.) as usize;
                for y in row - 8..row {
                    for x in col - 20..col + 20 {
                        if grid.get(x, y) == Cell::Empty {
                            grid.set(x, y, Cell::Ash);
                        }
                    }
                }
            }
            app.world_mut()
                .get_mut::<Transform>(p)
                .unwrap()
                .translation
                .y += 40.;
            for _ in 0..120 {
                app.update();
            }
            let y = app.world().get::<Transform>(p).unwrap().translation.y;
            assert!(y > floor.y + 10., "la ceniza lo sostiene: {}", y - floor.y);
            let ash = |app: &App| {
                let grid = &app.world().resource::<SimGrid>().0;
                grid.cells().iter().filter(|c| **c == Cell::Ash).count()
            };
            let before = ash(&app);
            *app.world_mut().get_mut::<Hand>(p).unwrap() = Hand::Equipped(Container {
                kind: ContainerKind::Bag,
                fill: None,
            });
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyE);
            for _ in 0..30 {
                app.update();
            }
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset(KeyCode::KeyE);
            for _ in 0..10 {
                app.update();
            }
            let Some(Hand::Equipped(bag)) = app.world().get::<Hand>(p).copied() else {
                panic!("la bolsa sigue en la mano");
            };
            let held = bag.fill.expect("la bolsa junta ceniza");
            assert_eq!(held.material, codex_core::PourMaterial::Ash);
            assert_eq!(before - ash(&app), usize::from(held.drops));
        }

        #[test]
        fn an_equipped_jar_takes_water_from_the_world_without_creating_or_losing_any() {
            let mut app = scene();
            without_naranjoso(&mut app);
            let p = player(&mut app);
            let feet = {
                let t = app.world().get::<Transform>(p).unwrap().translation;
                Vec2::new(t.x, t.y - 43.5)
            };
            // Agua hasta la cintura: el frasco se sostiene a media altura (de 34,5 a 52,5 px sobre
            // los pies) y junta lo que le llega ahí.
            {
                let grid = &mut app.world_mut().resource_mut::<SimGrid>().0;
                let (w, h) = (grid.width() as f32, grid.height() as f32);
                let col = |x: f32| ((x + 480.) / 960. * w) as usize;
                let row = |y: f32| ((270. - y) / 540. * h) as usize;
                for y in row(feet.y + 70.)..row(feet.y) {
                    for x in col(feet.x - 80.)..col(feet.x + 80.) {
                        if grid.get(x, y) == Cell::Empty {
                            grid.set(x, y, Cell::Water);
                        }
                    }
                }
            }
            app.update();
            // Se mide antes de equipar: desde el primer cuadro con el frasco el mundo ya puede sacar.
            let before = water(&app);
            *app.world_mut().get_mut::<Hand>(p).unwrap() = Hand::Equipped(Container {
                kind: ContainerKind::Jar,
                fill: None,
            });
            for _ in 0..20 {
                app.update();
            }
            // Juntar va un cuadro atrás: el mundo saca el agua en un cuadro y el frasco la suma en el
            // siguiente. En pausa no se pide más; dos cuadros dejan llegar lo que estaba en camino.
            *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
            app.update();
            app.update();
            let Some(Hand::Equipped(jar)) = app.world().get::<Hand>(p).copied() else {
                panic!("el frasco sigue en la mano");
            };
            let drops = jar.fill.map_or(0, |f| usize::from(f.drops));
            assert!(drops > 0, "juntó agua");
            assert_eq!(
                before - water(&app),
                drops,
                "el agua no se crea ni se pierde"
            );
        }
    }
}
