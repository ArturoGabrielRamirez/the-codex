//! Interfaz del Hacker Mode: una pista con el modo cerrado y un panel con el modo abierto.

use crate::HackMode;
use crate::button::Notice;
use crate::editor::shown_id;
use crate::theme::*;
use bevy::prelude::*;
use codex_core::{
    Discovered, DiscoversOnInspect, HtmlSource, Inspectable, Inspected, ListenEvent,
    ListenerScript, Listens,
};

/// Espacio entre secciones del panel.
const SECTION_GAP: f32 = 8.;

/// Barra superior del panel, con el nombre del modo.
#[derive(Component)]
pub(crate) struct TitleBar;

/// Caja con los datos del objeto; visible solo con el modo abierto.
#[derive(Component)]
pub(crate) struct Panel;

/// Línea de ayuda; visible solo con el modo cerrado.
#[derive(Component)]
pub(crate) struct Hint;

/// Sección con los datos del elemento (id, material, dureza, escucha, html).
#[derive(Component)]
pub(crate) struct DataSection;

/// Cada dato del objeto que muestra el panel.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Id,
    Material,
    Hardness,
}

/// Etiqueta fija de una fila del panel ("ID", "Material", "Dureza").
#[derive(Component)]
pub(crate) struct RowLabel;

/// La fila `escucha:` completa; se oculta si el objeto no tiene `Listens`.
#[derive(Component)]
pub(crate) struct ListensRow;

/// El valor de la fila `escucha:`: `id "light-btn"`.
#[derive(Component)]
pub(crate) struct ListensText;

/// La fila `evento:` completa; se oculta si el objeto no tiene `ListenEvent` (D-171).
#[derive(Component)]
pub(crate) struct EventRow;

/// El valor de la fila `evento:`: `click → abrir`.
#[derive(Component)]
pub(crate) struct EventText;

/// La fila `script:` completa; se oculta si el objeto no tiene `ListenerScript` (D-171).
#[derive(Component)]
pub(crate) struct ScriptRow;

/// El valor de la fila `script:`: siempre `???` en la slice, nunca el código.
#[derive(Component)]
pub(crate) struct ScriptText;

/// Lo que muestra la fila `script:` en la slice: el script existe pero todavía no se lee (D-171).
const UNREADABLE_SCRIPT: &str = "???";

/// La fila `html:` completa (etiqueta y valor); se oculta si el objeto no tiene `HtmlSource`.
#[derive(Component)]
pub(crate) struct HtmlRow;

/// El valor de la fila `html:`: el elemento tal como se escribiría.
#[derive(Component)]
pub(crate) struct HtmlText;

pub(crate) struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Discovered>()
            .add_systems(Startup, spawn_ui)
            .add_systems(
                Update,
                (
                    show_for_mode.run_if(resource_changed::<HackMode>),
                    fill_ui,
                    show_listens,
                    show_event,
                    show_script,
                    show_html,
                    (discover_rows, discover_on_inspect).run_if(resource_equals(HackMode::Open)),
                ),
            );
    }
}

/// Aire entre el panel y los bordes de arriba y de la derecha.
const PANEL_MARGIN: f32 = 16.;

