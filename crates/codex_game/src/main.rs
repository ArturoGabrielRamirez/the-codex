use bevy::prelude::*;
use codex_core::Simulation;
use codex_hack::HackPlugin;
use codex_world::WorldPlugin;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "THE CODEX | S0".into(),
            resolution: (960, 540).into(),
            resizable: false,
            ..default()
        }),
        ..default()
    }));
    mount_scene(&mut app);
    app.run();
}

fn mount_scene(app: &mut App) {
    app.init_resource::<Simulation>()
        .add_plugins((WorldPlugin, HackPlugin))
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use codex_core::Inspectable;
    use std::time::Duration;

    fn scene() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )));
        mount_scene(&mut app);
        app.update();
        app
    }

    fn press_tab(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Tab);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset(KeyCode::Tab);
    }

    fn readout(world: &mut World) -> &str {
        &world.query::<&Text2d>().single(world).unwrap().0
    }

    #[test]
    fn inspection_reads_the_live_object() {
        let mut app = scene();
        assert!(readout(app.world_mut()).contains("WOOD_BOX_001"));
        press_tab(&mut app);
        let world = app.world_mut();
        let mut object = world.query::<&mut Inspectable>().single_mut(world).unwrap();
        assert_eq!(object.id, "WOOD_BOX_001");
        object.hardness = 40;
        app.update();
        let text = readout(app.world_mut());
        assert!(text.contains("Madera") && text.contains("Dureza: 40"));
    }

    #[test]
    fn tab_stops_motion_immediately_then_resumes() {
        fn positions(world: &mut World) -> Vec<Vec3> {
            world
                .query_filtered::<&Transform, With<Sprite>>()
                .iter(world)
                .map(|t| t.translation)
                .collect()
        }
        let mut app = scene();
        let before = positions(app.world_mut());
        press_tab(&mut app);
        assert_eq!(*app.world().resource::<Simulation>(), Simulation::Paused);
        app.update();
        assert_eq!(positions(app.world_mut()), before);
        press_tab(&mut app);
        assert_eq!(*app.world().resource::<Simulation>(), Simulation::Running);
        assert_ne!(positions(app.world_mut()), before);
    }
}
