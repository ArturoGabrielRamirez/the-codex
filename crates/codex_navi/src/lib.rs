//! NAVI: la voz que comenta lo que el jugador hace. Escucha mensajes de `codex_core` y no
//! depende del mundo. Los textos están en `lines.rs` y las reglas de cuándo hablar en `script.rs`.

mod bubble;
mod console_box;
mod hold;
mod lines;
mod pages;
mod portrait;
mod script;

pub use bubble::{Bubble, advance_pressed};
pub use lines::{Failure, LineId};
pub use pages::paginate;
pub use script::{Script, Trigger};

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::input::InputSystems;
use bevy::{prelude::*, ui::UiSystems};
use codex_core::{
    ControlHandled, GATE_BUTTON_ID, Happened, Inspectable, Inspected, Rested, RoomReset,
};
use codex_hack::HackMode;

/// Semilla de las frases sueltas: el reloj, así cada partida comenta distinto.
fn session_seed() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as u32)
}

/// Tecla de prueba: olvida lo dicho para repetir el recorrido.
const FORGET_KEY: KeyCode = KeyCode::F3;

pub struct NaviPlugin;

impl Plugin for NaviPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Happened>()
            .add_message::<Rested>()
            .add_message::<ControlHandled>()
            .add_message::<RoomReset>()
            .insert_resource(Script::new(session_seed()))
            .init_resource::<Bubble>()
            .init_resource::<codex_core::Simulation>()
            .add_systems(Startup, greet)
            .add_systems(
                PostStartup,
                (
                    bubble::spawn_bubble,
                    console_box::spawn_box,
                    hold::spawn_veil,
                ),
            )
            .add_systems(PreUpdate, hold::mute_input.after(InputSystems))
            // En `PostUpdate`, antes de acomodar la interfaz: así lee todo lo que pasó en el cuadro.
            .add_systems(
                PostUpdate,
                (
                    listen,
                    watch_inspector,
                    forget_on_key,
                    bubble::drive_bubble,
                    bubble::show_bubble,
                    console_box::show_box,
                    hold::pause_for_dialogue,
                )
                    .chain()
                    .before(UiSystems::Prepare),
            );
    }
}

fn greet(mut script: ResMut<Script>) {
    script.react(Trigger::Start);
}

fn listen(
    mut happened: MessageReader<Happened>,
    mut rested: MessageReader<Rested>,
    mut handled: MessageReader<ControlHandled>,
    mut reset: MessageReader<RoomReset>,
    mut script: ResMut<Script>,
) {
    for what in happened.read() {
        script.react(Trigger::Happened(what.clone()));
    }
    if rested.read().count() > 0 {
        script.react(Trigger::Rested);
    }
    for control in handled.read() {
        script.react(Trigger::ControlAnswered);
        if control.id == GATE_BUTTON_ID {
            script.react(Trigger::GateOpened);
        }
    }
    if reset.read().count() > 0 {
        script.drop_queue();
    }
}

/// Con el Hacker Mode abierto, avisa qué objeto de interés muestra el panel. Solo reacciona a
/// cambios de marca o de modo.
fn watch_inspector(
    mode: Res<HackMode>,
    inspected: Query<Ref<Inspected>>,
    objects: Query<&Inspectable, With<Inspected>>,
    mut script: ResMut<Script>,
) {
    if *mode != HackMode::Open || !(mode.is_changed() || inspected.iter().any(|i| i.is_added())) {
        return;
    }
    for object in &objects {
        match object.id.as_ref() {
            "GATE_01" => script.react(Trigger::GateMarked),
            "SIGN_01" => script.react(Trigger::SignMarked),
            _ => {}
        }
    }
}

