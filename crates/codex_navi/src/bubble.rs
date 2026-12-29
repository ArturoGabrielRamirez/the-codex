//! El globo de NAVI: abajo y al centro, con el nombre arriba. Solo pasa de página o se cierra con
//! `Q` (`Ctrl+Q` con el Hacker Mode abierto) y se oculta mientras el Codex está abierto.

use bevy::prelude::*;
use codex_book::BookMode;
use codex_hack::{HackFont, HackMode};

use crate::portrait::{FacePixel, letters, show_pixels, spawn_portrait};
use crate::{LineId, Script, paginate};

/// El retrato y al lado dos renglones de 44 caracteres.
const WIDTH: f32 = 450.;
/// Deja libres la pista de `Tab` y el aviso del Codex, que van pegados abajo.
const BOTTOM: f32 = 64.;
pub(crate) const TEXT: Color = Color::srgb_u8(215, 235, 225);
pub(crate) const NAME: Color = Color::srgb_u8(125, 225, 190);
pub(crate) const BACKDROP: Color = Color::srgba_u8(3, 10, 8, 230);

/// Lo que se está diciendo: las páginas y cuál se ve.
#[derive(Resource, Default)]
pub struct Bubble {
    pages: Vec<String>,
    page: usize,
    /// Frena la sala hasta que se cierre.
    must_read: bool,
    /// Es la bienvenida: su última página invita a empezar.
    greeting: bool,
}

impl Bubble {
    pub fn page(&self) -> Option<&str> {
        self.pages.get(self.page).map(String::as_str)
    }

    fn has_more(&self) -> bool {
        self.page + 1 < self.pages.len()
    }

    pub(crate) fn must_read(&self) -> bool {
        self.must_read && self.page().is_some()
    }

    fn say(&mut self, line: LineId) {
        self.pages = paginate(line.text());
        self.page = 0;
        self.greeting = line == LineId::Greeting;
        self.must_read = self.greeting || line == LineId::Sanctuary;
    }

    /// Pasa de página; después de la última queda libre.
    fn advance(&mut self) {
        self.page += 1;
        if self.page().is_none() {
            self.close();
        }
    }

    pub(crate) fn close(&mut self) {
        *self = Self::default();
    }
}

/// Con el Hacker Mode abierto una `Q` sola se escribe en la línea, así que hace falta `Ctrl`.
/// `altgr` es `AltRight`: en teclado latinoamericano `AltGr+Q` es `@` y llega con `Ctrl`.
pub fn advance_pressed(q_just: bool, mode: HackMode, ctrl: bool, altgr: bool) -> bool {
    q_just
        && match mode {
            HackMode::Closed => !ctrl,
            HackMode::Open => ctrl && !altgr,
        }
}

#[derive(Component)]
pub(crate) struct BubbleRoot;

#[derive(Component)]
pub(crate) struct NameText;

#[derive(Component)]
pub(crate) struct BodyText;

#[derive(Component)]
pub(crate) struct MoreText;

pub(crate) fn spawn_bubble(mut commands: Commands, font: Res<HackFont>) {
    let text = |color: Color| {
        (
            Text::default(),
            TextFont::from(font.0.clone()).with_font_size(14.),
            TextColor(color),
        )
    };
    commands
        .spawn((
            BubbleRoot,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                bottom: Val::Px(BOTTOM),
                padding: UiRect::horizontal(Val::Px(16.)),
                width: Val::Percent(100.),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(7),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(WIDTH),
                    column_gap: Val::Px(10.),
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(Val::Px(10.), Val::Px(6.)),
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                BackgroundColor(BACKDROP),
                BorderColor::all(NAME),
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
                        column.spawn((NameText, text(NAME)));
                        column.spawn((BodyText, text(TEXT)));
                        column.spawn((
                            MoreText,
                            text(NAME),
                            Node {
                                align_self: AlignSelf::FlexEnd,
                                ..default()
                            },
                        ));
                    });
            });
        });
}

