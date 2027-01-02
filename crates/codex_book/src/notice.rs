//! Aviso breve al desbloquear una entrada: `Codex: nueva entrada [C]`, 2 s en tiempo real.

use bevy::prelude::*;
use codex_hack::{HackFont, HackMode};

use crate::menu::BookMode;
use crate::registry::Unlocked;

pub const NOTICE_SECONDS: f32 = 2.;
pub const NOTICE_TEXT: &str = "Codex: nueva entrada [C]";

#[derive(Resource, Default)]
pub struct Notice {
    pub remaining: f32,
}

#[derive(Component)]
pub(crate) struct NoticeText;

pub(crate) fn spawn_notice(mut commands: Commands, font: Res<HackFont>) {
    commands.spawn((
        NoticeText,
        Text::new(NOTICE_TEXT),
        TextFont::from(font.0.clone()).with_font_size(14.),
        TextColor(Color::srgb_u8(255, 200, 90)),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            bottom: Val::Px(16.),
            left: Val::Px(16.),
            padding: UiRect::axes(Val::Px(8.), Val::Px(4.)),
            ..default()
        },
        BackgroundColor(Color::srgba_u8(3, 10, 8, 230)),
        GlobalZIndex(9),
    ));
}

/// Varias entradas seguidas se funden en un solo aviso que repone el tiempo. Con el Codex abierto
/// no se avisa: la entrada ya se ve en la lista.
pub(crate) fn tick_notice(
    time: Res<Time<Real>>,
    mode: Res<BookMode>,
    hack: Res<HackMode>,
    mut unlocked: MessageReader<Unlocked>,
    mut notice: ResMut<Notice>,
    mut text: Single<&mut Node, With<NoticeText>>,
) {
    if unlocked.read().count() > 0 && *mode == BookMode::Closed {
        notice.remaining = NOTICE_SECONDS;
    } else if notice.remaining > 0. {
        notice.remaining = (notice.remaining - time.delta_secs()).max(0.);
    }
    if *mode == BookMode::Open {
        notice.remaining = 0.;
    }
    let display = if notice.remaining > 0. {
        Display::Flex
    } else {
        Display::None
    };
    if text.display != display {
        text.display = display;
    }
    // Con el Hacker Mode abierto, abajo a la izquierda están las teclas de la consola.
    let (left, right) = match *hack {
        HackMode::Open => (Val::Auto, Val::Px(20.)),
        HackMode::Closed => (Val::Px(16.), Val::Auto),
    };
    if (text.left, text.right) != (left, right) {
        (text.left, text.right) = (left, right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                500,
            )))
            .init_resource::<BookMode>()
            .init_resource::<Notice>()
            .insert_resource(HackFont(Handle::default()))
            .init_resource::<codex_hack::HackMode>()
            .add_message::<Unlocked>()
            .add_systems(Startup, spawn_notice)
            .add_systems(Update, tick_notice);
        app.update();
        app
    }

    fn shown(app: &mut App) -> bool {
        let w = app.world_mut();
        w.query_filtered::<&Node, With<NoticeText>>()
            .single(w)
            .unwrap()
            .display
            == Display::Flex
    }

    fn unlock(app: &mut App) {
        app.world_mut().write_message(Unlocked { id: "x".into() });
    }

    #[test]
    fn an_unlock_shows_the_notice_for_two_seconds() {
        let mut app = app();
        unlock(&mut app);
        app.update();
        assert!(shown(&mut app));
        for _ in 0..3 {
            app.update();
        }
        assert!(shown(&mut app));
        app.update();
        app.update();
        assert!(!shown(&mut app));
    }

    #[test]
    fn two_unlocks_in_a_row_show_one_line_and_restart_the_time() {
        let mut app = app();
        unlock(&mut app);
        app.update();
        app.update();
        app.update();
        unlock(&mut app);
        app.update();
        assert_eq!(app.world().resource::<Notice>().remaining, NOTICE_SECONDS);
        let w = app.world_mut();
        assert_eq!(w.query::<&NoticeText>().iter(w).count(), 1);
    }

    #[test]
    fn no_notice_while_the_codex_is_open() {
        let mut app = app();
        *app.world_mut().resource_mut::<BookMode>() = BookMode::Open;
        unlock(&mut app);
        app.update();
        assert!(!shown(&mut app));
    }

    #[test]
    fn the_notice_leaves_the_keys_free_while_hacking() {
        use codex_hack::HackMode;
        let mut app = app();
        let place = |app: &mut App| {
            let w = app.world_mut();
            let node = w
                .query_filtered::<&Node, With<NoticeText>>()
                .single(w)
                .unwrap();
            (node.left, node.right, node.bottom)
        };
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Open;
        app.update();
        assert_eq!(place(&mut app), (Val::Auto, Val::Px(20.), Val::Px(16.)));
        *app.world_mut().resource_mut::<HackMode>() = HackMode::Closed;
        app.update();
        assert_eq!(place(&mut app), (Val::Px(16.), Val::Auto, Val::Px(16.)));
    }

    #[test]
    fn the_notice_text_is_exact() {
        assert_eq!(NOTICE_TEXT, "Codex: nueva entrada [C]");
        assert_eq!(NOTICE_SECONDS, 2.);
    }
}
