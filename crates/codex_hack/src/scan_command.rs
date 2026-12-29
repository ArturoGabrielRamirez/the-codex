//! Comandos del Hacker Mode: una línea que empieza con `/` no es HTML (I-33, D-153).
//!
//! Hoy hay uno, `/scan`: ubica lo oculto que hay al alcance del Scanner. Su contorno hace un
//! destello que se apaga, pero el objeto sigue oculto: hay que acercarse y accionarlo con `E`
//! (`reveal.rs`). Es gratis. Se aplica con `Ctrl+Enter`, como el HTML.

use crate::{
    HackMode,
    editor::{LastCost, LastMessage, LastResult, frame_edges},
    input::{Caret, InputLine},
    scanner::{Flash, Located, SCAN_RADIUS},
};
use bevy::prelude::*;
use codex_core::{CodeResult, Player, Unscanned};

/// Lo que dura el anillo del escaneo, en segundos.
const RING_SECONDS: f32 = 0.6;

/// Lo que dura el destello de contorno sobre lo ubicado, en segundos.
const SCAN_FLASH_SECONDS: f32 = 1.5;

/// Color del anillo al empezar: menta, como el resto del Scanner. Se desvanece al crecer.
const RING_COLOR: Color = Color::srgb_u8(120, 240, 180);

/// Por encima del velo oscuro de la sala, que está en z = 2.
const RING_Z: f32 = 4.;

/// Los comandos que entiende la línea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Command {
    Scan,
}

/// `true` si la línea es un comando y no HTML.
pub(crate) fn is_command(line: &str) -> bool {
    line.trim_start().starts_with('/')
}

/// Lee un comando. El error es el mensaje para el jugador.
pub(crate) fn parse_command(line: &str) -> Result<Command, String> {
    let text = line.trim();
    match text.to_lowercase().as_str() {
        "/scan" => Ok(Command::Scan),
        _ => Err(format!("comando desconocido: {text}. Por ahora: /scan")),
    }
}

/// Anillo que se expande desde donde estaba el jugador al escanear.
#[derive(Component)]
struct ScanRing {
    age: f32,
}

/// Uno de los cuatro lados del anillo.
#[derive(Component)]
struct RingEdge(usize);

pub(crate) struct ScanCommandPlugin;

impl Plugin for ScanCommandPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                run_command.run_if(|mode: Res<HackMode>| *mode == HackMode::Open),
                animate_ring,
            )
                .chain(),
        );
    }
}

/// Con `Ctrl+Enter` y una línea que es un comando: lo ejecuta. Un comando bien escrito vacía
/// la línea; uno desconocido la conserva para corregirla. Sin jugador no hace nada.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_command(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut line: ResMut<InputLine>,
    mut caret: ResMut<Caret>,
    mut last: ResMut<LastResult>,
    mut last_cost: ResMut<LastCost>,
    mut message: ResMut<LastMessage>,
    player: Query<&Transform, With<Player>>,
    hidden: Query<(Entity, &Transform), With<Unscanned>>,
) {
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if !(ctrl && keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])) {
        return;
    }
    if !is_command(&line.0) {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    last_cost.0 = 0;
    match parse_command(&line.0) {
        Ok(Command::Scan) => {
            let origin = player.translation.truncate();
            for (entity, transform) in &hidden {
                if origin.distance(transform.translation.truncate()) <= SCAN_RADIUS {
                    commands
                        .entity(entity)
                        .insert((Located, Flash(SCAN_FLASH_SECONDS)));
                }
            }
            spawn_ring(&mut commands, origin);
            last.0 = Some(CodeResult::Applied);
            message.0 = None;
            line.0.clear();
            caret.0 = 0;
        }
        Err(text) => {
            last.0 = Some(CodeResult::Unsupported);
            message.0 = Some(text);
        }
    }
}

fn spawn_ring(commands: &mut Commands, origin: Vec2) {
    commands
        .spawn((
            ScanRing { age: 0. },
            Transform::from_translation(origin.extend(RING_Z)),
            Visibility::Visible,
        ))
        .with_children(|ring| {
            for index in 0..4 {
                ring.spawn((
                    RingEdge(index),
                    Sprite::from_color(RING_COLOR, Vec2::ZERO),
                    Transform::default(),
                ));
            }
        });
}

