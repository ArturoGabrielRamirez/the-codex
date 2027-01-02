//! La pista del modo cerrado y los avisos al Codex de lo que el jugador ya leyó.

use crate::HackMode;
use crate::button::Notice;
use crate::editor::shown_id;
use crate::theme::*;
use bevy::prelude::*;
use codex_core::{
    Discovered, DiscoversOnInspect, HtmlSource, Inspectable, Inspected, ListenEvent, Listens,
};

/// Línea de ayuda; visible solo con el modo cerrado.
#[derive(Component)]
pub(crate) struct Hint;

pub(crate) struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Discovered>()
            .add_systems(Startup, spawn_hint)
            .add_systems(
                Update,
                (
                    show_for_mode.run_if(resource_changed::<HackMode>),
                    fill_hint,
                    (discover_rows, discover_on_inspect).run_if(resource_equals(HackMode::Open)),
                ),
            );
    }
}

fn spawn_hint(mut commands: Commands, font: Res<HackFont>) {
    commands.spawn((
        Hint,
        label("", 18., VALUE, &font.0),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(16.),
            bottom: Val::Px(16.),
            padding: UiRect::axes(Val::Px(10.), Val::Px(6.)),
            border: UiRect::all(Val::Px(1.)),
            ..default()
        },
        BackgroundColor(BACKDROP),
        BorderColor::all(BORDER),
    ));
}

/// Un objeto con `DiscoversOnInspect` enseña sus ids la primera vez que la tarjeta lo muestra con el
/// modo abierto. Cada objeto se avisa una sola vez.
fn discover_on_inspect(
    inspected: Query<(Entity, &DiscoversOnInspect), With<Inspected>>,
    mut discovered: MessageWriter<Discovered>,
    mut done: Local<std::collections::HashSet<Entity>>,
) {
    for (entity, ids) in &inspected {
        if done.insert(entity) {
            for id in ids.0 {
                discovered.write(Discovered::new(id));
            }
        }
    }
}

/// La primera vez que la tarjeta muestra el HTML el jugador conoce los atributos, y la
/// primera vez que muestra `escucha`, el `id`; la primera vez que muestra `evento`, que hay
/// mecanismos que esperan (D-173). Cada uno se avisa una sola vez (Codex).
fn discover_rows(
    html: Query<(), (With<Inspected>, With<HtmlSource>)>,
    listens: Query<(), (With<Inspected>, With<Listens>)>,
    events: Query<(), (With<Inspected>, With<ListenEvent>)>,
    mut discovered: MessageWriter<Discovered>,
    mut sent: Local<(bool, bool, bool)>,
) {
    if !sent.2 && !events.is_empty() {
        sent.2 = true;
        discovered.write(Discovered::new("world.waiting-mechanisms"));
    }
    if !sent.0 && !html.is_empty() {
        sent.0 = true;
        discovered.write(Discovered::new("html.attribute"));
    }
    if !sent.1 && !listens.is_empty() {
        sent.1 = true;
        discovered.write(Discovered::new("html.id"));
    }
}

fn show_for_mode(mode: Res<HackMode>, mut hint: Single<&mut Node, With<Hint>>) {
    hint.display = if *mode == HackMode::Open {
        Display::None
    } else {
        Display::Flex
    };
}