fn spawn_ui(mut commands: Commands, font: Res<HackFont>) {
    let font = &font.0;
    commands.spawn((
        Hint,
        label("", 18., VALUE, font),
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
    commands
        // Arriba a la derecha, así abajo queda lugar para el globo de NAVI, y por encima de él.
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(PANEL_MARGIN),
                right: Val::Px(PANEL_MARGIN),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::FlexStart,
                ..default()
            },
            GlobalZIndex(8),
        ))
        .with_children(|root| {
            root.spawn((
                Panel,
                Node {
                    display: Display::None,
                    width: Val::Px(420.),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                BackgroundColor(BACKDROP),
                BorderColor::all(BORDER),
            ))
            .with_children(|panel| {
                panel
                    .spawn((
                        TitleBar,
                        Node {
                            padding: UiRect::axes(Val::Px(8.), Val::Px(2.)),
                            ..default()
                        },
                        BackgroundColor(BORDER),
                    ))
                    .with_children(|bar| {
                        bar.spawn(label("HACKER_MODE", 14., ON_BAR, font));
                    });
                panel
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(8.)),
                        row_gap: Val::Px(SECTION_GAP),
                        ..default()
                    })
                    .with_children(|body| {
                        body.spawn((DataSection, section(DATA_BG, DATA_BORDER)))
                            .with_children(|data| {
                                data.spawn(label("ELEMENTO", 12., LABEL, font));
                                for (field, name) in [
                                    (Field::Id, "id:"),
                                    (Field::Material, "material:"),
                                    (Field::Hardness, "dureza:"),
                                ] {
                                    data.spawn(Node {
                                        justify_content: JustifyContent::SpaceBetween,
                                        column_gap: Val::Px(12.),
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        row.spawn((RowLabel, label(name, 14., LABEL, font)));
                                        row.spawn((
                                            field,
                                            label("", 14., VALUE, font),
                                            TextLayout::new_with_linebreak(LineBreak::AnyCharacter),
                                            Node {
                                                max_width: Val::Percent(70.),
                                                ..default()
                                            },
                                        ));
                                    });
                                }
                                data.spawn((
                                    ListensRow,
                                    Node {
                                        justify_content: JustifyContent::SpaceBetween,
                                        column_gap: Val::Px(12.),
                                        display: Display::None,
                                        ..default()
                                    },
                                ))
                                .with_children(|row| {
                                    row.spawn((RowLabel, label("escucha:", 14., LABEL, font)));
                                    row.spawn((
                                        ListensText,
                                        label("", 14., VALUE, font),
                                        TextLayout::new_with_linebreak(LineBreak::AnyCharacter),
                                        Node {
                                            max_width: Val::Percent(70.),
                                            ..default()
                                        },
                                    ));
                                });
                                listener_row(data, EventRow, "evento:", EventText, VALUE, font);
                                // Atenuado: el script existe, pero todavía no se lee (D-171).
                                listener_row(data, ScriptRow, "script:", ScriptText, LABEL, font);
                                data.spawn((
                                    HtmlRow,
                                    Node {
                                        flex_direction: FlexDirection::Column,
                                        display: Display::None,
                                        ..default()
                                    },
                                ))
                                .with_children(|row| {
                                    row.spawn((RowLabel, label("html:", 14., LABEL, font)));
                                    row.spawn((
                                        HtmlText,
                                        label("", 14., VALUE, font),
                                        TextLayout::new_with_linebreak(LineBreak::AnyCharacter),
                                        Node {
                                            max_width: Val::Percent(100.),
                                            ..default()
                                        },
                                    ));
                                });
                            });
                    });
            });
        });
}

/// Caja de una sección del panel: fondo y borde propios, con aire adentro.
/// Una fila oculta de dos columnas, `etiqueta valor`, como `escucha:`.
fn listener_row(
    data: &mut ChildSpawnerCommands,
    row: impl Bundle,
    name: &str,
    value: impl Bundle,
    color: Color,
    font: &Handle<Font>,
) {
    data.spawn((
        row,
        Node {
            justify_content: JustifyContent::SpaceBetween,
            column_gap: Val::Px(12.),
            display: Display::None,
            ..default()
        },
    ))
    .with_children(|row| {
        row.spawn((RowLabel, label(name, 14., LABEL, font)));
        row.spawn((
            value,
            label("", 14., color, font),
            TextLayout::new_with_linebreak(LineBreak::AnyCharacter),
            Node {
                max_width: Val::Percent(70.),
                ..default()
            },
        ));
    });
}

