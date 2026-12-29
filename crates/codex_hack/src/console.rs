//! La consola del Hacker Mode, debajo del suelo: la caja `ESCRIBIR` con la línea, lo que pasó o va
//! a pasar, y las teclas (D-203). NAVI dibuja su propia caja a la izquierda (`codex_navi`).

use bevy::prelude::*;
use codex_core::CodeResult;
use codex_html::TokenKind;

use crate::{
    HackMode,
    editor::{LastCost, LastMessage, LastResult},
    feedback::{ICON_SIZE, ResultIcons, icon_color},
    input::{Caret, InputLine, Piece, pieces, window_start},
    preview::{Preview, refresh_preview},
    theme::*,
    wrap::wrap_message,
};

/// Donde empieza el fondo, en la escena de 960×540: justo debajo del suelo.
const TOP: f32 = 369.;
/// Columnas del mensaje de un error.
const MESSAGE_COLS: usize = 65;
/// Lo que aparece antes de la línea.
const PROMPT: &str = "> ";

/// Lo que se muestra debajo de la línea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Status {
    Empty,
    Preview(String),
    Result {
        result: CodeResult,
        title: String,
        message: Vec<String>,
    },
}

/// Lo primero que corresponda: la vista previa, el último resultado o nada.
pub(crate) fn status(
    preview: &Preview,
    last: &LastResult,
    cost: &LastCost,
    message: &LastMessage,
) -> Status {
    if let Some(planned) = &preview.0 {
        return Status::Preview(planned.text.clone());
    }
    let Some(result) = last.0 else {
        return Status::Empty;
    };
    let label = result.label();
    let title = match result {
        CodeResult::Applied if cost.0 > 0 => format!("{label} · -{} Energy", cost.0),
        CodeResult::Applied => format!("{label} · sin costo"),
        CodeResult::NoEffect => label.to_string(),
        _ => format!("{label} · no gastó Energy"),
    };
    let message = message
        .0
        .as_deref()
        .map_or_else(Vec::new, |text| wrap_message(text, MESSAGE_COLS));
    Status::Result {
        result,
        title,
        message,
    }
}

/// Si el resultado es un error: el cursor lo acompaña con su color.
fn is_error(status: &Status) -> bool {
    matches!(
        status,
        Status::Result {
            result: CodeResult::SyntaxError | CodeResult::Denied | CodeResult::Unsupported,
            ..
        }
    )
}

#[derive(Component)]
pub(crate) struct ConsoleRoot;

/// La línea `> …`, con un tramo hijo por color.
#[derive(Component)]
pub(crate) struct InputText;

#[derive(Component)]
pub(crate) struct StatusIcon;

#[derive(Component)]
pub(crate) struct StatusText;

#[derive(Component)]
pub(crate) struct StatusMessage;

/// La fila de teclas, al pie.
#[derive(Component)]
pub(crate) struct KeyRow;

/// `Ctrl+Enter`, que solo se ve con algo escrito.
#[derive(Component)]
pub(crate) struct ApplyKey;

pub(crate) struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_console).add_systems(
            Update,
            (
                show_console.run_if(resource_changed::<HackMode>),
                show_apply_key.run_if(resource_changed::<InputLine>),
                show_status,
                show_line,
            )
                .after(refresh_preview),
        );
    }
}

fn spawn_console(mut commands: Commands, font: Res<HackFont>) {
    let font = &font.0;
    commands
        .spawn((
            ConsoleRoot,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.),
                top: Val::Px(TOP),
                width: Val::Percent(100.),
                height: Val::Px(540. - TOP),
                ..default()
            },
            BackgroundColor(BACKDROP),
            // Debajo del panel de datos y de la caja de NAVI.
            GlobalZIndex(7),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(346.),
                    top: Val::Px(378. - TOP),
                    width: Val::Px(594.),
                    height: Val::Px(114.),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::axes(Val::Px(12.), Val::Px(6.)),
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                BackgroundColor(CODE_BG),
                BorderColor::all(CODE_BORDER),
            ))
            .with_children(|write| {
                write.spawn(label("ESCRIBIR", 14., CODE_TAG, font));
                write.spawn((
                    InputText,
                    label(PROMPT, 18., INPUT, font),
                    TextLayout::new_with_no_wrap(),
                ));
                write
                    .spawn(Node {
                        column_gap: Val::Px(6.),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            StatusIcon,
                            ImageNode::default(),
                            Node {
                                width: Val::Px(ICON_SIZE),
                                height: Val::Px(ICON_SIZE),
                                flex_shrink: 0.,
                                display: Display::None,
                                ..default()
                            },
                        ));
                        row.spawn((StatusText, label("", 14., VALUE, font)));
                    });
                write.spawn((
                    StatusMessage,
                    label("", 14., ERROR, font),
                    TextLayout::new_with_no_wrap(),
                    Node {
                        margin: UiRect::left(Val::Px(ICON_SIZE + 6.)),
                        ..default()
                    },
                ));
            });
            root.spawn((
                KeyRow,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(20.),
                    top: Val::Px(503. - TOP),
                    column_gap: Val::Px(20.),
                    ..default()
                },
            ))
            .with_children(|row| {
                key(row, ApplyKey, "Ctrl+Enter", "Aplicar", font);
                key(row, (), "↑ ↓", "Objeto", font);
                key(row, (), "/scan", "Escanear", font);
                key(row, (), "Esc", "Reanudar", font);
            });
        });
}

