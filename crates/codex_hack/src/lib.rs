use bevy::{input::InputSystems, prelude::*};
mod button;
mod editor;
mod panel;
mod scanner;

use codex_core::Simulation;

pub struct HackPlugin;

impl Plugin for HackPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HackMode>()
            .add_plugins((
                panel::PanelPlugin,
                scanner::ScannerPlugin,
                editor::EditorPlugin,
                button::ButtonPlugin,
            ))
            .add_systems(
                PreUpdate,
                (
                    update_mode,
                    sync_simulation.run_if(resource_changed::<HackMode>),
                )
                    .chain()
                    .after(InputSystems),
            );
    }
}

/// Si el Hacker Mode está abierto. De acá se deriva la pausa de `Simulation`.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HackMode {
    #[default]
    Closed,
    Open,
}

/// `Tab` solo abre y `Esc` solo cierra: con el panel abierto, `Tab` es una tecla más del teclado.
/// Con ambas a la vez, gana cerrar si estaba abierto. Se abre aunque no haya objeto que inspeccionar:
/// con el editor de HTML hace falta poder escribir también en un lugar vacío (D-141).
fn next_mode(mode: HackMode, tab: bool, esc: bool) -> HackMode {
    match mode {
        HackMode::Closed if tab => HackMode::Open,
        HackMode::Open if esc => HackMode::Closed,
        other => other,
    }
}

/// Aplica `Tab` y `Esc` al modo. Solo escribe si cambió, para no marcar el recurso sin motivo.
pub(crate) fn update_mode(keys: Res<ButtonInput<KeyCode>>, mut mode: ResMut<HackMode>) {
    let next = next_mode(
        *mode,
        keys.just_pressed(KeyCode::Tab),
        keys.just_pressed(KeyCode::Escape),
    );
    if next != *mode {
        *mode = next;
    }
}