fn section(bg: Color, border: Color) -> impl Bundle {
    (
        Node {
            flex_direction: FlexDirection::Column,
            padding: UiRect::axes(Val::Px(8.), Val::Px(5.)),
            row_gap: Val::Px(2.),
            border: UiRect::all(Val::Px(1.)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(border),
    )
}

/// Un objeto con `DiscoversOnInspect` enseña sus ids la primera vez que el panel lo muestra con el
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

/// La primera vez que el panel muestra la fila `html:` el jugador conoce los atributos, y la
/// primera vez que muestra `escucha:`, el `id`; la primera vez que muestra `evento:`, que hay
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

/// Muestra qué `id` espera el objeto marcado, o esconde la fila si no espera ninguno.
fn show_listens(
    selected: Query<&Listens, With<Inspected>>,
    mut row: Single<&mut Node, With<ListensRow>>,
    mut text: Single<&mut Text, With<ListensText>>,
) {
    let listens = selected.single().ok();
    let display = if listens.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if row.display != display {
        row.display = display;
    }
    let content = listens.map_or(String::new(), |listens| format!("id \"{}\"", listens.0));
    if text.0 != content {
        text.0 = content;
    }
}

/// Muestra qué evento dispara el listener del objeto marcado y qué hace, o esconde la fila.
fn show_event(
    selected: Query<&ListenEvent, With<Inspected>>,
    mut row: Single<&mut Node, With<EventRow>>,
    mut text: Single<&mut Text, With<EventText>>,
) {
    let event = selected.single().ok();
    let content = event.map_or(String::new(), |e| format!("{} → {}", e.event, e.action));
    show_row(&mut row, &mut text, event.is_some(), content);
}

/// Si el objeto marcado tiene script, muestra `???`: en la slice el código no se muestra (D-171).
fn show_script(
    selected: Query<(), (With<Inspected>, With<ListenerScript>)>,
    mut row: Single<&mut Node, With<ScriptRow>>,
    mut text: Single<&mut Text, With<ScriptText>>,
) {
    let has = !selected.is_empty();
    let content = if has { UNREADABLE_SCRIPT } else { "" };
    show_row(&mut row, &mut text, has, content.to_string());
}

/// Muestra u oculta una fila y pone su valor, sin marcar cambios si ya estaba así.
fn show_row(row: &mut Node, text: &mut Text, visible: bool, content: String) {
    let display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if row.display != display {
        row.display = display;
    }
    if text.0 != content {
        text.0 = content;
    }
}

/// Muestra el elemento HTML del objeto marcado, o esconde la fila si no tiene.
fn show_html(
    selected: Query<&HtmlSource, With<Inspected>>,
    mut row: Single<&mut Node, With<HtmlRow>>,
    mut text: Single<&mut Text, With<HtmlText>>,
) {
    let html = selected.single().ok();
    let display = if html.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if row.display != display {
        row.display = display;
    }
    let content = html.map_or("", |html| &html.0);
    if text.0 != content {
        text.0 = content.to_string();
    }
}

fn show_for_mode(
    mode: Res<HackMode>,
    mut panel: Single<&mut Node, (With<Panel>, Without<Hint>)>,
    mut hint: Single<&mut Node, (With<Hint>, Without<Panel>)>,
) {
    let open = *mode == HackMode::Open;
    panel.display = if open { Display::Flex } else { Display::None };
    hint.display = if open { Display::None } else { Display::Flex };
}

/// Escribe los textos con los datos del objeto. Solo cuando el objeto, el modo o el aviso
/// cambian. Mientras haya un aviso activo, la pista muestra el aviso.
fn fill_ui(
    mode: Res<HackMode>,
    notice: Res<Notice>,
    object: Query<(Entity, Ref<Inspectable>), With<Inspected>>,
    mut shown: Local<Option<Entity>>,
    mut hint: Single<&mut Text, (With<Hint>, Without<Field>)>,
    mut fields: Query<(&Field, &mut Text), Without<Hint>>,
) {
    let Ok((entity, object)) = object.single() else {
        let lost = shown.take().is_some();
        if lost || notice.is_changed() || mode.is_changed() {
            hint.0 = match &notice.0 {
                Some((text, _)) => text.clone(),
                None => "nada que inspeccionar aquí    [TAB] Escribir".to_string(),
            };
            // Sin objeto el panel igual se abre para escribir: los campos quedan en blanco.
            for (_, mut text) in &mut fields {
                text.0 = "-".to_string();
            }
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
    for (field, mut text) in &mut fields {
        text.0 = match field {
            Field::Id => shown_id(&object.id).to_string(),
            Field::Material => object.material.to_string(),
            Field::Hardness => object.hardness.to_string(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use codex_core::Inspectable;

    #[test]
    fn starts_with_panel_hidden_and_hint_visible() {
        let mut app = app();
        assert_eq!(display::<Panel>(&mut app), Display::None);
        assert_eq!(display::<Hint>(&mut app), Display::Flex);
    }

    #[test]
    fn tab_shows_the_panel_and_hides_the_hint() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        assert_eq!(display::<Panel>(&mut app), Display::Flex);
        assert_eq!(display::<Hint>(&mut app), Display::None);
    }

    #[test]
    fn esc_hides_the_panel_again() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(display::<Panel>(&mut app), Display::None);
        assert_eq!(display::<Hint>(&mut app), Display::Flex);
    }

    #[test]
    fn esc_when_closed_does_not_show_the_panel() {
        let mut app = app();
        tap(&mut app, KeyCode::Escape);
        assert_eq!(display::<Panel>(&mut app), Display::None);
    }

    fn field(app: &mut App, wanted: Field) -> String {
        let world = app.world_mut();
        world
            .query::<(&Field, &Text)>()
            .iter(world)
            .find(|(f, _)| **f == wanted)
            .map(|(_, t)| t.0.clone())
            .unwrap()
    }

    fn set_hardness(app: &mut App, hardness: u8) {
        let world = app.world_mut();
        world
            .query_filtered::<&mut Inspectable, With<Inspected>>()
            .single_mut(world)
            .unwrap()
            .hardness = hardness;
    }

    #[test]
    fn fields_show_the_shared_object() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        assert_eq!(field(&mut app, Field::Id), "TEST_001");
        assert_eq!(field(&mut app, Field::Material), "Madera");
        assert_eq!(field(&mut app, Field::Hardness), "25");
    }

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
    fn open_panel_follows_live_changes() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        set_hardness(&mut app, 40);
        app.update();
        assert_eq!(field(&mut app, Field::Hardness), "40");
    }

    #[test]
    fn reopening_shows_changes_made_while_closed() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::Escape);
        set_hardness(&mut app, 60);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(field(&mut app, Field::Hardness), "60");
    }

    #[test]
    fn without_any_object_the_panel_still_opens_to_write() {
        let mut app = app();
        let world = app.world_mut();
        let object = world.query::<Entity>().iter(world).collect::<Vec<_>>();
        for entity in object {
            if world.get::<Inspectable>(entity).is_some() {
                world.despawn(entity);
            }
        }
        tap(&mut app, KeyCode::Tab);
        app.update();
        assert_eq!(display::<Panel>(&mut app), Display::Flex);
        // Los campos del objeto quedan vacíos y sin HTML ni `escucha:`.
        for wanted in [Field::Id, Field::Material, Field::Hardness] {
            assert_eq!(field(&mut app, wanted), "-");
        }
        assert_eq!(display_of::<HtmlRow>(&mut app), Display::None);
        assert_eq!(display_of::<ListensRow>(&mut app), Display::None);
        // Se puede escribir y cerrar sin pánico.
        type_text(&mut app, "ls");
        assert_eq!(line(&app), "ls");
        tap(&mut app, KeyCode::Escape);
        assert_eq!(display::<Panel>(&mut app), Display::None);
    }

    #[test]
    fn fields_go_back_to_dashes_when_the_object_is_lost() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        assert_eq!(field(&mut app, Field::Id), "TEST_001");
        let world = app.world_mut();
        let object = world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap();
        world.entity_mut(object).remove::<Inspected>();
        app.update();
        assert_eq!(field(&mut app, Field::Id), "-");
        assert_eq!(field(&mut app, Field::Material), "-");
    }

    #[test]
    fn panel_is_anchored_to_the_right_with_fixed_width() {
        let mut app = app();
        let world = app.world_mut();
        let (node, parent) = world
            .query_filtered::<(&Node, &ChildOf), With<Panel>>()
            .single(world)
            .unwrap();
        assert_eq!(node.width, Val::Px(420.));
        let container = world.get::<Node>(parent.parent()).unwrap();
        assert_eq!(container.position_type, PositionType::Absolute);
        assert_eq!(container.right, Val::Px(16.));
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

    #[test]
    fn labels_name_each_row() {
        let mut app = app();
        let world = app.world_mut();
        let mut labels: Vec<String> = world
            .query_filtered::<&Text, With<RowLabel>>()
            .iter(world)
            .map(|t| t.0.clone())
            .collect();
        labels.sort();
        assert_eq!(
            labels,
            [
                "dureza:",
                "escucha:",
                "evento:",
                "html:",
                "id:",
                "material:",
                "script:"
            ]
        );
    }

    #[test]
    fn long_ids_wrap_instead_of_overflowing() {
        let mut app = app();
        let world = app.world_mut();
        let layouts: Vec<LineBreak> = world
            .query_filtered::<&TextLayout, Or<(With<Field>, With<ListensText>)>>()
            .iter(world)
            .map(|l| l.linebreak)
            .collect();
        assert_eq!(layouts.len(), 4);
        assert!(
            layouts.iter().all(|b| *b == LineBreak::AnyCharacter),
            "{layouts:?}"
        );
    }

    #[test]
    fn long_values_stay_inside_the_panel() {
        let mut app = app();
        let world = app.world_mut();
        let node = world
            .query_filtered::<&Node, With<Field>>()
            .iter(world)
            .next()
            .unwrap();
        assert_eq!(node.max_width, Val::Percent(70.));
    }

    /// El ancestro, `levels` niveles arriba, de la primera entidad con el componente `C`.
    fn up<C: Component>(app: &mut App, levels: usize) -> Entity {
        let world = app.world_mut();
        let mut e = world
            .query_filtered::<Entity, With<C>>()
            .iter(world)
            .next()
            .unwrap();
        for _ in 0..levels {
            e = world.get::<ChildOf>(e).unwrap().parent();
        }
        e
    }

    #[test]
    fn all_text_uses_the_hack_font() {
        let mut app = app();
        let font = app.world().resource::<HackFont>().0.clone();
        assert_ne!(font, Handle::<Font>::default());
        let world = app.world_mut();
        let fonts: Vec<_> = world
            .query::<&TextFont>()
            .iter(world)
            .map(|f| f.font.clone())
            .collect();
        assert!(!fonts.is_empty());
        assert!(fonts.iter().all(|f| *f == font));
    }

    fn display_of<M: Component>(app: &mut App) -> Display {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<M>>()
            .single(world)
            .unwrap()
            .display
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
    fn html_row_shows_the_html_of_the_marked_object_and_hides_without_it() {
        let mut app = app();
        app.update();
        // El objeto de prueba no trae `HtmlSource`: la fila está oculta.
        assert_eq!(display_of::<HtmlRow>(&mut app), Display::None);
        let world = app.world_mut();
        let marked = world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap();
        app.world_mut()
            .entity_mut(marked)
            .insert(HtmlSource("<div id=\"x\"></div>".into()));
        app.update();
        assert_eq!(display_of::<HtmlRow>(&mut app), Display::Flex);
        assert_eq!(text::<HtmlText>(&mut app), "<div id=\"x\"></div>");
        app.world_mut().entity_mut(marked).remove::<HtmlSource>();
        app.update();
        assert_eq!(display_of::<HtmlRow>(&mut app), Display::None);
        assert_eq!(text::<HtmlText>(&mut app), "");
    }

    #[test]
    fn listens_row_shows_the_expected_id_and_hides_without_it() {
        let mut app = app();
        app.update();
        assert_eq!(display_of::<ListensRow>(&mut app), Display::None);
        let world = app.world_mut();
        let marked = world
            .query_filtered::<Entity, With<Inspected>>()
            .single(world)
            .unwrap();
        app.world_mut()
            .entity_mut(marked)
            .insert(Listens("light-btn".into()));
        app.update();
        assert_eq!(display_of::<ListensRow>(&mut app), Display::Flex);
        assert_eq!(text::<ListensText>(&mut app), "id \"light-btn\"");
        app.world_mut().entity_mut(marked).remove::<Listens>();
        app.update();
        assert_eq!(display_of::<ListensRow>(&mut app), Display::None);
        assert_eq!(text::<ListensText>(&mut app), "");
    }

    #[test]
    fn event_row_shows_event_and_action_and_hides_without_it() {
        let mut app = app();
        app.update();
        assert_eq!(display_of::<EventRow>(&mut app), Display::None);
        let e = marked(&mut app);
        app.world_mut().entity_mut(e).insert(ListenEvent {
            event: "click",
            action: "abrir".into(),
        });
        app.update();
        assert_eq!(display_of::<EventRow>(&mut app), Display::Flex);
        assert_eq!(text::<EventText>(&mut app), "click → abrir");
        app.world_mut().entity_mut(e).remove::<ListenEvent>();
        app.update();
        assert_eq!(display_of::<EventRow>(&mut app), Display::None);
        assert_eq!(text::<EventText>(&mut app), "");
    }

    #[test]
    fn script_row_shows_question_marks_never_the_code() {
        let mut app = app();
        app.update();
        assert_eq!(display_of::<ScriptRow>(&mut app), Display::None);
        let e = marked(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(ListenerScript(r#"document.getElementById("x")"#.into()));
        tap(&mut app, KeyCode::Tab);
        assert_eq!(display_of::<ScriptRow>(&mut app), Display::Flex);
        assert_eq!(text::<ScriptText>(&mut app), "???");
        let world = app.world_mut();
        let leaked = world
            .query::<&Text>()
            .iter(world)
            .any(|t| t.0.contains("getElementById"));
        assert!(!leaked, "el script no se muestra en la slice (D-171)");
        app.world_mut().entity_mut(e).remove::<ListenerScript>();
        app.update();
        assert_eq!(display_of::<ScriptRow>(&mut app), Display::None);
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
    fn html_row_wraps_inside_the_panel() {
        let mut app = app();
        let world = app.world_mut();
        let layout = world
            .query_filtered::<&TextLayout, With<HtmlText>>()
            .single(world)
            .unwrap();
        assert_eq!(layout.linebreak, LineBreak::AnyCharacter);
    }

    #[test]
    fn an_empty_id_shows_as_sin_id_in_the_field_and_hint() {
        let mut app = app();
        let world = app.world_mut();
        world
            .query_filtered::<&mut Inspectable, With<Inspected>>()
            .single_mut(world)
            .unwrap()
            .id = "".into();
        app.update();
        assert_eq!(field(&mut app, Field::Id), "(sin id)");
        assert!(text::<Hint>(&mut app).starts_with("(sin id)"));
    }

    /// Arriba a la derecha, con el mismo aire arriba que al costado, y por encima del globo de
    /// NAVI (que está en 7).
    #[test]
    fn panel_sits_at_the_top_right_above_navi() {
        let mut app = app();
        let world = app.world_mut();
        let panel = world
            .query_filtered::<&ChildOf, With<Panel>>()
            .single(world)
            .unwrap()
            .parent();
        let node = world.get::<Node>(panel).unwrap();
        assert_eq!(node.top, Val::Px(16.));
        assert_eq!(node.right, Val::Px(16.));
        assert_eq!(node.justify_content, JustifyContent::FlexStart);
        assert_eq!(world.get::<GlobalZIndex>(panel), Some(&GlobalZIndex(8)));
    }

    /// Achicado porque tapaba demasiada sala: ninguna letra del panel pasa de 16 px.
    #[test]
    fn panel_text_is_compact() {
        let mut app = app();
        let world = app.world_mut();
        let panel = world
            .query_filtered::<Entity, With<Panel>>()
            .single(world)
            .unwrap();
        let mut pending = vec![panel];
        let mut sizes = Vec::new();
        while let Some(entity) = pending.pop() {
            if let Some(font) = world.get::<TextFont>(entity) {
                sizes.push(font.font_size);
            }
            if let Some(children) = world.get::<Children>(entity) {
                pending.extend(children.iter());
            }
        }
        assert!(sizes.len() > 10, "{sizes:?}");
        assert!(sizes.iter().all(|s| (12. ..=16.).contains(s)), "{sizes:?}");
    }

    #[test]
    fn panel_has_a_title_bar() {
        let mut app = app();
        let world = app.world_mut();
        let (bar, parent) = world
            .query_filtered::<(Entity, &ChildOf), With<TitleBar>>()
            .single(world)
            .map(|(bar, parent)| (bar, parent.parent()))
            .unwrap();
        let panel = world
            .query_filtered::<Entity, With<Panel>>()
            .single(world)
            .unwrap();
        assert_eq!(parent, panel);
        let children = world.get::<Children>(bar).unwrap();
        let text = world.get::<Text>(children[0]).unwrap();
        assert_eq!(text.0, "HACKER_MODE");
    }

    #[test]
    fn panel_border_is_one_pixel() {
        let mut app = app();
        let world = app.world_mut();
        for node in world
            .query_filtered::<&Node, Or<(With<Panel>, With<Hint>)>>()
            .iter(world)
        {
            assert_eq!(node.border, UiRect::all(Val::Px(1.)));
        }
    }

    #[test]
    fn the_object_data_has_its_own_section() {
        let mut app = app();
        let data = up::<Field>(&mut app, 2);
        assert!(app.world().get::<DataSection>(data).is_some());
        // Las filas opcionales van con los datos.
        assert_eq!(up::<HtmlRow>(&mut app, 1), data);
        assert_eq!(up::<ListensRow>(&mut app, 1), data);
    }
}
