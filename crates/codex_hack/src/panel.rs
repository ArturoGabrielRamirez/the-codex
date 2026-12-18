//! Interfaz del Hacker Mode: una pista con el modo cerrado y un panel con el modo abierto.

use crate::HackMode;
use bevy::prelude::*;

const TEXT: Color = Color::srgb_u8(166, 255, 224);

/// Caja con los datos del objeto; visible solo con el modo abierto.
#[derive(Component)]
pub(crate) struct Panel;

/// Línea de ayuda; visible solo con el modo cerrado.
#[derive(Component)]
pub(crate) struct Hint;

pub(crate) struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ui)
            .add_systems(Update, show_for_mode.run_if(resource_changed::<HackMode>));
    }
}

fn label(text: &str, size: f32) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(TEXT),
    )
}

fn spawn_ui(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(16.),
            width: Val::Percent(100.),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|root| {
            root.spawn((Hint, label("", 20.), Node::default()));
            root.spawn((
                Panel,
                Node {
                    display: Display::None,
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(12.)),
                    row_gap: Val::Px(4.),
                    ..default()
                },
                BackgroundColor(Color::srgba_u8(8, 16, 20, 230)),
            ))
            .with_children(|panel| {
                panel.spawn(label("HACKER MODE", 24.));
                panel.spawn(label("", 20.));
                panel.spawn(label("", 20.));
                panel.spawn(label("", 20.));
                panel.spawn(label("[TAB / ESC] Reanudar", 20.));
            });
        });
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
        app.world_mut().spawn(Inspectable {
            id: "TEST_001",
            material: "Madera",
            hardness: 25,
        });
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
}