/// Copia el modo a la pausa del mundo. Solo corre cuando el modo cambia, así no pisa
/// una pausa puesta por otro sistema.
fn sync_simulation(mode: Res<HackMode>, mut simulation: ResMut<Simulation>) {
    *simulation = match *mode {
        HackMode::Open => Simulation::Paused,
        HackMode::Closed => Simulation::Running,
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_core::{Inspectable, Inspected, Unscanned};

    #[test]
    fn closed_opens_with_tab() {
        assert_eq!(next_mode(HackMode::Closed, true, false), HackMode::Open);
    }

    #[test]
    fn tab_does_nothing_when_open() {
        assert_eq!(next_mode(HackMode::Open, true, false), HackMode::Open);
    }

    #[test]
    fn open_closes_with_esc() {
        assert_eq!(next_mode(HackMode::Open, false, true), HackMode::Closed);
    }

    #[test]
    fn esc_does_nothing_when_closed() {
        assert_eq!(next_mode(HackMode::Closed, false, true), HackMode::Closed);
    }

    #[test]
    fn tab_and_esc_together_close_when_open() {
        assert_eq!(next_mode(HackMode::Open, true, true), HackMode::Closed);
    }

    #[test]
    fn tab_and_esc_together_open_when_closed() {
        assert_eq!(next_mode(HackMode::Closed, true, true), HackMode::Open);
    }

    #[test]
    fn tab_opens_even_without_a_target() {
        assert_eq!(next_mode(HackMode::Closed, true, false), HackMode::Open);
    }

    #[test]
    fn esc_closes_even_without_target() {
        assert_eq!(next_mode(HackMode::Open, false, true), HackMode::Closed);
    }

    #[test]
    fn no_keys_keep_the_mode() {
        for mode in [HackMode::Closed, HackMode::Open] {
            assert_eq!(next_mode(mode, false, false), mode);
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .add_plugins(HackPlugin);
        app.world_mut().spawn((
            Inspectable {
                id: "TEST_001".into(),
                material: "Madera",
                hardness: 25,
            },
            Inspected,
        ));
        app.update();
        app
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

    #[test]
    fn tab_with_nothing_marked_still_opens_and_pauses() {
        let mut app = app();
        let world = app.world_mut();
        let object = world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap();
        world.entity_mut(object).remove::<Inspected>();
        tap(&mut app, KeyCode::Tab);
        assert_eq!(state(&app), (HackMode::Open, &Simulation::Paused));
        tap(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), (HackMode::Closed, &Simulation::Running));
    }

    fn state(app: &App) -> (HackMode, &Simulation) {
        (
            *app.world().resource::<HackMode>(),
            app.world().resource::<Simulation>(),
        )
    }

    #[test]
    fn tab_opens_and_pauses() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        assert_eq!(state(&app), (HackMode::Open, &Simulation::Paused));
    }

    #[test]
    fn tab_while_open_keeps_it_open() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(state(&app), (HackMode::Open, &Simulation::Paused));
    }

    #[test]
    fn esc_closes_and_resumes() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), (HackMode::Closed, &Simulation::Running));
    }

    #[test]
    fn esc_when_closed_keeps_running() {
        let mut app = app();
        tap(&mut app, KeyCode::Escape);
        assert_eq!(state(&app), (HackMode::Closed, &Simulation::Running));
    }

    #[test]
    fn holding_tab_does_not_flicker() {
        let mut app = app();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Tab);
        for _ in 0..3 {
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
        }
        assert_eq!(state(&app), (HackMode::Open, &Simulation::Paused));
    }

    #[test]
    fn external_pause_is_not_overwritten() {
        let mut app = app();
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        app.update();
        assert_eq!(state(&app), (HackMode::Closed, &Simulation::Paused));
    }

    /// Quita la marca al objeto que trae `app()` y crea uno oculto, marcado o no.
    fn hidden(app: &mut App, marked: bool) -> Entity {
        let world = app.world_mut();
        let existing = world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap();
        world.entity_mut(existing).remove::<Inspected>();
        let object = world
            .spawn((
                Inspectable {
                    id: "HIDDEN_001".into(),
                    material: "Circuito",
                    hardness: 10,
                },
                Unscanned,
                Visibility::Hidden,
            ))
            .id();
        if marked {
            world.entity_mut(object).insert(Inspected);
        }
        object
    }

    fn visibility(app: &App, object: Entity) -> Visibility {
        *app.world().get::<Visibility>(object).unwrap()
    }

    #[test]
    fn tab_reveals_the_marked_unscanned_object() {
        let mut app = app();
        let object = hidden(&mut app, true);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(visibility(&app, object), Visibility::Inherited);
        assert!(app.world().get::<Unscanned>(object).is_none());
    }

    #[test]
    fn a_closed_mode_does_not_reveal_a_marked_object() {
        let mut app = app();
        let object = hidden(&mut app, true);
        app.update();
        assert_eq!(visibility(&app, object), Visibility::Hidden);
        assert!(app.world().get::<Unscanned>(object).is_some());
    }

    #[test]
    fn tab_does_not_reveal_an_unmarked_unscanned_object() {
        let mut app = app();
        let object = hidden(&mut app, false);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(visibility(&app, object), Visibility::Hidden);
        assert!(app.world().get::<Unscanned>(object).is_some());
    }

    #[test]
    fn tab_with_nothing_marked_reveals_nothing() {
        let mut app = app();
        let object = hidden(&mut app, false);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(app.world().resource::<HackMode>(), &HackMode::Open);
        assert_eq!(visibility(&app, object), Visibility::Hidden);
    }

    #[test]
    fn an_object_marked_while_open_is_revealed() {
        let mut app = app();
        let object = hidden(&mut app, false);
        tap(&mut app, KeyCode::Tab);
        app.world_mut().entity_mut(object).insert(Inspected);
        app.update();
        assert_eq!(visibility(&app, object), Visibility::Inherited);
    }

    #[test]
    fn a_revealed_object_stays_revealed() {
        let mut app = app();
        let object = hidden(&mut app, true);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Escape);
        app.world_mut().entity_mut(object).remove::<Inspected>();
        app.update();
        assert_eq!(visibility(&app, object), Visibility::Inherited);
    }
}