/// Hace crecer el anillo hasta el radio del Scanner mientras se desvanece, y lo quita al final.
fn animate_ring(
    mut commands: Commands,
    time: Res<Time>,
    mut rings: Query<(Entity, &mut ScanRing, &Children)>,
    mut edges: Query<(&RingEdge, &mut Sprite, &mut Transform)>,
) {
    for (entity, mut ring, children) in &mut rings {
        ring.age += time.delta_secs();
        let progress = (ring.age / RING_SECONDS).min(1.);
        if progress >= 1. {
            commands.entity(entity).despawn();
            continue;
        }
        let sides = frame_edges(Vec2::splat(2. * SCAN_RADIUS * progress));
        for child in children.iter() {
            let Ok((edge, mut sprite, mut transform)) = edges.get_mut(child) else {
                continue;
            };
            let (size, offset) = sides[edge.0];
            sprite.custom_size = Some(size);
            sprite.color = RING_COLOR.with_alpha(1. - progress);
            transform.translation = offset.extend(0.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_starting_with_a_slash_is_a_command() {
        assert!(is_command("/scan"));
        assert!(is_command("  /scan"));
        assert!(!is_command("<button id=\"a\"></button>"));
        assert!(!is_command(""));
    }

    #[test]
    fn scan_is_read_ignoring_case_and_spaces() {
        assert_eq!(parse_command("/scan"), Ok(Command::Scan));
        assert_eq!(parse_command("  /SCAN  "), Ok(Command::Scan));
    }

    #[test]
    fn anything_else_is_an_unknown_command_with_a_hint() {
        let message = parse_command("/scna").unwrap_err();
        assert!(message.contains("/scna"), "{message}");
        assert!(message.contains("/scan"), "{message}");
        assert!(parse_command("/scan now").is_err());
        assert!(parse_command("/").is_err());
    }

    mod running {
        use super::*;
        use crate::scanner::Ghost;
        use crate::{HackPlugin, editor::Energy};
        use bevy::time::TimeUpdateStrategy;
        use codex_core::{Inspectable, Inspected, Simulation};
        use std::time::Duration;

        fn app() -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<Simulation>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    100,
                )))
                .add_plugins(HackPlugin);
            app.world_mut().spawn((Player, Transform::default()));
            app.update();
            app
        }

        fn hidden(app: &mut App, x: f32) -> Entity {
            app.world_mut()
                .spawn((
                    Inspectable {
                        id: "HIDDEN".into(),
                        material: "Circuito",
                        hardness: 10,
                    },
                    Unscanned,
                    Visibility::Hidden,
                    Sprite::from_color(Color::WHITE, Vec2::new(36., 54.)),
                    Transform::from_xyz(x, 0., 3.),
                ))
                .id()
        }

        fn tap(app: &mut App, key: KeyCode) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(key);
            keys.clear();
        }

        /// Abre el panel, escribe la línea y la aplica con `Ctrl+Enter`.
        fn run_line(app: &mut App, text: &str) {
            if *app.world().resource::<HackMode>() != HackMode::Open {
                tap(app, KeyCode::Tab);
            }
            app.world_mut().resource_mut::<InputLine>().0 = text.to_string();
            {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.press(KeyCode::ControlLeft);
                keys.press(KeyCode::Enter);
            }
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::ControlLeft);
            keys.release(KeyCode::Enter);
            keys.clear();
        }

        fn located(app: &App, entity: Entity) -> bool {
            app.world().get::<Located>(entity).is_some()
        }

        fn still_hidden(app: &App, entity: Entity) -> bool {
            app.world().get::<Unscanned>(entity).is_some()
                && app.world().get::<Visibility>(entity) == Some(&Visibility::Hidden)
        }

        fn rings(app: &mut App) -> usize {
            let world = app.world_mut();
            world.query::<&ScanRing>().iter(world).count()
        }

        fn outlines(app: &mut App) -> usize {
            let world = app.world_mut();
            world.query::<&Ghost>().iter(world).count()
        }

        fn run(app: &mut App, frames: usize) {
            for _ in 0..frames {
                app.update();
            }
        }

        #[test]
        fn scan_locates_what_is_hidden_within_range_and_nothing_beyond() {
            let mut app = app();
            let near = hidden(&mut app, 100.);
            let far = hidden(&mut app, 500.);
            run_line(&mut app, "/scan");
            app.update();
            assert!(located(&app, near));
            assert!(!located(&app, far));
        }

        #[test]
        fn scan_does_not_reveal_anything() {
            let mut app = app();
            let near = hidden(&mut app, 100.);
            run_line(&mut app, "/scan");
            run(&mut app, 3);
            assert!(still_hidden(&app, near));
        }

        #[test]
        fn the_outline_flashes_and_goes_out_but_the_object_stays_located_and_hidden() {
            let mut app = app();
            let near = hidden(&mut app, 100.);
            run_line(&mut app, "/scan");
            run(&mut app, 3);
            assert_eq!(outlines(&mut app), 1);
            // 100 ms por fotograma: 1,5 s de destello son 15 fotogramas.
            run(&mut app, 20);
            assert_eq!(outlines(&mut app), 0);
            assert!(app.world().get::<Flash>(near).is_none());
            assert!(located(&app, near));
            assert!(still_hidden(&app, near));
        }

        #[test]
        fn scanning_again_after_it_went_out_flashes_again() {
            let mut app = app();
            hidden(&mut app, 100.);
            run_line(&mut app, "/scan");
            run(&mut app, 20);
            assert_eq!(outlines(&mut app), 0);
            run_line(&mut app, "/scan");
            run(&mut app, 3);
            assert_eq!(outlines(&mut app), 1);
        }

        #[test]
        fn scan_is_free_and_clears_the_line() {
            let mut app = app();
            hidden(&mut app, 100.);
            run_line(&mut app, "/scan");
            assert_eq!(app.world().resource::<Energy>().0, 10);
            assert_eq!(
                app.world().resource::<LastResult>().0,
                Some(CodeResult::Applied)
            );
            assert_eq!(app.world().resource::<LastCost>().0, 0);
            assert!(app.world().resource::<InputLine>().0.is_empty());
        }

        #[test]
        fn an_unknown_command_costs_nothing_and_keeps_the_line() {
            let mut app = app();
            let near = hidden(&mut app, 100.);
            run_line(&mut app, "/scna");
            assert_eq!(app.world().resource::<Energy>().0, 10);
            assert_eq!(
                app.world().resource::<LastResult>().0,
                Some(CodeResult::Unsupported)
            );
            let message = app.world().resource::<LastMessage>().0.clone().unwrap();
            assert!(message.contains("/scan"), "{message}");
            assert_eq!(app.world().resource::<InputLine>().0, "/scna");
            assert!(!located(&app, near));
        }

        #[test]
        fn a_command_is_not_read_as_html() {
            let mut app = app();
            run_line(&mut app, "/scan");
            assert_ne!(
                app.world().resource::<LastResult>().0,
                Some(CodeResult::SyntaxError)
            );
        }

        #[test]
        fn scan_without_a_player_does_nothing() {
            let mut app = app();
            let near = hidden(&mut app, 100.);
            let world = app.world_mut();
            let player = world
                .query_filtered::<Entity, With<Player>>()
                .single(world)
                .unwrap();
            world.entity_mut(player).despawn();
            run_line(&mut app, "/scan");
            assert!(!located(&app, near));
            assert_eq!(app.world().resource::<InputLine>().0, "/scan");
        }

        #[test]
        fn scan_twice_is_harmless() {
            let mut app = app();
            let near = hidden(&mut app, 100.);
            run_line(&mut app, "/scan");
            run_line(&mut app, "/scan");
            run(&mut app, 3);
            assert!(located(&app, near));
            assert_eq!(outlines(&mut app), 1);
        }

        #[test]
        fn the_hacker_mode_cannot_pick_a_hidden_object_before_scanning() {
            let mut app = app();
            let near = hidden(&mut app, 100.);
            app.update();
            assert!(app.world().get::<Inspected>(near).is_none());
            tap(&mut app, KeyCode::Tab);
            assert!(app.world().get::<Inspected>(near).is_none());
        }

        #[test]
        fn a_located_object_is_still_not_pickable_until_it_is_revealed() {
            let mut app = app();
            let near = hidden(&mut app, 100.);
            run_line(&mut app, "/scan");
            run(&mut app, 3);
            tap(&mut app, KeyCode::Escape);
            run(&mut app, 3);
            assert!(app.world().get::<Inspected>(near).is_none());
        }

        #[test]
        fn the_ring_appears_and_then_disappears() {
            let mut app = app();
            run_line(&mut app, "/scan");
            assert_eq!(rings(&mut app), 1);
            for _ in 0..10 {
                app.update();
            }
            assert_eq!(rings(&mut app), 0);
        }
    }
}
