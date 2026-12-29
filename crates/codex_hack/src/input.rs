//! La línea de entrada del Hacker Mode: lo que se escribe y dónde está el cursor.

use bevy::{
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
};

use codex_html::{Token, TokenKind, highlight};

use crate::{HackMode, scan_command::is_command};

/// Máximo de caracteres de la línea de entrada.
pub(crate) const MAX_LINE: usize = 80;

/// Línea de entrada del panel: el texto que se tipeó con el modo abierto.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct InputLine(pub String);

/// Posición del cursor en la línea, en caracteres **contados desde el final**: 0 es al final.
/// Así una línea que se reemplaza desde afuera (se libera al crear) deja el cursor al final.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct Caret(pub usize);

pub(crate) struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<KeyboardInput>()
            .init_resource::<InputLine>()
            .init_resource::<Caret>()
            .add_systems(PreUpdate, capture_input.after(crate::update_mode));
    }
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
pub(crate) fn byte_of(text: &str, index: usize) -> usize {
    text.char_indices()
        .nth(index)
        .map_or(text.len(), |(byte, _)| byte)
}

/// Celdas de la línea a la vista, contando la del cursor.
pub(crate) const VISIBLE: usize = 50;

/// Qué es cada trozo de lo que se dibuja.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece {
    Code(TokenKind),
    Cursor,
    /// `…`: hay texto oculto de este lado.
    More,
}

/// Primera celda visible de una línea de `len` caracteres con el cursor en `at`. Se mueve lo
/// mínimo desde `start` para que el cursor quede a la vista, sin caer sobre un `…`.
pub(crate) fn window_start(len: usize, at: usize, start: usize) -> usize {
    let cells = len + 1;
    if cells <= VISIBLE {
        return 0;
    }
    let last = cells - VISIBLE;
    let mut start = start.min(last);
    if start > 0 && at < start + 1 {
        start = at.saturating_sub(1);
    }
    if start < last && at + 2 > start + VISIBLE {
        start = (at + 2 - VISIBLE).min(last);
    }
    start
}

/// Lo que se dibuja de `line`, en orden: tramos con su color, el cursor y los `…`.
pub(crate) fn pieces(line: &str, at: usize, start: usize) -> Vec<(String, Piece)> {
    let tokens = if is_command(line) {
        vec![Token {
            text: line,
            kind: TokenKind::Text,
        }]
    } else {
        highlight(line)
    };
    let cells: Vec<(char, Piece)> = tokens
        .iter()
        .flat_map(|t| t.text.chars().map(|c| (c, Piece::Code(t.kind))))
        // La celda que sigue al último carácter: un espacio duro, para que se vea el fondo.
        .chain([('\u{a0}', Piece::Code(TokenKind::Text))])
        .collect();
    let end = (start + VISIBLE).min(cells.len());
    let mut shown: Vec<(String, Piece)> = Vec::new();
    for (index, &(ch, piece)) in cells.iter().enumerate().take(end).skip(start) {
        let (ch, piece) = if index == at {
            (ch, Piece::Cursor)
        } else if (index == start && start > 0) || (index + 1 == end && end < cells.len()) {
            ('…', Piece::More)
        } else if index + 1 == cells.len() {
            // Sin cursor encima, la celda del final no se dibuja.
            continue;
        } else {
            (ch, piece)
        };
        match shown.last_mut() {
            Some(last) if last.1 == piece => last.0.push(ch),
            _ => shown.push((ch.to_string(), piece)),
        }
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::InputText;
    use crate::testing::*;
    use bevy::input::keyboard::Key;

    use TokenKind::Text as Plain;

    fn cursors(pieces: &[(String, Piece)]) -> usize {
        pieces.iter().filter(|p| p.1 == Piece::Cursor).count()
    }

    fn cells(pieces: &[(String, Piece)]) -> usize {
        pieces.iter().map(|p| p.0.chars().count()).sum()
    }

    #[test]
    fn short_lines_do_not_scroll() {
        assert_eq!(window_start(49, 49, 7), 0);
    }

    /// El cursor recorre la línea de punta a punta y de vuelta, y siempre se ve.
    #[test]
    fn the_cursor_is_always_in_view() {
        for len in [0, 49, 50, 51, 80] {
            let line = "a".repeat(len);
            let mut start = 0;
            for at in (0..=len).rev().chain(0..=len) {
                start = window_start(len, at, start);
                let shown = pieces(&line, at, start);
                assert_eq!(cursors(&shown), 1, "len {len} at {at}: {shown:?}");
                assert!(cells(&shown) <= VISIBLE, "len {len} at {at}: {shown:?}");
            }
        }
    }

    #[test]
    fn the_window_moves_as_little_as_possible() {
        assert_eq!(window_start(80, 80, 0), 31);
        assert_eq!(window_start(80, 40, 31), 31);
        assert_eq!(window_start(80, 20, 31), 19);
    }

    #[test]
    fn cut_sides_show_an_ellipsis() {
        let line = "a".repeat(80);
        let sides = |at, start| {
            let shown = pieces(&line, at, start);
            (
                shown.first().unwrap().1 == Piece::More,
                shown.last().unwrap().1 == Piece::More,
            )
        };
        assert_eq!(sides(80, 31), (true, false));
        assert_eq!(sides(0, 0), (false, true));
        assert_eq!(sides(40, 15), (true, true));
    }

    #[test]
    fn accents_survive_the_edges() {
        let line = "ñ".repeat(80);
        let mut start = 0;
        for at in (0..=80).rev() {
            start = window_start(80, at, start);
            assert_eq!(cursors(&pieces(&line, at, start)), 1);
        }
    }

    #[test]
    fn a_command_is_plain_text() {
        assert_eq!(
            pieces("/scan", 5, 0),
            [
                ("/scan".to_string(), Piece::Code(Plain)),
                ("\u{a0}".to_string(), Piece::Cursor)
            ]
        );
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
}
