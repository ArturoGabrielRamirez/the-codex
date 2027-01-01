//! El fondo del modo: un tinte violeta y una lluvia tenue de caracteres, detrás de todo lo que
//! hay que leer.

use crate::HackMode;
use crate::code::{Glyphs, PLAIN};
use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Media escena: la cámara es fija.
const HALF: Vec2 = Vec2::new(480., 270.);
/// Entre el fondo de la sala y los materiales.
const TINT_Z: f32 = -0.8;
const RAIN_Z: f32 = -0.7;
const COLUMNS: usize = 40;
/// Caracteres por columna, de la tira de 7×10.
const LETTERS: u32 = 8;
const CELL: UVec2 = UVec2::new(7, 10);
/// Alto de una columna.
const TALL: f32 = (LETTERS * CELL.y) as f32;
/// Lo que se ve de cada letra: no compite con nada.
const RAIN_ALPHA: f32 = 0.12;

/// El tinte violeta.
#[derive(Component)]
struct Backdrop;

/// Una columna de la lluvia, y lo que baja por segundo.
#[derive(Component)]
struct Drop(f32);

/// El tinte y las columnas.
type Ours = Or<(With<Backdrop>, With<Drop>)>;

pub(crate) struct BackdropPlugin;

impl Plugin for BackdropPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (spawn_or_remove, fall).chain());
    }
}

/// Las letras de la columna `n`, una debajo de otra. Salen de su número: no hay azar.
fn column(n: usize, glyphs: &Glyphs) -> Image {
    let data = (0..LETTERS * CELL.y)
        .flat_map(|y| (0..CELL.x).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            let c = char::from(33 + ((n as u32 * 37 + y / CELL.y * 11) % 94) as u8);
            [255, 255, 255, glyphs.mask(c, x, y % CELL.y)]
        })
        .collect();
    let mut image = Image::new(
        Extent3d {
            width: CELL.x,
            height: LETTERS * CELL.y,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

fn spawn_or_remove(
    mut commands: Commands,
    mode: Res<HackMode>,
    all: Query<Entity, Ours>,
    mut images: ResMut<Assets<Image>>,
    mut columns: Local<Vec<Handle<Image>>>,
) {
    let open = *mode == HackMode::Open;
    if !open {
        for entity in &all {
            commands.entity(entity).despawn();
        }
        return;
    }
    if !all.is_empty() {
        return;
    }
    if columns.is_empty() {
        let glyphs = Glyphs::load(CELL);
        *columns = (0..COLUMNS)
            .map(|n| images.add(column(n, &glyphs)))
            .collect();
    }
    commands.spawn((
        Backdrop,
        codex_core::NoCode,
        Sprite::from_color(Color::srgba_u8(18, 8, 40, 140), HALF * 2.),
        Transform::from_xyz(0., 0., TINT_Z),
    ));
    let [r, g, b] = PLAIN;
    for (n, image) in columns.iter().enumerate() {
        let x = -HALF.x + (n as f32 + 0.5) * HALF.x * 2. / COLUMNS as f32;
        // Repartidas en alto y a tres velocidades, para que no bajen en fila.
        let y = -HALF.y + ((n * 173) % 540) as f32;
        let mut sprite = Sprite::from_image(image.clone());
        sprite.color = Color::srgb_u8(r, g, b).with_alpha(RAIN_ALPHA);
        commands.spawn((
            codex_core::NoCode,
            Drop(18. + (n % 3) as f32 * 14.),
            sprite,
            Transform::from_xyz(x, y, RAIN_Z),
        ));
    }
}

/// Con el reloj real: el mundo está en pausa pero la lluvia sigue.
fn fall(time: Res<Time>, mut drops: Query<(&Drop, &mut Transform)>) {
    let span = HALF.y * 2. + TALL * 2.;
    for (drop, mut transform) in &mut drops {
        let y = &mut transform.translation.y;
        *y -= drop.0 * time.delta_secs();
        if *y < -HALF.y - TALL {
            *y += span;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use bevy::time::TimeUpdateStrategy;
    use codex_core::Simulation;
    use std::time::Duration;

    fn opened() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .init_resource::<Assets<Image>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .add_plugins(crate::HackPlugin);
        app.update();
        tap(&mut app, KeyCode::Tab);
        app
    }

    fn places(app: &mut App) -> Vec<Vec3> {
        let world = app.world_mut();
        let mut all: Vec<Vec3> = world
            .query_filtered::<&Transform, With<Drop>>()
            .iter(world)
            .map(|t| t.translation)
            .collect();
        all.sort_by(|a, b| a.x.total_cmp(&b.x));
        all
    }

    fn count<C: Component>(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query_filtered::<(), With<C>>().iter(world).count()
    }

    #[test]
    fn only_with_the_mode_open() {
        let mut app = opened();
        assert_eq!(count::<Backdrop>(&mut app), 1);
        assert_eq!(count::<Drop>(&mut app), COLUMNS);
        tap(&mut app, KeyCode::Escape);
        assert_eq!(count::<Backdrop>(&mut app), 0);
        assert_eq!(count::<Drop>(&mut app), 0);
    }

    #[test]
    fn it_sits_behind_objects_and_materials() {
        let mut app = opened();
        let world = app.world_mut();
        let tint = world
            .query_filtered::<&Transform, With<Backdrop>>()
            .single(world)
            .unwrap()
            .translation
            .z;
        for drop in places(&mut app) {
            // Por delante del fondo de la sala (−1) y por detrás de los materiales (−0,5).
            assert!(-1. < tint && tint < drop.z && drop.z < -0.5);
        }
    }

    #[test]
    fn the_rain_moves_while_paused_and_stays_on_screen() {
        let mut app = opened();
        assert_eq!(*app.world().resource::<Simulation>(), Simulation::Paused);
        let before = places(&mut app);
        app.update();
        let after = places(&mut app);
        assert_ne!(before, after);
        for _ in 0..600 {
            app.update();
        }
        for at in places(&mut app) {
            assert!(at.x.abs() < HALF.x && at.y.abs() <= HALF.y + TALL, "{at}");
        }
    }

    #[test]
    fn reopening_does_not_duplicate_it() {
        let mut app = opened();
        for _ in 0..3 {
            tap(&mut app, KeyCode::Escape);
            tap(&mut app, KeyCode::Tab);
        }
        assert_eq!(count::<Backdrop>(&mut app), 1);
        assert_eq!(count::<Drop>(&mut app), COLUMNS);
    }
}
