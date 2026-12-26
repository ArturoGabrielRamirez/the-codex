//! Los diálogos que no deben pasar de largo (la bienvenida y la N) frenan la sala: el mundo queda
//! en pausa, se oscurece y solo responde `Q`. Con el Hacker Mode abierto el mundo ya está en
//! pausa y no se frena nada más; si el diálogo sigue ahí al cerrarlo, ahí frena.

use bevy::prelude::*;
use codex_book::BookMode;
use codex_core::Simulation;
use codex_hack::HackMode;

use crate::Bubble;

/// Lo que sigue respondiendo con la sala frenada: avanzar y las teclas de ventana y de pruebas.
const ALLOWED: [KeyCode; 3] = [KeyCode::KeyQ, KeyCode::F3, KeyCode::F11];

/// El velo que oscurece la sala, debajo del globo.
#[derive(Component)]
pub(crate) struct Veil;

fn holding(bubble: &Bubble, hack: HackMode, book: BookMode) -> bool {
    bubble.must_read() && hack == HackMode::Closed && book == BookMode::Closed
}

pub(crate) fn spawn_veil(mut commands: Commands) {
    commands.spawn((
        Veil,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
        BackgroundColor(Color::srgba(0., 0., 0., 0.45)),
        GlobalZIndex(6),
    ));
}

/// Borra las demás teclas y el mouse antes de que alguien los lea.
pub(crate) fn mute_input(
    bubble: Res<Bubble>,
    hack: Res<HackMode>,
    book: Res<BookMode>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Option<ResMut<ButtonInput<MouseButton>>>,
) {
    if !holding(&bubble, *hack, *book) {
        return;
    }
    let muted: Vec<KeyCode> = keys
        .get_pressed()
        .chain(keys.get_just_pressed())
        .filter(|key| !ALLOWED.contains(key))
        .copied()
        .collect();
    for key in muted {
        keys.reset(key);
    }
    if let Some(mut mouse) = mouse {
        mouse.reset_all();
    }
}

/// Pausa mientras el diálogo frena y reanuda solo lo que ella pausó.
pub(crate) fn pause_for_dialogue(
    bubble: Res<Bubble>,
    hack: Res<HackMode>,
    book: Res<BookMode>,
    mut simulation: ResMut<Simulation>,
    mut veil: Single<&mut Node, With<Veil>>,
    mut paused: Local<bool>,
) {
    let holds = holding(&bubble, *hack, *book);
    let display = if holds { Display::Flex } else { Display::None };
    if veil.display != display {
        veil.display = display;
    }
    if holds {
        if *simulation == Simulation::Running {
            *simulation = Simulation::Paused;
        }
        *paused = true;
    } else if *paused {
        *paused = false;
        if *hack == HackMode::Closed && *book == BookMode::Closed {
            *simulation = Simulation::Running;
        }
    }
}
