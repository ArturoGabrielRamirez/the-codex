use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};
use codex_core::{Inspectable, Simulation};

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_room)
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

fn drift(time: Res<Time>, mut sparks: Query<&mut Transform, With<Spark>>) {
    for mut spark in &mut sparks {
        spark.translation.y += time.delta_secs() * 32.;
        if spark.translation.y > 125. {
            spark.translation.y -= 220.;
        }
    }
}
