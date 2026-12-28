//! Interfaz del Hacker Mode: una pista con el modo cerrado y un panel con el modo abierto.

use crate::HackMode;
use crate::button::Notice;
use crate::editor::{Energy, LastCost, LastMessage, LastResult, shown_id};
use crate::feedback::ICON_SIZE;
use bevy::{
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
};
use codex_core::{
    CodeResult, Discovered, DiscoversOnInspect, HtmlSource, Inspectable, Inspected, ListenEvent,
    ListenerScript, Listens,
};

/// Máximo de caracteres de la línea de entrada.
const MAX_LINE: usize = 80;

/// JetBrains Mono Regular (SIL OFL 1.1, licencia en `assets/fonts/OFL.txt`).
const FONT_BYTES: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");

/// Valores y texto principal: verde fósforo.
const VALUE: Color = Color::srgb_u8(150, 255, 210);
/// Etiquetas y ayudas, más apagadas que los valores.
const LABEL: Color = Color::srgb_u8(70, 140, 110);
pub(crate) const BORDER: Color = Color::srgb_u8(60, 200, 140);
/// Texto oscuro sobre la barra de título.
const ON_BAR: Color = Color::srgb_u8(3, 10, 8);
const BACKDROP: Color = Color::srgba_u8(3, 10, 8, 248);
/// Sección de datos del elemento: fondo verde apagado y borde del mismo verde.
const DATA_BG: Color = Color::srgb_u8(8, 26, 20);
const DATA_BORDER: Color = Color::srgb_u8(40, 110, 80);
/// Sección de código: azul, para distinguir lo que se escribe de lo que se lee.
const CODE_BG: Color = Color::srgb_u8(6, 14, 26);
const CODE_BORDER: Color = Color::srgb_u8(70, 140, 230);
const CODE_TAG: Color = Color::srgb_u8(120, 175, 255);
/// Texto que escribe el jugador: el más claro de todo el panel.
const INPUT: Color = Color::srgb_u8(235, 255, 245);
/// Mensaje de error del parser.
const ERROR: Color = Color::srgb_u8(255, 130, 120);
/// Energy: ámbar, el único color cálido del panel.
const ENERGY_BG: Color = Color::srgb_u8(26, 18, 6);
const ENERGY_BORDER: Color = Color::srgb_u8(200, 140, 40);
const ENERGY: Color = Color::srgb_u8(255, 200, 90);
/// Espacio entre secciones del panel.
const SECTION_GAP: f32 = 8.;

/// Fuente de toda la interfaz del Hacker Mode.
#[derive(Resource)]
pub struct HackFont(pub Handle<Font>);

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

/// Sección con la línea de código, el resultado y el error.
#[derive(Component)]
pub(crate) struct CodeSection;

/// Sección con la Energy.
#[derive(Component)]
pub(crate) struct EnergySection;

/// Fila de ayudas de teclas, al pie del panel.
#[derive(Component)]
pub(crate) struct HelpRow;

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

/// Línea de entrada del panel: el texto que se tipeó con el modo abierto.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct InputLine(pub String);

/// Posición del cursor en la línea, en caracteres **contados desde el final**: 0 es al final.
/// Así una línea que se reemplaza desde afuera (se libera al crear) deja el cursor al final.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct Caret(pub usize);

/// Texto de la fila `> línea_` del panel.
#[derive(Component)]
pub(crate) struct InputText;

/// Texto de la fila `resultado: ...` (último resultado de aplicar o pulsar).
#[derive(Component)]
pub(crate) struct ResultText;

/// Ícono del último resultado, delante de `resultado:`; oculto si no hay ninguno.
#[derive(Component)]
pub(crate) struct ResultIcon;

/// Texto con el motivo del último error, en español, debajo de `resultado:`.
#[derive(Component)]
pub(crate) struct ErrorText;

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

/// Texto de la fila `energy: n`.
#[derive(Component)]
pub(crate) struct EnergyText;

