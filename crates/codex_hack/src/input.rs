//! La línea de entrada del Hacker Mode: lo que se escribe y dónde está el cursor.

use bevy::{
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
};

use crate::HackMode;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::InputText;
    use crate::testing::*;
    use bevy::input::keyboard::Key;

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