/// Una tecla recuadrada con lo que hace al lado.
fn key(
    row: &mut ChildSpawnerCommands,
    marker: impl Bundle,
    name: &str,
    action: &str,
    font: &Handle<Font>,
) {
    row.spawn((
        marker,
        Node {
            column_gap: Val::Px(8.),
            align_items: AlignItems::Center,
            ..default()
        },
    ))
    .with_children(|pair| {
        pair.spawn((
            Node {
                padding: UiRect::axes(Val::Px(6.), Val::Px(1.)),
                border: UiRect::all(Val::Px(1.)),
                ..default()
            },
            BorderColor::all(SECONDARY),
        ))
        .with_child(label(name, 14., VALUE, font));
        pair.spawn(label(action, 14., SECONDARY, font));
    });
}

fn show_console(mode: Res<HackMode>, mut root: Single<&mut Node, With<ConsoleRoot>>) {
    root.display = if *mode == HackMode::Open {
        Display::Flex
    } else {
        Display::None
    };
}

fn show_apply_key(line: Res<InputLine>, mut key: Single<&mut Node, With<ApplyKey>>) {
    let display = if line.0.trim().is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    if key.display != display {
        key.display = display;
    }
}

type StatusParts<'a> = (&'a mut Text, &'a mut TextColor);

/// Escribe debajo de la línea la vista previa o el último resultado, con su ícono.
#[allow(clippy::too_many_arguments)]
fn show_status(
    preview: Res<Preview>,
    last: Res<LastResult>,
    cost: Res<LastCost>,
    message: Res<LastMessage>,
    icons: Option<Res<ResultIcons>>,
    mut icon: Single<(&mut ImageNode, &mut Node), With<StatusIcon>>,
    mut title: Single<StatusParts, (With<StatusText>, Without<StatusMessage>)>,
    mut body: Single<&mut Text, (With<StatusMessage>, Without<StatusText>)>,
    mut shown: Local<Option<Status>>,
) {
    let next = status(&preview, &last, &cost, &message);
    if shown.as_ref() == Some(&next) {
        return;
    }
    let Some(icons) = icons else {
        return;
    };
    let (image, node) = &mut *icon;
    let (text, color) = &mut *title;
    node.display = Display::None;
    body.0.clear();
    match &next {
        Status::Empty => text.0.clear(),
        Status::Preview(planned) => {
            text.0.clone_from(planned);
            color.0 = MISSING;
        }
        Status::Result {
            result,
            title,
            message,
        } => {
            text.0.clone_from(title);
            color.0 = if *result == CodeResult::Applied {
                VALUE
            } else {
                ERROR
            };
            body.0 = message.join("\n");
            image.image = icons.get(*result);
            image.color = icon_color(*result);
            node.display = Display::Flex;
        }
    }
    *shown = Some(next);
}

pub(crate) fn token_color(kind: TokenKind) -> Color {
    match kind {
        TokenKind::Tag => CODE_TAG,
        TokenKind::Attr => ATTR,
        TokenKind::Value => ENERGY,
        TokenKind::Text => INPUT,
        TokenKind::Missing => MISSING,
    }
}

/// Lo que ya está dibujado de la línea: desde qué celda, sus trozos y si el cursor marca un error.
#[derive(Default)]
struct Drawn {
    start: usize,
    pieces: Vec<(String, Piece)>,
    error: bool,
}