/// Escribe la pista. Solo cuando el objeto, el modo o el aviso cambian. Mientras haya un aviso
/// activo, la pista muestra el aviso.
fn fill_hint(
    mode: Res<HackMode>,
    notice: Res<Notice>,
    object: Query<(Entity, Ref<Inspectable>), With<Inspected>>,
    mut shown: Local<Option<Entity>>,
    mut hint: Single<&mut Text, With<Hint>>,
) {
    let Ok((entity, object)) = object.single() else {
        let lost = shown.take().is_some();
        if lost || notice.is_changed() || mode.is_changed() {
            hint.0 = match &notice.0 {
                Some((text, _)) => text.clone(),
                None => "nada que inspeccionar aquí    [TAB] Escribir".to_string(),
            };
        }
        return;
    };
    // Mover la marca a otro objeto no cambia su `Inspectable`: se detecta por la entidad.
    let moved = *shown != Some(entity);
    *shown = Some(entity);
    if !moved && !object.is_changed() && !mode.is_changed() && !notice.is_changed() {
        return;
    }
    hint.0 = match &notice.0 {
        Some((text, _)) => text.clone(),
        None => format!("{}    [TAB] Inspeccionar", shown_id(&object.id)),
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use codex_core::{Inspectable, ListenerScript};

    #[test]
    fn hint_names_the_object() {
        let mut app = app();
        assert_eq!(text::<Hint>(&mut app), "TEST_001    [TAB] Inspeccionar");
    }

    #[test]
    fn hint_says_nothing_to_inspect_without_a_target() {
        let mut app = app();
        let world = app.world_mut();
        let object = world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap();
        world.entity_mut(object).remove::<Inspected>();
        app.update();
        assert_eq!(
            text::<Hint>(&mut app),
            "nada que inspeccionar aquí    [TAB] Escribir"
        );
    }

    #[test]
    fn hint_follows_the_mark_when_it_moves() {
        let mut app = app();
        let other = app
            .world_mut()
            .spawn(Inspectable {
                id: "OTHER_002".into(),
                material: "Piedra",
                hardness: 60,
            })
            .id();
        let world = app.world_mut();
        let first = world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap();
        world.entity_mut(first).remove::<Inspected>();
        world.entity_mut(other).insert(Inspected);
        app.update();
        assert_eq!(text::<Hint>(&mut app), "OTHER_002    [TAB] Inspeccionar");
    }

    #[test]
    fn hint_is_anchored_bottom_right() {
        let mut app = app();
        let world = app.world_mut();
        let node = world
            .query_filtered::<&Node, With<Hint>>()
            .single(world)
            .unwrap();
        assert_eq!(node.position_type, PositionType::Absolute);
        assert_eq!(node.right, Val::Px(16.));
        assert_eq!(node.bottom, Val::Px(16.));
    }

    fn marked(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap()
    }

    #[test]
    fn opening_with_an_html_object_discovers_attribute_once() {
        let mut app = app();
        crate::seen::watch(&mut app);
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(HtmlSource("<div></div>".into()));
        tap(&mut app, KeyCode::Tab);
        app.update();
        app.update();
        assert_eq!(crate::seen::ids(&app), ["html.attribute"]);
    }

    #[test]
    fn opening_with_a_marked_discoverer_emits_each_id_once() {
        let mut app = app();
        crate::seen::watch(&mut app);
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(DiscoversOnInspect(&["a.one", "b.two"]));
        tap(&mut app, KeyCode::Tab);
        assert_eq!(crate::seen::ids(&app), ["a.one", "b.two"]);
        tap(&mut app, KeyCode::Escape);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(crate::seen::ids(&app), ["a.one", "b.two"]);
    }

    #[test]
    fn nothing_is_discovered_with_the_mode_closed_by_a_discoverer() {
        let mut app = app();
        crate::seen::watch(&mut app);
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(DiscoversOnInspect(&["a.one"]));
        app.update();
        app.update();
        assert!(crate::seen::ids(&app).is_empty());
    }

    #[test]
    fn an_object_without_the_component_emits_no_new_ids() {
        let mut app = app();
        crate::seen::watch(&mut app);
        tap(&mut app, KeyCode::Tab);
        assert!(
            crate::seen::ids(&app)
                .iter()
                .all(|i| i.starts_with("html."))
        );
    }

    #[test]
    fn two_different_objects_each_emit_once() {
        let mut app = app();
        crate::seen::watch(&mut app);
        let first = marked(&mut app);
        app.world_mut()
            .entity_mut(first)
            .insert(DiscoversOnInspect(&["a.one"]));
        tap(&mut app, KeyCode::Tab);
        let second = app
            .world_mut()
            .spawn((
                Inspectable {
                    id: "OTHER".into(),
                    material: "Piedra",
                    hardness: 1,
                },
                DiscoversOnInspect(&["b.two"]),
            ))
            .id();
        app.world_mut().entity_mut(first).remove::<Inspected>();
        app.world_mut().entity_mut(second).insert(Inspected);
        app.update();
        app.world_mut().entity_mut(second).remove::<Inspected>();
        app.world_mut().entity_mut(first).insert(Inspected);
        app.update();
        assert_eq!(crate::seen::ids(&app), ["a.one", "b.two"]);
    }

    #[test]
    fn an_object_that_listens_discovers_id() {
        let mut app = app();
        crate::seen::watch(&mut app);
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(Listens("light-btn".into()));
        tap(&mut app, KeyCode::Tab);
        assert_eq!(crate::seen::ids(&app), ["html.id"]);
    }

    #[test]
    fn nothing_is_discovered_with_the_mode_closed() {
        let mut app = app();
        crate::seen::watch(&mut app);
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert((HtmlSource("<div></div>".into()), Listens("x".into())));
        app.update();
        assert!(crate::seen::ids(&app).is_empty());
    }

    #[test]
    fn an_object_with_an_event_discovers_waiting_mechanisms_once() {
        let mut app = app();
        crate::seen::watch(&mut app);
        let first = marked(&mut app);
        let event = ListenEvent {
            event: "click",
            action: "abrir".into(),
        };
        app.world_mut().entity_mut(first).insert(event.clone());
        tap(&mut app, KeyCode::Tab);
        let second = app
            .world_mut()
            .spawn((
                Inspectable {
                    id: "OTHER".into(),
                    material: "Metal",
                    hardness: 80,
                },
                event,
            ))
            .id();
        app.world_mut().entity_mut(first).remove::<Inspected>();
        app.world_mut().entity_mut(second).insert(Inspected);
        app.update();
        assert_eq!(crate::seen::ids(&app), ["world.waiting-mechanisms"]);
    }

    #[test]
    fn a_script_alone_discovers_nothing() {
        let mut app = app();
        crate::seen::watch(&mut app);
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(ListenerScript("x".into()));
        tap(&mut app, KeyCode::Tab);
        assert!(crate::seen::ids(&app).is_empty());
    }

    #[test]
    fn the_hint_is_only_shown_with_the_mode_closed() {
        let mut app = app();
        assert_eq!(display::<Hint>(&mut app), Display::Flex);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(display::<Hint>(&mut app), Display::None);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(display::<Hint>(&mut app), Display::Flex);
    }

    #[test]
    fn an_empty_id_shows_as_sin_id_in_the_hint() {
        let mut app = app();
        let e = marked(&mut app);
        app.world_mut().get_mut::<Inspectable>(e).unwrap().id = "".into();
        app.update();
        assert!(text::<Hint>(&mut app).starts_with("(sin id)"));
    }
}