pub(crate) struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<KeyboardInput>()
            .add_message::<Discovered>()
            .init_resource::<InputLine>()
            .init_resource::<Caret>()
            .init_resource::<Assets<Font>>()
            .add_systems(Startup, (load_font, spawn_ui).chain())
            .add_systems(PreUpdate, capture_input.after(crate::update_mode))
            .add_systems(
                Update,
                (
                    show_for_mode.run_if(resource_changed::<HackMode>),
                    fill_ui,
                    show_line.run_if(resource_changed::<InputLine>.or(resource_changed::<Caret>)),
                    show_result
                        .run_if(resource_changed::<LastResult>.or(resource_changed::<LastCost>)),
                    show_listens,
                    show_event,
                    show_script,
                    show_html,
                    (discover_rows, discover_on_inspect).run_if(resource_equals(HackMode::Open)),
                    show_error.run_if(resource_changed::<LastMessage>),
                    show_energy.run_if(resource_changed::<Energy>),
                ),
            );
    }
}

fn load_font(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = Font::try_from_bytes(FONT_BYTES.to_vec()).expect("fuente embebida inválida");
    commands.insert_resource(HackFont(fonts.add(font)));
}

fn label(text: &str, size: f32, color: Color, font: &Handle<Font>) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from(font.clone()).with_font_size(size),
        TextColor(color),
    )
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
                        body.spawn((CodeSection, section(CODE_BG, CODE_BORDER)))
                            .with_children(|code| {
                                code.spawn(label("CÓDIGO", 12., CODE_TAG, font));
                                code.spawn((
                                    InputText,
                                    label("> _", 16., INPUT, font),
                                    TextLayout::new_with_linebreak(LineBreak::AnyCharacter),
                                    Node {
                                        max_width: Val::Percent(100.),
                                        ..default()
                                    },
                                ));
                                code.spawn(Node {
                                    column_gap: Val::Px(6.),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|row| {
                                    row.spawn((
                                        ResultIcon,
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(ICON_SIZE),
                                            height: Val::Px(ICON_SIZE),
                                            flex_shrink: 0.,
                                            display: Display::None,
                                            ..default()
                                        },
                                    ));
                                    row.spawn((
                                        ResultText,
                                        label("resultado: -", 14., VALUE, font),
                                    ));
                                });
                                code.spawn((
                                    ErrorText,
                                    label("", 13., ERROR, font),
                                    TextLayout::new_with_linebreak(LineBreak::AnyCharacter),
                                    Node {
                                        max_width: Val::Percent(100.),
                                        display: Display::None,
                                        ..default()
                                    },
                                ));
                            });
                        body.spawn((EnergySection, section(ENERGY_BG, ENERGY_BORDER)))
                            .with_children(|energy| {
                                energy.spawn((EnergyText, label("energy: 10", 14., ENERGY, font)));
                            });
                        body.spawn((
                            HelpRow,
                            Node {
                                column_gap: Val::Px(10.),
                                flex_wrap: FlexWrap::Wrap,
                                ..default()
                            },
                        ))
                        .with_children(|help| {
                            help.spawn(label("[CTRL+ENTER] Aplicar", 12., LABEL, font));
                            help.spawn(label("[/scan] Escanear", 12., LABEL, font));
                            help.spawn(label("[ESC] Reanudar", 12., LABEL, font));
                            help.spawn(label("[↑/↓] Objeto", 12., LABEL, font));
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

/// Con el modo abierto, las teclas escriben en la línea; con el cerrado se descartan y la
/// línea se conserva, así al reabrir se sigue donde se dejó. Corre después de `update_mode`,
/// así el `Tab` que abre no escribe.
fn capture_input(
    mode: Res<HackMode>,
    keys: Res<ButtonInput<KeyCode>>,
    mut events: MessageReader<KeyboardInput>,
    mut line: ResMut<InputLine>,
    mut caret: ResMut<Caret>,
) {
    if *mode != HackMode::Open {
        events.clear();
        return;
    }
    // Al abrir, el cursor va al final.
    if mode.is_changed() && caret.0 != 0 {
        caret.0 = 0;
    }
    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        let len = line.0.chars().count();
        let from_end = caret.0.min(len);
        let at = len - from_end;
        match event.key_code {
            KeyCode::Backspace => {
                if at > 0 {
                    let byte = byte_of(&line.0, at - 1);
                    line.0.remove(byte);
                }
            }
            KeyCode::Delete => {
                if from_end > 0 {
                    let byte = byte_of(&line.0, at);
                    line.0.remove(byte);
                    caret.0 = from_end - 1;
                }
            }
            KeyCode::ArrowLeft => caret.0 = (from_end + 1).min(len),
            KeyCode::ArrowRight => caret.0 = from_end.saturating_sub(1),
            KeyCode::Home => caret.0 = len,
            KeyCode::End => caret.0 = 0,
            // `Ctrl+Q` pasa el globo de NAVI: no se escribe. Con `AltRight` es `AltGr+Q`, que
            // en teclado latinoamericano es `@`.
            KeyCode::KeyQ
                if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])
                    && !keys.pressed(KeyCode::AltRight) => {}
            _ => {
                let Some(text) = &event.text else { continue };
                let mut inserted = 0;
                for ch in text.chars().filter(|c| !c.is_control()) {
                    if len + inserted < MAX_LINE {
                        let byte = byte_of(&line.0, at + inserted);
                        line.0.insert(byte, ch);
                        inserted += 1;
                    }
                }
            }
        }
    }
}

