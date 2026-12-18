use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};
use codex_core::{Inspectable, Simulation};

mod movement;

pub use movement::{
    Collider, Grounded, JUMP_SPEED, MovementPlugin, PLAYER_HALF, Player, Solid, Velocity,
    WALK_SPEED,
};

/// Alto de la cara superior del piso de la sala, en píxeles del mundo (medido sobre `chamber.png`).
pub const FLOOR_TOP: f32 = -93.;
/// Alto de la cara superior del pedestal central, donde apoya la caja.
pub const PEDESTAL_TOP: f32 = -60.;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MovementPlugin)
            .add_systems(Startup, (spawn_room, spawn_solids))
            .add_systems(Update, drift.run_if(resource_equals(Simulation::Running)));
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
            id: "WOOD_BOX_001",
            material: "Madera",
            hardness: 25,
        },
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

fn drift(time: Res<Time>, mut sparks: Query<&mut Transform, With<Spark>>) {
    for mut spark in &mut sparks {
        spark.translation.y += time.delta_secs() * 32.;
        if spark.translation.y > 125. {
            spark.translation.y -= 220.;
        }
    }
}
