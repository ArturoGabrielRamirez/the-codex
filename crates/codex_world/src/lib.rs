use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};
use codex_core::{
    ControlHandled, ControlPressed, HtmlReveal, HtmlSource, Inspectable, Inspected,
    LIGHT_BUTTON_ID, LightPanelState, Listens, Simulation,
};

mod movement;

pub use codex_core::{Collider, Player, Solid};
pub use movement::{Grounded, JUMP_SPEED, MovementPlugin, PLAYER_HALF, Velocity, WALK_SPEED};

/// Alto de la cara superior del piso de la sala, en píxeles del mundo (medido sobre `chamber.png`).
pub const FLOOR_TOP: f32 = -93.;
/// Alto de la cara superior del pedestal central, donde apoya la caja.
pub const PEDESTAL_TOP: f32 = -60.;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MovementPlugin)
            .add_message::<ControlPressed>()
            .add_message::<ControlHandled>()
            .add_systems(Startup, (spawn_room, spawn_solids, spawn_light_panel))
            .add_systems(
                Update,
                (
                    drift.run_if(resource_equals(Simulation::Running)),
                    (press_light_button, reveal_room).chain(),
                ),
            );
    }
}

#[derive(Component)]
struct Spark;

fn spawn_room(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    // Los PNG viajan con el ejecutable, también fuera de la carpeta de Cargo.
    let mut sprite = |bytes: &[u8]| {
        let image = Image::from_buffer(
            bytes,
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::nearest(),
            RenderAssetUsages::default(),
        )
        .expect("PNG de prueba inválido");
        Sprite::from_image(images.add(image))
    };
    let scale = Vec3::splat(3.0);
    commands.spawn((
        sprite(include_bytes!("../assets/chamber.png")),
        Transform::from_xyz(0., 0., -2.).with_scale(scale),
    ));
    commands.spawn((
        Inspectable {
            id: "WOOD_BOX_001".into(),
            material: "Madera",
            hardness: 25,
        },
        // Un `div` con material: es lo que escribiría el jugador para construir una caja igual.
        HtmlSource(r#"<div id="WOOD_BOX_001" data-material="wood"></div>"#.into()),
        Inspected,
        sprite(include_bytes!("../assets/crate.png")),
        Transform::from_xyz(0., -12., 0.).with_scale(scale),
        // 32 px de sprite × 3 de escala = 96 px de lado.
        Solid,
        Collider {
            half: Vec2::splat(48.),
        },
    ));
    for (x, y) in [
        (-310., -62.),
        (-208., 47.),
        (-145., -28.),
        (131., 86.),
        (176., -50.),
        (258., 21.),
    ] {
        commands.spawn((
            Spark,
            Sprite::from_color(Color::srgb_u8(148, 255, 218), Vec2::splat(4.)),
            Transform::from_xyz(x, y, -1.),
        ));
    }
}

/// Cajas invisibles que el jugador no puede atravesar: piso, pedestal y paredes.
///
/// La caja `WOOD_BOX_001` tiene su propio collider, en `spawn_room`.
fn spawn_solids(mut commands: Commands) {
    // El fondo se ve en 960 × 540 centrado en el origen: x de -480 a 480.
    let solids = [
        // Piso: ancho de sobra para que nada se salga por los costados.
        (Vec2::new(0., FLOOR_TOP - 100.), Vec2::new(600., 100.)),
        // Pedestal central, de x ≈ -108 a 114 (medido sobre `chamber.png`).
        (
            Vec2::new(3., (FLOOR_TOP + PEDESTAL_TOP) / 2.),
            Vec2::new(111., (PEDESTAL_TOP - FLOOR_TOP) / 2.),
        ),
        // Paredes en los bordes de la ventana.
        (Vec2::new(-530., 0.), Vec2::new(50., 400.)),
        (Vec2::new(530., 0.), Vec2::new(50., 400.)),
    ];
    for (center, half) in solids {
        commands.spawn((
            Solid,
            Collider { half },
            Transform::from_translation(center.extend(0.)),
        ));
    }
}

/// Velo oscuro sobre la sala: se quita cuando el panel de luz se enciende.
#[derive(Component)]
struct Darkness;

/// Panel de luz de la zona segura. Arte provisional: un rectángulo de color.
fn spawn_light_panel(mut commands: Commands) {
    commands.spawn((
        Inspectable {
            id: "light-panel".into(),
            material: "Circuito",
            hardness: 10,
        },
        // El panel dice qué `id` espera; el `html:` esconde cómo se arma hasta que el jugador lo crea.
        Listens(LIGHT_BUTTON_ID.into()),
        // Muestra `???` hasta que el jugador crea el botón que el panel escucha; entonces se
        // completa y queda así, con la estructura entera de un panel de luz (D-140).
        HtmlSource(r#"<div id="light-panel">???</div>"#.into()),
        HtmlReveal {
            when_button_id: LIGHT_BUTTON_ID,
            then: format!(
                r#"<div id="light-panel"><button id="{LIGHT_BUTTON_ID}"></button></div>"#
            )
            .into(),
        },
        LightPanelState::Off,
        Sprite::from_color(PANEL_OFF, Vec2::new(36., 54.)),
        Transform::from_xyz(-340., FLOOR_TOP + 27., 3.),
    ));
    commands.spawn((
        Darkness,
        Sprite::from_color(Color::srgba(0.01, 0.02, 0.05, 0.82), Vec2::new(960., 540.)),
        Transform::from_xyz(0., 0., 2.),
    ));
}

const PANEL_OFF: Color = Color::srgb(0.16, 0.24, 0.3);
const PANEL_ON: Color = Color::srgb(0.72, 0.89, 0.8);

/// Un control con el id esperado enciende el panel. Cualquier otro id no hace nada.
fn press_light_button(
    mut pressed: MessageReader<ControlPressed>,
    mut handled: MessageWriter<ControlHandled>,
    mut panels: Query<&mut LightPanelState>,
) {
    for control in pressed.read() {
        if control.id != LIGHT_BUTTON_ID {
            continue;
        }
        handled.write(ControlHandled {
            id: control.id.clone(),
        });
        for mut state in &mut panels {
            if *state == LightPanelState::Off {
                *state = LightPanelState::On;
            }
        }
    }
}

/// Al encenderse el panel, la sala oscura se revela.
fn reveal_room(
    mut commands: Commands,
    mut panels: Query<(&LightPanelState, &mut Sprite), Changed<LightPanelState>>,
    darkness: Query<Entity, With<Darkness>>,
) {
    for (state, mut sprite) in &mut panels {
        if *state == LightPanelState::On {
            sprite.color = PANEL_ON;
            for veil in &darkness {
                commands.entity(veil).despawn();
            }
        }
    }
}

fn drift(time: Res<Time>, mut sparks: Query<&mut Transform, With<Spark>>) {
    for mut spark in &mut sparks {
        spark.translation.y += time.delta_secs() * 32.;
        if spark.translation.y > 125. {
            spark.translation.y -= 220.;
        }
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
            .init_resource::<Assets<Image>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_plugins(WorldPlugin);
        app.update();
        app
    }

    fn press(app: &mut App, id: &str) {
        app.world_mut()
            .write_message(ControlPressed { id: id.into() });
        app.update();
    }

    fn state(app: &mut App) -> LightPanelState {
        let world = app.world_mut();
        *world.query::<&LightPanelState>().single(world).unwrap()
    }

    fn is_dark(app: &mut App) -> bool {
        let world = app.world_mut();
        world.query::<&Darkness>().iter(world).count() == 1
    }

    fn handled(app: &mut App) -> Vec<ControlHandled> {
        let mut cursor = app
            .world_mut()
            .resource_mut::<Messages<ControlHandled>>()
            .get_cursor();
        let messages = app.world().resource::<Messages<ControlHandled>>();
        cursor.read(messages).cloned().collect()
    }

    #[test]
    fn handled_is_emitted_for_the_light_button_id() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        assert_eq!(
            handled(&mut app),
            [ControlHandled {
                id: LIGHT_BUTTON_ID.into()
            }]
        );
    }

    #[test]
    fn handled_is_emitted_even_when_already_on() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        press(&mut app, LIGHT_BUTTON_ID);
        assert_eq!(handled(&mut app).len(), 2);
    }

    #[test]
    fn no_handled_for_a_wrong_id() {
        let mut app = app();
        press(&mut app, "lightbtn");
        assert!(handled(&mut app).is_empty());
    }

    #[test]
    fn panel_starts_off_and_the_room_is_dark() {
        let mut app = app();
        assert_eq!(state(&mut app), LightPanelState::Off);
        assert!(is_dark(&mut app));
    }

    #[test]
    fn the_right_id_turns_the_light_on_and_reveals_the_room() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        assert_eq!(state(&mut app), LightPanelState::On);
        assert!(!is_dark(&mut app));
    }

    #[test]
    fn a_wrong_id_does_nothing() {
        let mut app = app();
        press(&mut app, "light-bnt");
        assert_eq!(state(&mut app), LightPanelState::Off);
        assert!(is_dark(&mut app));
    }

    #[test]
    fn a_repeated_press_keeps_it_on_and_a_wrong_id_afterwards_changes_nothing() {
        let mut app = app();
        press(&mut app, LIGHT_BUTTON_ID);
        press(&mut app, LIGHT_BUTTON_ID);
        press(&mut app, "otro");
        assert_eq!(state(&mut app), LightPanelState::On);
        assert!(!is_dark(&mut app));
    }
}
