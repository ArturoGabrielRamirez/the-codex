//! Interfaz del Hacker Mode: una pista con el modo cerrado y un panel con el modo abierto.

use crate::HackMode;
use bevy::prelude::*;
use codex_core::Inspectable;

/// Valores y texto principal.
const VALUE: Color = Color::srgb_u8(166, 255, 224);
/// Etiquetas y ayudas, más apagadas que los valores.
const LABEL: Color = Color::srgb_u8(96, 160, 142);
const BORDER: Color = Color::srgb_u8(96, 220, 180);
const TITLE: Color = Color::srgb_u8(214, 130, 255);
const BACKDROP: Color = Color::srgba_u8(8, 16, 20, 240);

/// Caja con los datos del objeto; visible solo con el modo abierto.
#[derive(Component)]
pub(crate) struct Panel;

/// Línea de ayuda; visible solo con el modo cerrado.
#[derive(Component)]
pub(crate) struct Hint;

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

pub(crate) struct PanelPlugin;

impl Plugin for PanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_ui).add_systems(
            Update,
            (show_for_mode.run_if(resource_changed::<HackMode>), fill_ui),
        );
    }
}

fn label(text: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}

fn spawn_ui(mut commands: Commands) {
    commands.spawn((
        Hint,
        label("", 20., VALUE),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(16.),
            bottom: Val::Px(16.),
            padding: UiRect::axes(Val::Px(10.), Val::Px(6.)),
            border: UiRect::all(Val::Px(2.)),
            ..default()
        },
        BackgroundColor(BACKDROP),
        BorderColor::all(BORDER),
    ));
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.),
            right: Val::Px(16.),
            height: Val::Percent(100.),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|root| {
            root.spawn((
                Panel,
                Node {
                    display: Display::None,
                    width: Val::Px(280.),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(12.)),
                    border: UiRect::all(Val::Px(2.)),
                    row_gap: Val::Px(4.),
                    ..default()
                },
                BackgroundColor(BACKDROP),
                BorderColor::all(BORDER),
            ))
            .with_children(|panel| {
                panel.spawn(label("HACKER MODE", 24., TITLE));
                for (field, name) in [
                    (Field::Id, "ID"),
                    (Field::Material, "Material"),
                    (Field::Hardness, "Dureza"),
                ] {
                    panel
                        .spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: Val::Px(12.),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((RowLabel, label(name, 20., LABEL)));
                            row.spawn((
                                field,
                                label("", 20., VALUE),
                                Node {
                                    max_width: Val::Percent(70.),
                                    ..default()
                                },
                            ));
                        });
                }
                panel.spawn(label("[TAB / ESC] Reanudar", 20., LABEL));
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

/// Escribe los textos con los datos del objeto. Solo cuando el objeto o el modo cambian.
fn fill_ui(
    mode: Res<HackMode>,
    object: Query<Ref<Inspectable>>,
    mut hint: Single<&mut Text, (With<Hint>, Without<Field>)>,
    mut fields: Query<(&Field, &mut Text), Without<Hint>>,
) {
    let Ok(object) = object.single() else {
        return;
    };
    if !object.is_changed() && !mode.is_changed() {
        return;
    }
    hint.0 = format!("{}    [TAB] Inspeccionar", object.id);
    for (field, mut text) in &mut fields {
        text.0 = match field {
            Field::Id => object.id.to_string(),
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
            .query::<&mut Inspectable>()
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
    fn no_inspectable_does_not_panic() {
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
    }

    #[test]
    fn panel_is_anchored_to_the_right_with_fixed_width() {
        let mut app = app();
        let world = app.world_mut();
        let (node, parent) = world
            .query_filtered::<(&Node, &ChildOf), With<Panel>>()
            .single(world)
            .unwrap();
        assert_eq!(node.width, Val::Px(280.));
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
        assert_eq!(labels, ["Dureza", "ID", "Material"]);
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
}
