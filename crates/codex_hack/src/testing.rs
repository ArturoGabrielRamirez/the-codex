//! Ayudas compartidas por las pruebas del Hacker Mode.

use bevy::input::{
    ButtonState,
    keyboard::{Key, KeyboardInput},
};
use bevy::prelude::*;
use codex_core::{Inspectable, Inspected, Simulation};

use crate::HackPlugin;
use crate::console::InputText;
use crate::input::{Caret, InputLine};

pub(crate) fn app() -> App {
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

pub(crate) fn tap(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
}

pub(crate) fn display<M: Component>(app: &mut App) -> Display {
    let world = app.world_mut();
    world
        .query_filtered::<&Node, With<M>>()
        .single(world)
        .unwrap()
        .display
}

pub(crate) fn text<M: Component>(app: &mut App) -> String {
    let world = app.world_mut();
    world
        .query_filtered::<&Text, With<M>>()
        .single(world)
        .unwrap()
        .0
        .clone()
}

pub(crate) fn key_event(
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

pub(crate) fn type_text(app: &mut App, text: &str) {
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

pub(crate) fn press_backspace(app: &mut App) {
    app.world_mut().write_message(key_event(
        KeyCode::Backspace,
        Key::Backspace,
        None,
        ButtonState::Pressed,
    ));
    app.update();
}

pub(crate) fn line(app: &App) -> String {
    app.world().resource::<InputLine>().0.clone()
}

pub(crate) fn press(app: &mut App, code: KeyCode, logical: Key) {
    app.world_mut()
        .write_message(key_event(code, logical, None, ButtonState::Pressed));
    app.update();
}

pub(crate) fn caret(app: &App) -> usize {
    app.world().resource::<Caret>().0
}

/// Una línea `abcd` escrita con el panel abierto.
pub(crate) fn open_with(text: &str) -> App {
    let mut app = app();
    tap(&mut app, KeyCode::Tab);
    type_text(&mut app, text);
    app
}

/// Pulsa la `Q` con `held` apretadas, como llega del teclado: con `text`.
pub(crate) fn q_with(app: &mut App, held: &[KeyCode], text: &str) {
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

/// Aplicar necesita un jugador en la escena.
pub(crate) fn spawn_player(app: &mut App) {
    app.world_mut().spawn((
        codex_core::Player,
        Transform::default(),
        Sprite::from_color(Color::WHITE, Vec2::new(36., 66.)),
    ));
}

pub(crate) fn ctrl_enter(app: &mut App) {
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

/// La línea tal como se ve: el `> ` y sus tramos, con `|` delante de la celda del cursor, o `_`
/// si el cursor está al final.
pub(crate) fn drawn(app: &mut App) -> String {
    let world = app.world_mut();
    let (text, children) = world
        .query_filtered::<(&Text, &Children), With<InputText>>()
        .single(world)
        .unwrap();
    let mut line = text.0.clone();
    for &child in children {
        let span = &world.get::<TextSpan>(child).unwrap().0;
        if world.get::<TextBackgroundColor>(child).is_none() {
            line.push_str(span);
        } else if span == "\u{a0}" {
            line.push('_');
        } else {
            line.push('|');
            line.push_str(span);
        }
    }
    line
}