/// Atiende `Q` y, cuando el globo queda libre, toma la línea siguiente.
pub(crate) fn drive_bubble(
    keys: Res<ButtonInput<KeyCode>>,
    hack: Res<HackMode>,
    book: Res<BookMode>,
    mut script: ResMut<Script>,
    mut bubble: ResMut<Bubble>,
) {
    if *book == BookMode::Open {
        return;
    }
    let pressed = advance_pressed(
        keys.just_pressed(KeyCode::KeyQ),
        *hack,
        keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]),
        keys.pressed(KeyCode::AltRight),
    );
    if pressed {
        bubble.advance();
    }
    if bubble.page().is_none() {
        script.screen_free();
        if let Some(line) = script.next_line() {
            bubble.say(line);
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn show_bubble(
    bubble: Res<Bubble>,
    book: Res<BookMode>,
    script: Res<Script>,
    hack: Res<HackMode>,
    mut root: Single<&mut Node, With<BubbleRoot>>,
    mut pixels: Query<(&FacePixel, &mut Visibility)>,
    mut name: Single<&mut Text, (With<NameText>, Without<BodyText>, Without<MoreText>)>,
    mut body: Single<&mut Text, (With<BodyText>, Without<NameText>, Without<MoreText>)>,
    mut more: Single<&mut Text, (With<MoreText>, Without<NameText>, Without<BodyText>)>,
) {
    // Con el Hacker Mode abierto habla en su caja de la consola.
    let page = bubble
        .page()
        .filter(|_| *book == BookMode::Closed && *hack == HackMode::Closed);
    let display = if page.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if root.display != display {
        root.display = display;
    }
    let Some(page) = page else {
        return;
    };
    let footer = footer(&bubble, *hack);
    show_pixels(letters(script.name()), &mut pixels);
    write(&mut name, script.name());
    write(&mut body, page);
    write(&mut more, &footer);
}

/// Como no se va solo, el globo dice con qué se sigue.
pub(crate) fn footer(bubble: &Bubble, mode: HackMode) -> String {
    let key = match mode {
        HackMode::Closed => "[Q]",
        HackMode::Open => "[Ctrl+Q]",
    };
    if bubble.has_more() {
        format!("▸ {key}")
    } else if bubble.greeting {
        format!("{key} Comenzar")
    } else {
        key.to_string()
    }
}

pub(crate) fn write(text: &mut Mut<Text>, value: &str) {
    if text.0 != value {
        text.0 = value.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{app, page, tap};

    #[test]
    fn q_advances_alone_when_closed_and_with_ctrl_when_open() {
        assert!(advance_pressed(true, HackMode::Closed, false, false));
        assert!(advance_pressed(true, HackMode::Open, true, false));
        assert!(!advance_pressed(true, HackMode::Open, false, false));
        assert!(!advance_pressed(true, HackMode::Open, true, true));
        assert!(!advance_pressed(false, HackMode::Closed, false, false));
    }

    #[test]
    fn q_moves_to_the_next_page_and_closes_on_the_last() {
        let mut app = app();
        let first = page(&app).unwrap();
        tap(&mut app, KeyCode::KeyQ);
        let second = page(&app).unwrap();
        assert_ne!(first, second);
        while page(&app).is_some() {
            tap(&mut app, KeyCode::KeyQ);
        }
    }

    #[test]
    fn a_page_stays_until_the_key() {
        let mut app = app();
        let first = page(&app);
        // 200 s sin tocar nada.
        for _ in 0..400 {
            app.update();
        }
        assert_eq!(page(&app), first);
    }

    #[test]
    fn the_bubble_says_which_key_moves_it() {
        let mut app = app();
        assert_eq!(footer(&mut app), "▸ [Q]");
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Open;
        app.update();
        assert_eq!(box_key(&mut app), "▸ [Ctrl+Q]");
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Closed;
        tap(&mut app, KeyCode::KeyQ);
        app.update();
        assert_eq!(
            footer(&mut app),
            "[Q] Comenzar",
            "en la última no hay flecha"
        );
    }

    fn box_key(app: &mut App) -> String {
        let world = app.world_mut();
        world
            .query_filtered::<&Text, With<crate::console_box::BoxKey>>()
            .single(world)
            .unwrap()
            .0
            .clone()
    }

    fn footer(app: &mut App) -> String {
        let world = app.world_mut();
        world
            .query_filtered::<&Text, With<MoreText>>()
            .single(world)
            .unwrap()
            .0
            .clone()
    }

    #[test]
    fn the_open_codex_hides_it_and_ignores_the_key() {
        let mut app = app();
        let first = page(&app);
        *app.world_mut().resource_mut::<BookMode>() = BookMode::Open;
        for _ in 0..30 {
            app.update();
        }
        tap(&mut app, KeyCode::KeyQ);
        assert_eq!(page(&app), first);
        assert_eq!(shown(&mut app), Display::None);
        *app.world_mut().resource_mut::<BookMode>() = BookMode::Closed;
        app.update();
        assert_eq!(shown(&mut app), Display::Flex);
    }

    /// Visto en pantalla: pegado abajo tapaba la pista de `Tab`. Se queda centrado aunque se abra el
    /// Hacker Mode; si el panel llega hasta ahí, lo tapa.
    #[test]
    fn it_stays_centered_above_the_hint() {
        let mut app = app();
        assert_eq!(root(&mut app).bottom, Val::Px(64.));
        assert_eq!(root(&mut app).justify_content, JustifyContent::Center);
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Open;
        app.update();
        assert_eq!(root(&mut app).display, Display::None, "habla en su caja");
    }

    /// El panel del Hacker Mode (en 8) lo tapa si hace falta.
    #[test]
    fn it_stays_under_the_hacker_panel() {
        let mut app = app();
        let world = app.world_mut();
        let z = world
            .query_filtered::<&GlobalZIndex, With<BubbleRoot>>()
            .single(world)
            .unwrap();
        assert_eq!(*z, GlobalZIndex(7));
    }

    fn root(app: &mut App) -> Node {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<BubbleRoot>>()
            .single(world)
            .unwrap()
            .clone()
    }

    fn shown(app: &mut App) -> Display {
        let world = app.world_mut();
        world
            .query_filtered::<&Node, With<BubbleRoot>>()
            .single(world)
            .unwrap()
            .display
    }
}
