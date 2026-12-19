//! La compuerta `GATE_01` ([D-170]): un mecanismo con un listener ya escrito que espera un
//! `<button id="gate-btn">` ([D-008]). Es visible desde el inicio y responde siempre, haya luz o
//! no. Al abrirse sube y deja de frenar al jugador y al material; abierta, queda abierta, también
//! al morir: no es un `RoomObject`.
//!
//! Tiene su propio sistema, como el panel de luz; con un tercer mecanismo se pasa a un listener
//! genérico ([D-169]).
//!
//! [D-008]: ../../../docs/07-audit/decision-log.md
//! [D-169]: ../../../docs/07-audit/decision-log.md
//! [D-170]: ../../../docs/07-audit/decision-log.md

use bevy::prelude::*;
use codex_core::{
    Collider, ControlHandled, ControlPressed, GATE_BUTTON_ID, GateState, HtmlReveal, HtmlSource,
    Inspectable, ListenEvent, ListenerScript, Listens, Solid,
};

use crate::FLOOR_TOP;

/// Borde de arriba de la escena (960 × 540 centrada en el origen).
const SCENE_TOP: f32 = 270.;

/// Centro horizontal de la compuerta: tapa el nicho que queda hasta la pared derecha. Provisorio.
pub(crate) const GATE_X: f32 = 400.;

/// Mitad del ancho y del alto: va del piso al borde de arriba, así no se puede saltar.
pub(crate) const GATE_HALF: Vec2 = Vec2::new(12., (SCENE_TOP - FLOOR_TOP) / 2.);

/// Lo que tarda en subir al abrirse, en segundos.
pub(crate) const GATE_RISE_SECS: f32 = 0.5;

/// Gris metálico: arte provisional.
const GATE_COLOR: Color = Color::srgb(0.36, 0.4, 0.46);

/// La compuerta está subiendo; al terminar el `Timer` queda fuera de la escena.
#[derive(Component)]
pub(crate) struct Rising(Timer);

