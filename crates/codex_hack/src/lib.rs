use bevy::{input::InputSystems, prelude::*};
use codex_core::{Inspectable, Simulation};

pub struct HackPlugin;

impl Plugin for HackPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_readout)
            .add_systems(PreUpdate, toggle_pause.after(InputSystems))
            .add_systems(Update, read_object);
    }
}

#[derive(Component)]
struct Readout;

fn spawn_readout(mut commands: Commands) {
    commands.spawn((
        Readout,
        Text2d::default(),
        TextFont::from_font_size(20.),
        TextLayout::new_with_justify(Justify::Center),
        TextColor(Color::srgb_u8(166, 255, 224)),
        Transform::from_xyz(0., -195., 1.),
    ));
}

fn toggle_pause(keys: Res<ButtonInput<KeyCode>>, mut mode: ResMut<Simulation>) {
    if keys.just_pressed(KeyCode::Tab) {
        *mode = match *mode {
            Simulation::Running => Simulation::Paused,
            Simulation::Paused => Simulation::Running,
        };
    }
}

fn read_object(
    object: Single<Ref<Inspectable>>,
    mode: Res<Simulation>,
    mut label: Single<&mut Text2d, With<Readout>>,
) {
    if !object.is_changed() && !mode.is_changed() {
        return;
    }
    label.0 = match *mode {
        Simulation::Running => format!("{}    [TAB] Inspeccionar", object.id),
        Simulation::Paused => format!(
            "PAUSA  /  {}  /  {}  /  Dureza: {}\n[TAB] Reanudar",
            object.id, object.material, object.hardness
        ),
    };
}