fn forget_on_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut script: ResMut<Script>,
    mut bubble: ResMut<Bubble>,
) {
    if keys.just_pressed(FORGET_KEY) {
        script.forget();
        bubble.close();
        script.react(Trigger::Start);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use codex_book::BookMode;
    use codex_core::{Inspectable, Inspected};
    use codex_hack::{HackFont, HackMode};
    use std::time::Duration;

    /// NAVI sola, con pasos de medio segundo y el saludo ya en pantalla.
    pub(crate) fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                500,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<HackMode>()
            .init_resource::<BookMode>()
            .insert_resource(HackFont(Handle::default()))
            .add_plugins(NaviPlugin);
        app.update();
        app
    }

    pub(crate) fn page(app: &App) -> Option<String> {
        app.world().resource::<Bubble>().page().map(str::to_string)
    }

    pub(crate) fn tap(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    }

    /// Cierra lo que esté en pantalla y lo que haya en la fila.
    fn silence(app: &mut App) {
        while page(app).is_some() {
            tap(app, KeyCode::KeyQ);
        }
    }

    #[test]
    fn each_session_rolls_differently() {
        let first = session_seed();
        std::thread::sleep(Duration::from_millis(2));
        assert_ne!(first, session_seed());
    }

    #[test]
    fn the_room_starts_with_the_greeting() {
        assert!(page(&app()).unwrap().contains("¿H-hola?"));
    }

    #[test]
    fn the_gate_is_marked_only_with_the_mode_open() {
        let mut app = app();
        silence(&mut app);
        app.world_mut().spawn((
            Inspectable {
                id: "GATE_01".into(),
                material: "Metal",
                hardness: 80,
            },
            Inspected,
        ));
        app.update();
        assert_eq!(page(&app), None);
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Open;
        app.update();
        app.update();
        assert!(page(&app).unwrap().contains("Alguien escribió"));
    }

    #[test]
    fn a_message_from_the_game_becomes_a_line() {
        let mut app = app();
        silence(&mut app);
        app.world_mut().write_message(codex_core::Rested);
        app.update();
        assert!(page(&app).unwrap().starts_with("N…"));
    }

    #[test]
    fn a_failed_line_becomes_a_comment() {
        let mut app = app();
        silence(&mut app);
        app.world_mut()
            .write_message(Happened::CodeRun(codex_core::CodeResult::SyntaxError));
        app.update();
        assert!(page(&app).unwrap().contains("Eso no llegó a ser código"));
    }

    #[test]
    fn a_silent_button_answered_while_reading_is_not_mentioned() {
        let mut app = app();
        let button = app.world_mut().spawn_empty().id();
        app.world_mut()
            .write_message(Happened::ButtonWithoutEffect {
                button,
                id: "lightbtn".into(),
            });
        app.update();
        app.world_mut().write_message(ControlHandled {
            id: "light-btn".into(),
        });
        app.update();
        silence(&mut app);
        app.update();
        assert_eq!(page(&app), None);
    }

    #[test]
    fn a_jump_while_reading_is_not_said_later() {
        let mut app = app();
        let jump = codex_core::Happened::PlayerJumped;
        app.world_mut().write_message(jump.clone());
        app.update();
        silence(&mut app);
        assert_eq!(page(&app), None, "el salto quedó viejo");
        // En la próxima ocasión, con el globo libre, sí.
        app.world_mut().write_message(jump);
        app.update();
        assert!(page(&app).unwrap().contains("Tenés piernas"));
    }

    #[test]
    fn a_line_that_matters_waits_its_turn() {
        let mut app = app();
        app.world_mut().write_message(codex_core::Rested);
        app.update();
        assert!(page(&app).unwrap().contains("¿H-hola?"));
        while page(&app).is_some_and(|p| !p.starts_with("N…")) {
            tap(&mut app, KeyCode::KeyQ);
            app.update();
        }
        assert!(page(&app).unwrap().starts_with("N…"));
    }

    #[test]
    fn the_kick_can_answer_the_line_on_screen() {
        let mut app = app();
        silence(&mut app);
        app.world_mut()
            .write_message(codex_core::Happened::NaranjosoSpotted);
        app.update();
        app.world_mut()
            .write_message(codex_core::Happened::NaranjosoKicked);
        app.update();
        tap(&mut app, KeyCode::KeyQ);
        app.update();
        assert!(page(&app).unwrap().contains("Retiro lo dicho"));
    }

    fn simulation(app: &App) -> &codex_core::Simulation {
        app.world().resource::<codex_core::Simulation>()
    }

    fn press_and_update(app: &mut App, key: KeyCode) -> bool {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        let survived = keys.pressed(key);
        keys.release(key);
        keys.clear();
        survived
    }

    #[test]
    fn the_greeting_holds_the_room_until_it_is_closed() {
        let mut app = app();
        assert_eq!(*simulation(&app), codex_core::Simulation::Paused);
        for key in [KeyCode::Tab, KeyCode::KeyC, KeyCode::KeyD, KeyCode::Space] {
            assert!(!press_and_update(&mut app, key), "{key:?}");
        }
        silence(&mut app);
        app.update();
        assert_eq!(*simulation(&app), codex_core::Simulation::Running);
        assert!(press_and_update(&mut app, KeyCode::KeyD));
    }

    #[test]
    fn the_n_holds_too_but_a_passing_comment_does_not() {
        let mut app = app();
        silence(&mut app);
        app.world_mut()
            .write_message(codex_core::Happened::PlayerJumped);
        app.update();
        assert_eq!(*simulation(&app), codex_core::Simulation::Running);
        assert!(press_and_update(&mut app, KeyCode::KeyD));
        silence(&mut app);
        app.world_mut().write_message(codex_core::Rested);
        app.update();
        assert_eq!(*simulation(&app), codex_core::Simulation::Paused);
    }

    #[test]
    fn with_the_hacker_mode_open_it_holds_only_after_closing_it() {
        let mut app = app();
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Open;
        app.update();
        assert!(press_and_update(&mut app, KeyCode::Escape));
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Closed;
        app.update();
        assert_eq!(*simulation(&app), codex_core::Simulation::Paused);
        assert!(!press_and_update(&mut app, KeyCode::Tab));
    }

    #[test]
    fn f3_greets_again() {
        let mut app = app();
        silence(&mut app);
        tap(&mut app, KeyCode::F3);
        app.update();
        assert!(page(&app).unwrap().contains("¿H-hola?"));
    }
}
