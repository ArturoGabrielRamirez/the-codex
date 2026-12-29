//! La caja de NAVI dentro de la consola del Hacker Mode: el mismo diálogo que el globo, en
//! renglones más angostos (D-203). Con el modo cerrado habla el globo.

use bevy::prelude::*;
use codex_hack::{HackFont, HackMode};

use crate::bubble::{BACKDROP, NAME, TEXT, footer, write};
use crate::pages::rewrap;
use crate::portrait::{FacePixel, letters, show_pixels, spawn_portrait};
use crate::{Bubble, Script};

/// Lugar y tamaño de la caja, en la escena de 960×540.
const LEFT: f32 = 20.;
const TOP: f32 = 378.;
const SIZE: Vec2 = Vec2::new(316., 114.);

#[derive(Component)]
pub(crate) struct BoxRoot;

#[derive(Component)]
pub(crate) struct BoxName;

#[derive(Component)]
pub(crate) struct BoxBody;

#[derive(Component)]
pub(crate) struct BoxKey;

pub(crate) fn spawn_box(mut commands: Commands, font: Res<HackFont>) {
    let text = |color: Color| {
        (
            Text::default(),
            TextFont::from(font.0.clone()).with_font_size(14.),
            TextColor(color),
        )
    };
    commands
        .spawn((
            BoxRoot,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(LEFT),
                top: Val::Px(TOP),
                width: Val::Px(SIZE.x),
                height: Val::Px(SIZE.y),
                column_gap: Val::Px(10.),
                padding: UiRect::axes(Val::Px(10.), Val::Px(6.)),
                border: UiRect::all(Val::Px(1.)),
                ..default()
            },
            BackgroundColor(BACKDROP),
            BorderColor::all(NAME),
            // Sobre el fondo de la consola.
            GlobalZIndex(8),
        ))
        .with_children(|bubble| {
            spawn_portrait(bubble, NAME);
            bubble
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    ..default()
                })
                .with_children(|column| {
                    column
                        .spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((BoxName, text(NAME)));
                            row.spawn((BoxKey, text(NAME)));
                        });
                    column.spawn((BoxBody, text(TEXT)));
                });
        });
}

/// Con el Hacker Mode abierto muestra a NAVI: su línea, o solo el retrato y el nombre si calla.
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_box(
    bubble: Res<Bubble>,
    script: Res<Script>,
    hack: Res<HackMode>,
    mut root: Single<&mut Node, With<BoxRoot>>,
    mut pixels: Query<(&FacePixel, &mut Visibility)>,
    mut name: Single<&mut Text, (With<BoxName>, Without<BoxBody>, Without<BoxKey>)>,
    mut body: Single<&mut Text, (With<BoxBody>, Without<BoxName>, Without<BoxKey>)>,
    mut key: Single<&mut Text, (With<BoxKey>, Without<BoxName>, Without<BoxBody>)>,
) {
    let open = *hack == HackMode::Open;
    let display = if open { Display::Flex } else { Display::None };
    if root.display != display {
        root.display = display;
    }
    if !open {
        return;
    }
    let page = bubble.page();
    show_pixels(letters(script.name()), &mut pixels);
    write(&mut name, script.name());
    write(&mut body, &page.map(rewrap).unwrap_or_default());
    let footer = page.map_or(String::new(), |_| footer(&bubble, *hack));
    write(&mut key, &footer);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{app, page, tap};
    use crate::{Bubble, Script, Trigger, bubble::BubbleRoot, portrait::FacePixel};

    fn set_mode(app: &mut App, mode: HackMode) {
        *app.world_mut().resource_mut::<HackMode>() = mode;
        app.update();
    }

    fn display<M: Component>(app: &mut App) -> Display {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<M>>()
            .single(world)
            .unwrap()
            .display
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

    fn silence(app: &mut App) {
        while page(app).is_some() {
            tap(app, KeyCode::KeyQ);
        }
    }

    #[test]
    fn the_box_replaces_the_bubble_while_open() {
        let mut app = app();
        assert_eq!(display::<BubbleRoot>(&mut app), Display::Flex);
        assert_eq!(display::<BoxRoot>(&mut app), Display::None);
        set_mode(&mut app, HackMode::Open);
        assert_eq!(display::<BubbleRoot>(&mut app), Display::None);
        assert_eq!(display::<BoxRoot>(&mut app), Display::Flex);
        assert!(text::<BoxBody>(&mut app).starts_with("¿H-hola?"));
    }

    #[test]
    fn opening_keeps_the_page() {
        let mut app = app();
        tap(&mut app, KeyCode::KeyQ);
        let second = page(&app);
        set_mode(&mut app, HackMode::Open);
        set_mode(&mut app, HackMode::Closed);
        assert_eq!(page(&app), second);
        assert!(app.world().resource::<Bubble>().page().is_some());
    }

    #[test]
    fn silent_navi_shows_only_her_name() {
        let mut app = app();
        silence(&mut app);
        set_mode(&mut app, HackMode::Open);
        assert_eq!(display::<BoxRoot>(&mut app), Display::Flex);
        let name = app.world().resource::<Script>().name();
        assert_eq!(text::<BoxName>(&mut app), name);
        assert_eq!(text::<BoxBody>(&mut app), "");
        assert_eq!(text::<BoxKey>(&mut app), "");
    }

    #[test]
    fn the_portrait_follows_the_letters_while_silent() {
        let lit = |app: &mut App| {
            let world = app.world_mut();
            world
                .query_filtered::<&Visibility, With<FacePixel>>()
                .iter(world)
                .filter(|v| **v != Visibility::Hidden)
                .count()
        };
        let mut app = app();
        silence(&mut app);
        set_mode(&mut app, HackMode::Open);
        let before = lit(&mut app);
        let mut script = app.world_mut().resource_mut::<Script>();
        script.react(Trigger::Rested);
        while script.next_line().is_some() {}
        app.update();
        assert!(lit(&mut app) > before);
    }
}