/// Posición en bytes del carácter número `index` de `text` (o el final).
fn byte_of(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(byte, _)| byte)
}

/// La línea con el cursor: `_` al final, `|` en el medio, para no confundirlo con un `_` escrito.
fn show_line(
    line: Res<InputLine>,
    caret: Res<Caret>,
    mut text: Single<&mut Text, With<InputText>>,
) {
    let len = line.0.chars().count();
    let from_end = caret.0.min(len);
    text.0 = if from_end == 0 {
        format!("> {}_", line.0)
    } else {
        let byte = byte_of(&line.0, len - from_end);
        format!("> {}|{}", &line.0[..byte], &line.0[byte..])
    };
}

fn show_result(
    last: Res<LastResult>,
    cost: Res<LastCost>,
    mut text: Single<&mut Text, With<ResultText>>,
) {
    let label = last.0.map_or("-", |result| result.label());
    // Solo lo aplicado cobra o no cobra: un error, `Denied` o `NoEffect` no tienen costo.
    text.0 = match last.0 {
        Some(CodeResult::Applied) if cost.0 > 0 => {
            format!("resultado: {label} (-{} energy)", cost.0)
        }
        Some(CodeResult::Applied) => format!("resultado: {label} (sin costo)"),
        _ => format!("resultado: {label}"),
    };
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

fn show_error(message: Res<LastMessage>, mut row: Single<(&mut Text, &mut Node), With<ErrorText>>) {
    let (text, node) = &mut *row;
    text.0 = message.0.clone().unwrap_or_default();
    node.display = if message.0.is_some() {
        Display::Flex
    } else {
        Display::None
    };
}

fn show_energy(energy: Res<Energy>, mut text: Single<&mut Text, With<EnergyText>>) {
    text.0 = format!("energy: {}", energy.0);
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
    use crate::HackPlugin;
    use codex_core::{Inspectable, Simulation};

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

    fn display<M: Component>(app: &mut App) -> Display {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<M>>()
            .single(world)
            .unwrap()
            .display
    }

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

    fn text<M: Component>(app: &mut App) -> String {
        let world = app.world_mut();
        world
            .query_filtered::<&Text, With<M>>()
            .single(world)
            .unwrap()
            .0
            .clone()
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

    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };

    fn key_event(
        key_code: KeyCode,
        logical_key: Key,
        text: Option<&str>,
        state: ButtonState,
    ) -> KeyboardInput {
        KeyboardInput {
            key_code,
            logical_key,
            state,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        }
    }

    fn type_text(app: &mut App, text: &str) {
        for ch in text.chars() {
            let s = ch.to_string();
            app.world_mut().write_message(key_event(
                KeyCode::KeyA,
                Key::Character(s.as_str().into()),
                Some(&s),
                ButtonState::Pressed,
            ));
        }
        app.update();
    }

    fn press_backspace(app: &mut App) {
        app.world_mut().write_message(key_event(
            KeyCode::Backspace,
            Key::Backspace,
            None,
            ButtonState::Pressed,
        ));
        app.update();
    }

    fn line(app: &App) -> String {
        app.world().resource::<InputLine>().0.clone()
    }

    fn press(app: &mut App, code: KeyCode, logical: Key) {
        app.world_mut()
            .write_message(key_event(code, logical, None, ButtonState::Pressed));
        app.update();
    }

    fn caret(app: &App) -> usize {
        app.world().resource::<Caret>().0
    }

    /// Una línea `abcd` escrita con el panel abierto.
    fn open_with(text: &str) -> App {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, text);
        app
    }

    /// Pulsa la `Q` con `held` apretadas, como llega del teclado: con `text`.
    fn q_with(app: &mut App, held: &[KeyCode], text: &str) {
        for key in held {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(*key);
        }
        app.world_mut().write_message(key_event(
            KeyCode::KeyQ,
            Key::Character(text.into()),
            Some(text),
            ButtonState::Pressed,
        ));
        app.update();
    }

    #[test]
    fn ctrl_q_types_nothing() {
        let mut app = open_with("");
        q_with(&mut app, &[KeyCode::ControlLeft], "q");
        assert_eq!(line(&app), "");
    }

    /// En teclado latinoamericano `AltGr+Q` es `@`, y Windows lo manda como `Ctrl` + `AltRight`.
    #[test]
    fn altgr_q_still_types() {
        let mut app = open_with("");
        q_with(&mut app, &[KeyCode::ControlLeft, KeyCode::AltRight], "@");
        assert_eq!(line(&app), "@");
    }

    #[test]
    fn left_arrow_moves_the_cursor_and_typing_inserts_there() {
        let mut app = open_with("abd");
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        assert_eq!(text::<InputText>(&mut app), "> ab|d");
        type_text(&mut app, "c");
        assert_eq!(line(&app), "abcd");
        assert_eq!(text::<InputText>(&mut app), "> abc|d");
    }

    #[test]
    fn backspace_deletes_before_the_cursor() {
        let mut app = open_with("abcd");
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        press_backspace(&mut app);
        assert_eq!(line(&app), "acd");
        assert_eq!(text::<InputText>(&mut app), "> a|cd");
    }

    #[test]
    fn delete_removes_the_char_under_the_cursor() {
        let mut app = open_with("abcd");
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        press(&mut app, KeyCode::Delete, Key::Delete);
        assert_eq!(line(&app), "abd");
        assert_eq!(text::<InputText>(&mut app), "> ab|d");
        // Al final no hay nada que borrar.
        press(&mut app, KeyCode::End, Key::End);
        press(&mut app, KeyCode::Delete, Key::Delete);
        assert_eq!(line(&app), "abd");
    }

    #[test]
    fn right_arrow_goes_back_and_stops_at_the_end() {
        let mut app = open_with("ab");
        press(&mut app, KeyCode::ArrowRight, Key::ArrowRight);
        assert_eq!(caret(&app), 0);
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        press(&mut app, KeyCode::ArrowRight, Key::ArrowRight);
        assert_eq!(text::<InputText>(&mut app), "> ab_");
        type_text(&mut app, "c");
        assert_eq!(line(&app), "abc");
    }

    #[test]
    fn left_stops_at_the_start_and_home_and_end_jump() {
        let mut app = open_with("ab");
        for _ in 0..5 {
            press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        }
        type_text(&mut app, "X");
        assert_eq!(line(&app), "Xab");
        press(&mut app, KeyCode::End, Key::End);
        type_text(&mut app, "Y");
        assert_eq!(line(&app), "XabY");
        press(&mut app, KeyCode::Home, Key::Home);
        type_text(&mut app, "Z");
        assert_eq!(line(&app), "ZXabY");
    }

    #[test]
    fn the_cursor_works_with_accents() {
        let mut app = open_with("añb");
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        press_backspace(&mut app);
        assert_eq!(line(&app), "ab");
        type_text(&mut app, "ñ");
        assert_eq!(line(&app), "añb");
    }

    #[test]
    fn inserting_in_the_middle_respects_the_line_cap() {
        let mut app = open_with(&"a".repeat(80));
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        type_text(&mut app, "b");
        assert_eq!(line(&app).chars().count(), 80);
        assert!(!line(&app).contains('b'));
    }

    #[test]
    fn the_cursor_goes_to_the_end_when_the_panel_opens() {
        let mut app = open_with("abc");
        press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        tap(&mut app, KeyCode::Escape);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(caret(&app), 0);
        assert_eq!(text::<InputText>(&mut app), "> abc_");
    }

    #[test]
    fn a_creation_frees_the_line_and_resets_the_cursor() {
        let mut app = app();
        spawn_player(&mut app);
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, "<div></div>");
        for _ in 0..3 {
            press(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
        }
        ctrl_enter(&mut app);
        app.update();
        assert_eq!(line(&app), "");
        assert_eq!(caret(&app), 0);
        type_text(&mut app, "x");
        assert_eq!(line(&app), "x");
        assert_eq!(text::<InputText>(&mut app), "> x_");
    }

    #[test]
    fn typing_while_open_fills_the_line() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, "ls");
        assert_eq!(line(&app), "ls");
        assert_eq!(text::<InputText>(&mut app), "> ls_");
    }

    #[test]
    fn typing_while_closed_is_ignored() {
        let mut app = app();
        type_text(&mut app, "ls");
        tap(&mut app, KeyCode::Tab);
        assert_eq!(line(&app), "");
        assert_eq!(text::<InputText>(&mut app), "> _");
    }

    #[test]
    fn opening_tab_does_not_type() {
        let mut app = app();
        app.world_mut().write_message(key_event(
            KeyCode::Tab,
            Key::Tab,
            Some("\t"),
            ButtonState::Pressed,
        ));
        tap(&mut app, KeyCode::Tab);
        assert_eq!(line(&app), "");
    }

    #[test]
    fn tab_while_open_does_not_type() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        app.world_mut().write_message(key_event(
            KeyCode::Tab,
            Key::Tab,
            Some("\t"),
            ButtonState::Pressed,
        ));
        app.update();
        assert_eq!(line(&app), "");
    }

    #[test]
    fn backspace_removes_last_char() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, "ab");
        press_backspace(&mut app);
        assert_eq!(line(&app), "a");
        press_backspace(&mut app);
        press_backspace(&mut app);
        assert_eq!(line(&app), "");
    }

    #[test]
    fn line_survives_closing_and_reopening() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, "ls");
        tap(&mut app, KeyCode::Escape);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(line(&app), "ls");
        assert_eq!(text::<InputText>(&mut app), "> ls_");
        // Con el modo cerrado las teclas siguen sin escribir.
        tap(&mut app, KeyCode::Escape);
        type_text(&mut app, "zz");
        tap(&mut app, KeyCode::Tab);
        assert_eq!(line(&app), "ls");
    }

    #[test]
    fn help_row_names_the_scan_command() {
        let mut app = app();
        let world = app.world_mut();
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .any(|t| t.0 == "[/scan] Escanear")
        );
    }

    #[test]
    fn help_row_names_apply_and_resume() {
        let mut app = app();
        let world = app.world_mut();
        let texts: Vec<(String, Entity)> = world
            .query::<(&Text, &ChildOf)>()
            .iter(world)
            .filter(|(t, _)| t.0.starts_with("[CTRL+ENTER]") || t.0.starts_with("[ESC]"))
            .map(|(t, c)| (t.0.clone(), c.parent()))
            .collect();
        assert_eq!(texts.len(), 2, "{texts:?}");
        assert!(texts.iter().any(|(t, _)| t == "[CTRL+ENTER] Aplicar"));
        assert!(texts.iter().any(|(t, _)| t == "[ESC] Reanudar"));
        assert_eq!(texts[0].1, texts[1].1);
    }

    #[test]
    fn help_row_names_how_to_change_object() {
        let mut app = app();
        let world = app.world_mut();
        let help = world
            .query_filtered::<Entity, With<HelpRow>>()
            .single(world)
            .unwrap();
        let texts: Vec<String> = world
            .query::<(&Text, &ChildOf)>()
            .iter(world)
            .filter(|(_, c)| c.parent() == help)
            .map(|(t, _)| t.0.clone())
            .collect();
        assert!(texts.iter().any(|t| t == "[↑/↓] Objeto"), "{texts:?}");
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
    fn each_part_of_the_panel_has_its_own_section() {
        let mut app = app();
        let data = up::<Field>(&mut app, 2);
        let code = up::<InputText>(&mut app, 1);
        let energy = up::<EnergyText>(&mut app, 1);
        let world = app.world_mut();
        assert!(world.get::<DataSection>(data).is_some());
        assert!(world.get::<CodeSection>(code).is_some());
        assert!(world.get::<EnergySection>(energy).is_some());
        // El resultado y el error van con el código, no con los datos.
        assert_eq!(up::<ResultText>(&mut app, 2), code);
        assert_eq!(up::<ErrorText>(&mut app, 1), code);
        // Las filas opcionales van con los datos.
        assert_eq!(up::<HtmlRow>(&mut app, 1), data);
        assert_eq!(up::<ListensRow>(&mut app, 1), data);
    }

    #[test]
    fn sections_are_separated_by_a_gap_and_differ_in_color() {
        let mut app = app();
        let data = up::<Field>(&mut app, 2);
        let code = up::<InputText>(&mut app, 1);
        let energy = up::<EnergyText>(&mut app, 1);
        let world = app.world_mut();
        let body = world.get::<ChildOf>(data).unwrap().parent();
        assert_eq!(world.get::<ChildOf>(code).unwrap().parent(), body);
        assert_eq!(world.get::<ChildOf>(energy).unwrap().parent(), body);
        let gap = world.get::<Node>(body).unwrap().row_gap;
        assert!(matches!(gap, Val::Px(g) if g >= 8.), "{gap:?}");
        let border = |e| world.get::<BorderColor>(e).unwrap().top;
        assert_ne!(border(data), border(code));
        assert_ne!(border(code), border(energy));
        assert_ne!(border(data), border(energy));
    }

    #[test]
    fn line_is_capped_at_80_chars() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, &"x".repeat(100));
        assert_eq!(line(&app).chars().count(), 80);
    }

    #[test]
    fn released_keys_do_not_type() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        app.world_mut().write_message(key_event(
            KeyCode::KeyA,
            Key::Character("a".into()),
            Some("a"),
            ButtonState::Released,
        ));
        app.update();
        assert_eq!(line(&app), "");
    }

    #[test]
    fn long_line_wraps_inside_the_panel() {
        let mut app = app();
        let world = app.world_mut();
        let (node, layout) = world
            .query_filtered::<(&Node, &TextLayout), With<InputText>>()
            .single(world)
            .unwrap();
        assert_eq!(node.max_width, Val::Percent(100.));
        assert_eq!(layout.linebreak, LineBreak::AnyCharacter);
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

    #[test]
    fn font_file_is_a_valid_font() {
        assert!(Font::try_from_bytes(FONT_BYTES.to_vec()).is_ok());
    }

    use crate::editor::{Energy, LastResult};
    use crate::feedback::{ResultIcons, icon_color};

    /// Aplicar necesita un jugador en la escena.
    fn spawn_player(app: &mut App) {
        app.world_mut().spawn((
            codex_core::Player,
            Transform::default(),
            Sprite::from_color(Color::WHITE, Vec2::new(36., 66.)),
        ));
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
    fn a_free_creation_says_sin_costo() {
        let mut app = app();
        spawn_player(&mut app);
        tap(&mut app, KeyCode::Tab);
        app.world_mut().resource_mut::<InputLine>().0 = "<div></div>".to_string();
        ctrl_enter(&mut app);
        app.update();
        assert_eq!(
            text::<ResultText>(&mut app),
            "resultado: Applied (sin costo)"
        );
    }

    #[test]
    fn result_row_starts_empty_and_shows_the_last_result() {
        let mut app = app();
        spawn_player(&mut app);
        assert_eq!(text::<ResultText>(&mut app), "resultado: -");
        // Se aplica de verdad con Ctrl+Enter, como lo hace el jugador.
        tap(&mut app, KeyCode::Tab);
        app.world_mut().resource_mut::<InputLine>().0 =
            "<button id=\"light-btn\">Luz</button>".to_string();
        ctrl_enter(&mut app);
        app.update();
        assert_eq!(
            text::<ResultText>(&mut app),
            "resultado: Applied (-1 energy)"
        );
        app.world_mut().resource_mut::<InputLine>().0 = "<p></p>".to_string();
        ctrl_enter(&mut app);
        app.update();
        assert_eq!(text::<ResultText>(&mut app), "resultado: Unsupported");
    }

    /// La imagen y el color del ícono de `resultado:`; `None` si está oculto.
    fn result_icon(app: &mut App) -> Option<(Handle<Image>, Color)> {
        let world = app.world_mut();
        let (icon, node) = world
            .query_filtered::<(&ImageNode, &Node), With<ResultIcon>>()
            .single(world)
            .unwrap();
        (node.display != Display::None).then(|| (icon.image.clone(), icon.color))
    }

    #[test]
    fn the_result_icon_follows_the_last_result() {
        let mut app = app();
        assert_eq!(result_icon(&mut app), None);
        for result in [
            CodeResult::Applied,
            CodeResult::NoEffect,
            CodeResult::SyntaxError,
            CodeResult::Denied,
            CodeResult::Unsupported,
        ] {
            app.world_mut().resource_mut::<LastResult>().0 = Some(result);
            app.update();
            let image = app.world().resource::<ResultIcons>().get(result);
            assert_eq!(result_icon(&mut app), Some((image, icon_color(result))));
        }
        app.world_mut().resource_mut::<LastResult>().0 = None;
        app.update();
        assert_eq!(result_icon(&mut app), None);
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

    #[test]
    fn error_row_shows_the_parser_message_and_clears_on_success() {
        let mut app = app();
        spawn_player(&mut app);
        assert_eq!(text::<ErrorText>(&mut app), "");
        tap(&mut app, KeyCode::Tab);
        app.world_mut().resource_mut::<InputLine>().0 = "<p></p>".to_string();
        ctrl_enter(&mut app);
        app.update();
        let shown = text::<ErrorText>(&mut app);
        assert!(!shown.is_empty());
        assert_eq!(
            Some(shown),
            app.world()
                .resource::<crate::editor::LastMessage>()
                .0
                .clone()
        );
        let world = app.world_mut();
        let layout = world
            .query_filtered::<&TextLayout, With<ErrorText>>()
            .single(world)
            .unwrap();
        assert_eq!(layout.linebreak, LineBreak::AnyCharacter);
        app.world_mut().resource_mut::<InputLine>().0 =
            "<button id=\"light-btn\">Luz</button>".to_string();
        ctrl_enter(&mut app);
        app.update();
        assert_eq!(text::<ErrorText>(&mut app), "");
    }

    #[test]
    fn energy_row_follows_the_energy() {
        let mut app = app();
        spawn_player(&mut app);
        assert_eq!(text::<EnergyText>(&mut app), "energy: 10");
        tap(&mut app, KeyCode::Tab);
        app.world_mut().resource_mut::<InputLine>().0 =
            "<button id=\"light-btn\">Luz</button>".to_string();
        ctrl_enter(&mut app);
        app.update();
        assert_eq!(text::<EnergyText>(&mut app), "energy: 9");
    }

    #[test]
    fn result_and_energy_rows_follow_the_resources() {
        let mut app = app();
        app.world_mut().resource_mut::<LastResult>().0 = Some(CodeResult::Denied);
        app.world_mut().resource_mut::<Energy>().0 = 0;
        app.update();
        assert_eq!(text::<ResultText>(&mut app), "resultado: Denied");
        assert_eq!(text::<EnergyText>(&mut app), "energy: 0");
    }

    #[test]
    fn result_and_energy_rows_are_not_row_labels() {
        let mut app = app();
        let world = app.world_mut();
        let count = world
            .query_filtered::<Entity, (With<RowLabel>, Or<(With<ResultText>, With<EnergyText>)>)>()
            .iter(world)
            .count();
        assert_eq!(count, 0);
    }

    fn ctrl_enter(app: &mut App) {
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
}