/// Dibuja la línea con un color por tramo, desplazada para que el cursor quede a la vista.
#[allow(clippy::too_many_arguments)]
fn show_line(
    mut commands: Commands,
    line: Res<InputLine>,
    caret: Res<Caret>,
    preview: Res<Preview>,
    last: Res<LastResult>,
    cost: Res<LastCost>,
    message: Res<LastMessage>,
    font: Res<HackFont>,
    text: Single<Entity, With<InputText>>,
    mut drawn: Local<Drawn>,
) {
    let len = line.0.chars().count();
    let at = len - caret.0.min(len);
    drawn.start = window_start(len, at, drawn.start);
    let next = pieces(&line.0, at, drawn.start);
    let error = is_error(&status(&preview, &last, &cost, &message));
    if drawn.pieces == next && drawn.error == error {
        return;
    }
    commands
        .entity(*text)
        .despawn_related::<Children>()
        .with_children(|spans| {
            for (content, piece) in &next {
                let color = match piece {
                    Piece::Code(kind) => token_color(*kind),
                    Piece::Cursor => ON_BAR,
                    Piece::More => SECONDARY,
                };
                let mut span = spans.spawn((
                    TextSpan::new(content.clone()),
                    TextFont::from(font.0.clone()).with_font_size(18.),
                    TextColor(color),
                ));
                if *piece == Piece::Cursor {
                    span.insert(TextBackgroundColor(if error { ERROR } else { INPUT }));
                }
            }
        });
    drawn.pieces = next;
    drawn.error = error;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;

    fn display_of<M: Component>(app: &mut App) -> Display {
        display::<M>(app)
    }

    fn set_line(app: &mut App, text: &str) {
        app.world_mut().resource_mut::<InputLine>().0 = text.to_string();
        app.update();
    }

    /// Aplica `text` de verdad con `Ctrl+Enter`, como el jugador.
    fn apply(app: &mut App, text: &str) {
        app.world_mut().resource_mut::<InputLine>().0 = text.to_string();
        ctrl_enter(app);
        app.update();
    }

    fn open() -> App {
        let mut app = app();
        spawn_player(&mut app);
        tap(&mut app, KeyCode::Tab);
        app
    }

    fn spans(app: &mut App) -> Vec<(String, Color, Option<Color>)> {
        let world = app.world_mut();
        let children = world
            .query_filtered::<&Children, With<InputText>>()
            .single(world)
            .unwrap()
            .to_vec();
        children
            .iter()
            .map(|&c| {
                (
                    world.get::<TextSpan>(c).unwrap().0.clone(),
                    world.get::<TextColor>(c).unwrap().0,
                    world.get::<TextBackgroundColor>(c).map(|b| b.0),
                )
            })
            .collect()
    }

    #[test]
    fn titles_name_the_result_and_its_cost() {
        let title = |result, cost| {
            let status = status(
                &Preview(None),
                &LastResult(Some(result)),
                &LastCost(cost),
                &LastMessage(None),
            );
            match status {
                Status::Result { title, .. } => title,
                other => panic!("{other:?}"),
            }
        };
        assert_eq!(title(CodeResult::Applied, 1), "Applied · -1 Energy");
        assert_eq!(title(CodeResult::Applied, 0), "Applied · sin costo");
        assert_eq!(title(CodeResult::NoEffect, 0), "NoEffect");
        assert_eq!(
            title(CodeResult::SyntaxError, 0),
            "SyntaxError · no gastó Energy"
        );
        assert_eq!(title(CodeResult::Denied, 0), "Denied · no gastó Energy");
        assert_eq!(
            title(CodeResult::Unsupported, 0),
            "Unsupported · no gastó Energy"
        );
    }

    #[test]
    fn a_creation_says_what_it_cost() {
        let mut app = open();
        assert_eq!(text::<StatusText>(&mut app), "");
        apply(&mut app, r#"<button id="light-btn">Luz</button>"#);
        assert_eq!(text::<StatusText>(&mut app), "Applied · -1 Energy");
        apply(&mut app, "<div></div>");
        assert_eq!(text::<StatusText>(&mut app), "Applied · sin costo");
        apply(&mut app, "<p></p>");
        // La línea sigue sin poder aplicarse: queda el resultado.
        assert_eq!(
            text::<StatusText>(&mut app),
            "Unsupported · no gastó Energy"
        );
    }

    #[test]
    fn a_preview_hides_the_last_result() {
        let mut app = open();
        apply(&mut app, "<p></p>");
        let message = text::<StatusMessage>(&mut app);
        assert!(!message.is_empty());
        set_line(&mut app, "<div></div>");
        assert_eq!(
            text::<StatusText>(&mut app),
            "Crea un div delante tuyo · sin costo"
        );
        assert_eq!(text::<StatusMessage>(&mut app), "");
        assert_eq!(display_of::<StatusIcon>(&mut app), Display::None);
        set_line(&mut app, "<p></p>");
        assert_eq!(text::<StatusMessage>(&mut app), message);
    }

    #[test]
    fn the_error_message_is_complete_and_clears_on_success() {
        let mut app = open();
        apply(&mut app, "<p></p>");
        let shown = text::<StatusMessage>(&mut app);
        assert_eq!(
            Some(shown.replace('\n', " ")),
            app.world().resource::<LastMessage>().0.clone()
        );
        apply(&mut app, r#"<button id="light-btn">Luz</button>"#);
        assert_eq!(text::<StatusMessage>(&mut app), "");
    }

    #[test]
    fn the_longest_message_fits_in_two_lines() {
        let value = "a".repeat(80 - r#"<div data-material=""></div>"#.len());
        for message in [
            format!(
                r#"el material "{value}" no está habilitado: por ahora water, sand, ash, wood o stone"#
            ),
            format!("comando desconocido: /{}. Por ahora: /scan", "a".repeat(79)),
        ] {
            let lines = crate::wrap::wrap_message(&message, 65);
            assert!(lines.len() <= 2, "{lines:?}");
            assert!(lines.iter().all(|l| l.chars().count() <= 65), "{lines:?}");
            let joined = |s: &str| s.replace(' ', "");
            assert_eq!(joined(&lines.concat()), joined(&message));
        }
    }

    #[test]
    fn the_result_icon_follows_the_last_result() {
        let icon = |app: &mut App| {
            let world = app.world_mut();
            let (icon, node) = world
                .query_filtered::<(&ImageNode, &Node), With<StatusIcon>>()
                .single(world)
                .unwrap();
            (node.display != Display::None).then(|| (icon.image.clone(), icon.color))
        };
        let mut app = app();
        assert_eq!(icon(&mut app), None);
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
            assert_eq!(icon(&mut app), Some((image, icon_color(result))));
        }
        app.world_mut().resource_mut::<LastResult>().0 = None;
        app.update();
        assert_eq!(icon(&mut app), None);
    }

    #[test]
    fn the_console_shows_only_while_open() {
        let mut app = app();
        assert_eq!(display_of::<ConsoleRoot>(&mut app), Display::None);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(display_of::<ConsoleRoot>(&mut app), Display::Flex);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(display_of::<ConsoleRoot>(&mut app), Display::None);
    }

    #[test]
    fn the_apply_key_needs_something_written() {
        let mut app = open();
        assert_eq!(display_of::<ApplyKey>(&mut app), Display::None);
        set_line(&mut app, "   ");
        assert_eq!(display_of::<ApplyKey>(&mut app), Display::None);
        set_line(&mut app, "a");
        assert_eq!(display_of::<ApplyKey>(&mut app), Display::Flex);
    }

    #[test]
    fn the_keys_are_named() {
        let mut app = app();
        let world = app.world_mut();
        let texts: Vec<String> = world
            .query::<&Text>()
            .iter(world)
            .map(|t| t.0.clone())
            .collect();
        for wanted in [
            "Ctrl+Enter",
            "Aplicar",
            "↑ ↓",
            "Objeto",
            "/scan",
            "Escanear",
            "Esc",
            "Reanudar",
        ] {
            assert!(texts.iter().any(|t| t == wanted), "{wanted}: {texts:?}");
        }
    }

    #[test]
    fn the_line_is_drawn_with_its_colors() {
        let mut app = open();
        set_line(&mut app, "<div>");
        let spans = spans(&mut app);
        let joined: String = spans.iter().map(|s| s.0.as_str()).collect();
        assert_eq!(joined, "<div>\u{a0}");
        assert_eq!(spans[0].1, CODE_TAG);
        assert_eq!(spans.last().unwrap().2, Some(INPUT), "el cursor");
    }

    #[test]
    fn the_cursor_turns_red_on_an_error() {
        let mut app = open();
        apply(&mut app, "<p></p>");
        assert_eq!(spans(&mut app).last().unwrap().2, Some(ERROR));
        set_line(&mut app, "<div></div>");
        assert_eq!(spans(&mut app).last().unwrap().2, Some(INPUT));
    }

    #[test]
    fn a_silent_button_is_told_on_reopening() {
        let mut app = app();
        app.world_mut().resource_mut::<LastResult>().0 = Some(CodeResult::NoEffect);
        app.update();
        tap(&mut app, KeyCode::Tab);
        assert_eq!(text::<StatusText>(&mut app), "NoEffect");
    }
}