pub(crate) fn spawn_gate(mut commands: Commands) {
    commands.spawn((
        Inspectable {
            id: "GATE_01".into(),
            material: "Metal",
            hardness: 80,
        },
        Listens(GATE_BUTTON_ID.into()),
        ListenEvent {
            event: "click",
            action: "abrir".into(),
        },
        // Lo que el jugador va a poder leer en W3 (D-008); en la slice el panel muestra `???`.
        ListenerScript(
            r#"document.getElementById("gate-btn").addEventListener("click", () => gate.open());"#
                .into(),
        ),
        HtmlSource(r#"<div id="GATE_01">???</div>"#.into()),
        HtmlReveal {
            when_button_id: GATE_BUTTON_ID,
            then: format!(r#"<div id="GATE_01"><button id="{GATE_BUTTON_ID}"></button></div>"#)
                .into(),
        },
        GateState::Closed,
        Solid,
        Collider { half: GATE_HALF },
        Sprite::from_color(GATE_COLOR, 2. * GATE_HALF),
        Transform::from_xyz(GATE_X, FLOOR_TOP + GATE_HALF.y, 1.),
    ));
}

/// `gate-btn` abre la compuerta: responde siempre, también ya abierta, como el panel de luz. Al
/// abrirse deja de bloquear en el acto (para no aplastar a nadie mientras sube): sin `Solid` el
/// jugador pasa, y sin `Collider` tampoco frena el material (`sim_view::sync_solids`).
pub(crate) fn press_gate_button(
    mut commands: Commands,
    mut pressed: MessageReader<ControlPressed>,
    mut handled: MessageWriter<ControlHandled>,
    mut gates: Query<(Entity, &mut GateState)>,
) {
    for control in pressed.read() {
        if control.id != GATE_BUTTON_ID {
            continue;
        }
        handled.write(ControlHandled {
            id: control.id.clone(),
        });
        for (entity, mut state) in &mut gates {
            if *state == GateState::Closed {
                *state = GateState::Open;
                commands
                    .entity(entity)
                    .remove::<(Solid, Collider)>()
                    .insert(Rising(Timer::from_seconds(GATE_RISE_SECS, TimerMode::Once)));
            }
        }
    }
}

/// Sube la compuerta abierta hasta dejarla fuera de la escena.
pub(crate) fn raise_gate(
    mut commands: Commands,
    time: Res<Time>,
    mut rising: Query<(Entity, &mut Rising, &mut Transform)>,
) {
    let closed_y = FLOOR_TOP + GATE_HALF.y;
    for (entity, mut rise, mut transform) in &mut rising {
        rise.0.tick(time.delta());
        transform.translation.y = closed_y + 2. * GATE_HALF.y * rise.0.fraction();
        if rise.0.is_finished() {
            commands.entity(entity).remove::<Rising>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WorldPlugin;
    use bevy::time::TimeUpdateStrategy;
    use codex_core::{
        Collider, ControlHandled, ControlPressed, GateState, Inspectable, LightPanelState,
        ListenEvent, ListenerScript, Listens, RoomReset, Simulation, Solid, Unscanned,
    };
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_plugins(WorldPlugin);
        app.update();
        app
    }

    fn press(app: &mut App, id: &str) {
        app.world_mut()
            .write_message(ControlPressed { id: id.into() });
        app.update();
    }

    fn gate(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<GateState>>()
            .single(world)
            .unwrap()
    }

    fn state(app: &mut App) -> GateState {
        let e = gate(app);
        *app.world().get::<GateState>(e).unwrap()
    }

    fn blocks(app: &mut App) -> (bool, bool) {
        let e = gate(app);
        let entity = app.world().entity(e);
        (entity.contains::<Solid>(), entity.contains::<Collider>())
    }

    /// Los `ControlHandled` escritos desde el último fotograma, por id.
    fn handled(app: &mut App) -> Vec<String> {
        let mut cursor = app
            .world_mut()
            .resource_mut::<Messages<ControlHandled>>()
            .get_cursor();
        let messages = app.world().resource::<Messages<ControlHandled>>();
        cursor.read(messages).map(|h| h.id.clone()).collect()
    }

    #[test]
    fn the_gate_starts_closed_solid_and_visible() {
        let mut app = app();
        assert_eq!(state(&mut app), GateState::Closed);
        assert_eq!(blocks(&mut app), (true, true));
        let e = gate(&mut app);
        let entity = app.world().entity(e);
        assert!(!entity.contains::<Unscanned>());
        assert_ne!(entity.get::<Visibility>(), Some(&Visibility::Hidden));
        assert_eq!(entity.get::<Inspectable>().unwrap().id, "GATE_01");
    }

    #[test]
    fn the_gate_shows_what_it_listens_and_its_event() {
        let mut app = app();
        let e = gate(&mut app);
        let entity = app.world().entity(e);
        assert_eq!(entity.get::<Listens>().unwrap().0, "gate-btn");
        assert_eq!(
            entity.get::<ListenEvent>(),
            Some(&ListenEvent {
                event: "click",
                action: "abrir".into()
            })
        );
        assert!(entity.contains::<ListenerScript>());
    }

    #[test]
    fn gate_btn_opens_it_and_removes_solid_and_collider() {
        let mut app = app();
        press(&mut app, "gate-btn");
        assert_eq!(state(&mut app), GateState::Open);
        assert_eq!(blocks(&mut app), (false, false));
        assert!(handled(&mut app).contains(&"gate-btn".to_string()));
    }

    #[test]
    fn a_wrong_id_leaves_it_closed_and_unhandled() {
        let mut app = app();
        press(&mut app, "gatebtn");
        assert_eq!(state(&mut app), GateState::Closed);
        assert_eq!(blocks(&mut app), (true, true));
        assert!(!handled(&mut app).contains(&"gatebtn".to_string()));
    }

    #[test]
    fn a_second_press_is_handled_and_keeps_it_open() {
        let mut app = app();
        press(&mut app, "gate-btn");
        for _ in 0..20 {
            app.update();
        }
        press(&mut app, "gate-btn");
        assert_eq!(state(&mut app), GateState::Open);
        assert!(handled(&mut app).contains(&"gate-btn".to_string()));
    }

    #[test]
    fn it_rises_out_of_the_way() {
        let mut app = app();
        let e = gate(&mut app);
        let before = app.world().get::<Transform>(e).unwrap().translation.y;
        press(&mut app, "gate-btn");
        for _ in 0..20 {
            app.update();
        }
        let after = app.world().get::<Transform>(e).unwrap().translation.y;
        assert!(after - before >= 2. * GATE_HALF.y, "{before} → {after}");
        assert!(!app.world().entity(e).contains::<Rising>());
    }

    #[test]
    fn the_gate_stays_open_after_a_room_reset() {
        let mut app = app();
        press(&mut app, "gate-btn");
        app.world_mut().write_message(RoomReset);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(state(&mut app), GateState::Open);
        assert_eq!(blocks(&mut app), (false, false));
    }

    #[test]
    fn the_light_panel_shows_its_event() {
        let mut app = app();
        let world = app.world_mut();
        let (event, script) = world
            .query_filtered::<(&ListenEvent, Has<ListenerScript>), With<LightPanelState>>()
            .single(world)
            .unwrap();
        assert_eq!(
            event,
            &ListenEvent {
                event: "click",
                action: "encender".into()
            }
        );
        assert!(script);
    }
}
