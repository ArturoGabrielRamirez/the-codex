//! Vista de la grilla de simulación (S1, paso 1): la grilla se dibuja en una sola textura.
//!
//! La grilla (`codex_sim::Grid`) es la fuente de verdad; la textura es solo su dibujo. No hay una
//! entidad por celda: una textura y un sprite, sin importar cuántas celdas haya.

use crate::pour::{collect_requests, pour_requests};
use crate::{Collider, Player, combustion};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};
use codex_core::{
    CollectMaterial, DropInWorld, MaterialCollected, MaterialPoured, Simulation, SpawnMaterial,
};
use codex_sim::{Cell, Grid};

/// Tamaño de la escena en píxeles de pantalla; la grilla se estira para cubrirlo.
pub(crate) const SCENE: Vec2 = Vec2::new(960., 540.);
/// Alto del piso medido desde arriba de la escena, en píxeles de pantalla.
const FLOOR_FROM_TOP: f32 = SCENE.y / 2. - crate::FLOOR_TOP;
/// Lo más que avanza el reloj del juego en un cuadro, en segundos. Si un cuadro tarda más, el juego
/// va en cámara lenta en vez de recuperar de golpe todos los pasos de simulación atrasados: con
/// muchos pasos pesados, recuperarlos hace el cuadro siguiente todavía más lento y los FPS se
/// desploman (K-03). 0,1 s son unos 6 pasos de simulación a 64 por segundo (por debajo de 10 FPS).
const MAX_FRAME_SECS: f32 = 0.1;
/// Profundidad del sprite: delante del fondo y detrás de la caja y el jugador.
const VIEW_Z: f32 = -0.5;

/// La grilla de celdas del mundo.
#[derive(Resource)]
pub struct SimGrid(pub Grid);

/// Si es `true`, la textura se vuelve a subir en cada cuadro aunque la grilla no cambie.
///
/// Sirve para medir el peor caso de S1: cuando todo el mundo se mueve, todo se redibuja.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct RedrawEveryFrame(pub bool);

#[derive(Resource)]
struct SimTexture(Handle<Image>);

/// La neblina del humo: una textura chica, un píxel por bloque de celdas, que se estira sobre la
/// escena con filtro suave para que el humo tape la vista sin mostrar los bloques.
#[derive(Resource)]
struct HazeTexture(Handle<Image>);

/// Lado del bloque de celdas que resume un píxel de la neblina.
const HAZE_BLOCK: usize = 6;
/// Profundidad de la neblina: delante del jugador y la caja, detrás del velo del panel de luz.
const HAZE_Z: f32 = 1.5;

/// Plugin de la vista. `width` y `height` son la resolución de la grilla en celdas.
pub struct SimViewPlugin {
    pub width: usize,
    pub height: usize,
    pub redraw_every_frame: bool,
}

impl Plugin for SimViewPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut()
            .get_resource_or_insert_with(Time::<Virtual>::default)
            .set_max_delta(std::time::Duration::from_secs_f32(MAX_FRAME_SECS));
        // Registrado también por `codex_hack`; `add_message` no duplica nada.
        app.add_message::<SpawnMaterial>()
            .add_message::<CollectMaterial>()
            .add_message::<MaterialCollected>()
            .add_message::<MaterialPoured>()
            .add_message::<DropInWorld>()
            .insert_resource(SimGrid(demo_grid(self.width, self.height)))
            .insert_resource(RedrawEveryFrame(self.redraw_every_frame))
            .add_systems(Startup, spawn_view)
            .add_systems(Update, combustion::wooden_objects_burn)
            .add_systems(
                FixedUpdate,
                (sync_solids, combustion::burn, step_grid)
                    .chain()
                    .run_if(resource_equals(Simulation::Running)),
            )
            .add_systems(
                Update,
                (
                    pour_with_mouse.run_if(resource_equals(Simulation::Running)),
                    pour_requests,
                    crate::stream::fly_drops.run_if(resource_equals(Simulation::Running)),
                    collect_requests,
                    crate::drops::spawn_drops,
                    upload_grid,
                )
                    .chain(),
            );
    }
}

/// Arena y agua puestas a mano, apoyadas en el piso, para ver la grilla (paso 1).
///
/// Las posiciones son fracciones de la escena, así que se ven igual en cualquier resolución.
fn demo_grid(width: usize, height: usize) -> Grid {
    let mut grid = Grid::new(width, height);
    let floor = (FLOOR_FROM_TOP / SCENE.y * height as f32) as usize;
    let col = |screen_x: f32| ((screen_x + SCENE.x / 2.) / SCENE.x * width as f32) as usize;
    let rows = |screen_px: f32| (screen_px / SCENE.y * height as f32) as usize;

    // Montículo de arena a la izquierda: un triángulo de 160 px de ancho y 70 de alto.
    let (center, half, tall) = (col(-200.), col(-120.) - col(-200.), rows(70.));
    for dx in 0..=half {
        let h = tall - tall * dx / half.max(1);
        for side in [center.saturating_sub(dx), center + dx] {
            grid.fill_rect(side, floor.saturating_sub(h), side + 1, floor, Cell::Sand);
        }
    }
    // Charco de agua a la derecha: 240 px de ancho y 36 de alto.
    grid.fill_rect(col(200.), floor - rows(36.), col(440.), floor, Cell::Water);
    grid
}

/// Deja la grilla como al empezar: la demo de arena y agua, sin fuego ni humo.
pub(crate) fn reset_grid(grid: &mut SimGrid) {
    let (w, h) = (grid.0.width(), grid.0.height());
    grid.0 = demo_grid(w, h);
}

fn spawn_view(mut commands: Commands, grid: Res<SimGrid>, mut images: ResMut<Assets<Image>>) {
    let (w, h) = (grid.0.width(), grid.0.height());
    let mut data = vec![0; w * h * 4];
    grid.0.write_rgba(&mut data);
    let mut image = Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    // Sin suavizado: cada celda se ve como un bloque nítido.
    image.sampler = ImageSampler::nearest();
    let handle = images.add(image);
    commands.insert_resource(SimTexture(handle.clone()));
    commands.spawn((
        Sprite {
            image: handle,
            custom_size: Some(SCENE),
            ..default()
        },
        Transform::from_xyz(0., 0., VIEW_Z),
    ));

    let (bw, bh) = grid.0.haze_size(HAZE_BLOCK);
    let mut haze = vec![0; bw * bh * 4];
    grid.0.write_haze(HAZE_BLOCK, &mut haze);
    let mut haze_image = Image::new(
        Extent3d {
            width: bw as u32,
            height: bh as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        haze,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    // Suave a propósito: es una sombra, no un píxel de arte.
    haze_image.sampler = ImageSampler::linear();
    let haze_handle = images.add(haze_image);
    commands.insert_resource(HazeTexture(haze_handle.clone()));
    commands.spawn((
        Sprite {
            image: haze_handle,
            custom_size: Some(SCENE),
            ..default()
        },
        Transform::from_xyz(0., 0., HAZE_Z),
    ));
}

/// Marca en la grilla los cuerpos con `Collider` (piso, pedestal y caja) para que el material no los
/// atraviese. Se rehace en cada tick. El jugador no se marca: no empuja el material, lo pisa y lo
/// atraviesa según lo que toque (ver `contact`).
fn sync_solids(mut sim: ResMut<SimGrid>, bodies: Query<(&Transform, &Collider), Without<Player>>) {
    let grid = &mut sim.bypass_change_detection().0;
    grid.clear_solids();
    let mut displaced = 0;
    for (transform, collider) in &bodies {
        let (x0, y0, x1, y1) = body_cells(grid, transform, collider);
        displaced += grid.add_solid(x0, y0, x1, y1);
    }
    // Lo que se desplazó cambió en pantalla; el resto de los cambios los avisa `step_grid`.
    if displaced > 0 {
        sim.set_changed();
    }
}

/// Las celdas `[x0, x1) × [y0, y1)` que cubre un cuerpo con `Collider`: las que tienen el centro
/// dentro de su caja, medidas sobre la escena de 960 × 540 que la grilla cubre entera.
pub(crate) fn body_cells(
    grid: &Grid,
    transform: &Transform,
    collider: &Collider,
) -> (usize, usize, usize, usize) {
    let (w, h) = (grid.width() as f32, grid.height() as f32);
    let col = |x: f32| ((x + SCENE.x / 2.) / SCENE.x * w).round().clamp(0., w) as usize;
    let row = |y: f32| ((SCENE.y / 2. - y) / SCENE.y * h).round().clamp(0., h) as usize;
    let (center, half) = (transform.translation.truncate(), collider.half);
    (
        col(center.x - half.x),
        row(center.y + half.y),
        col(center.x + half.x),
        row(center.y - half.y),
    )
}

/// Da un paso de simulación por cada tick fijo. Solo marca la grilla como cambiada si algo se movió,
/// así una grilla quieta no vuelve a subir la textura.
fn step_grid(mut grid: ResMut<SimGrid>) {
    if grid.bypass_change_detection().0.step() > 0 {
        grid.set_changed();
    }
}

/// Herramienta de prueba de S1: botón izquierdo del mouse vierte agua, el derecho arena y el del
/// medio, fuego.
fn pour_with_mouse(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    mut grid: ResMut<SimGrid>,
) {
    let Some(buttons) = buttons else { return };
    let cell = if buttons.pressed(MouseButton::Left) {
        Cell::Water
    } else if buttons.pressed(MouseButton::Right) {
        Cell::Sand
    } else if buttons.pressed(MouseButton::Middle) {
        Cell::Fire
    } else {
        return;
    };
    let (Ok(window), Ok((camera, transform))) = (windows.single(), cameras.single()) else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(world) = camera.viewport_to_world_2d(transform, cursor) else {
        return;
    };
    let (w, h) = (grid.0.width(), grid.0.height());
    let cx = ((world.x + SCENE.x / 2.) / SCENE.x * w as f32) as isize;
    let cy = ((SCENE.y / 2. - world.y) / SCENE.y * h as f32) as isize;
    // Pincel de unos 12 px de pantalla de radio.
    let radius = ((12. / SCENE.x * w as f32) as isize).max(1);
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let (x, y) = (cx + dx, cy + dy);
            if dx * dx + dy * dy <= radius * radius
                && x >= 0
                && y >= 0
                && grid.0.get(x as usize, y as usize) == Cell::Empty
            {
                grid.0.set(x as usize, y as usize, cell);
            }
        }
    }
}

/// Pasa la grilla a la textura cuando cambió, o en cada cuadro si se pidió medir el peor caso.
fn upload_grid(
    grid: Res<SimGrid>,
    redraw: Res<RedrawEveryFrame>,
    texture: Option<Res<SimTexture>>,
    haze: Option<Res<HazeTexture>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (Some(texture), Some(haze)) = (texture, haze) else {
        return;
    };
    if !(grid.is_changed() || redraw.0) {
        return;
    }
    if let Some(data) = images
        .get_mut(&texture.0)
        .and_then(|image| image.data.as_mut())
    {
        grid.0.write_rgba(data);
    }
    if let Some(data) = images
        .get_mut(&haze.0)
        .and_then(|image| image.data.as_mut())
    {
        grid.0.write_haze(HAZE_BLOCK, data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(width: usize, height: usize) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Simulation>()
            .add_plugins(SimViewPlugin {
                width,
                height,
                redraw_every_frame: false,
            });
        app.update();
        app
    }

    #[test]
    fn a_very_long_frame_does_not_make_the_game_catch_up_all_at_once() {
        let mut app = app(64, 36);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs(5),
        ));
        app.update();
        app.update();
        let delta = app.world().resource::<Time<Virtual>>().delta_secs();
        assert!(
            delta <= MAX_FRAME_SECS + 1e-4,
            "el reloj avanzó {delta} s en un cuadro"
        );
    }

    #[test]
    fn the_demo_has_sand_and_water_standing_on_the_floor() {
        for (w, h) in [(320, 180), (512, 288)] {
            let grid = demo_grid(w, h);
            let count = |cell| grid.cells().iter().filter(|c| **c == cell).count();
            assert!(count(Cell::Sand) > 0, "{w}x{h}: sin arena");
            assert!(count(Cell::Water) > 0, "{w}x{h}: sin agua");
            let floor = (FLOOR_FROM_TOP / SCENE.y * h as f32) as usize;
            let lowest = (0..w)
                .flat_map(|x| (0..h).map(move |y| (x, y)))
                .filter(|&(x, y)| matches!(grid.get(x, y), Cell::Sand | Cell::Water))
                .map(|(_, y)| y)
                .max()
                .unwrap();
            assert_eq!(
                lowest,
                floor - 1,
                "{w}x{h}: el material no apoya en el piso"
            );
        }
    }

    #[test]
    fn the_view_is_the_grid_texture_plus_the_haze() {
        let mut app = app(64, 36);
        let sprites = app.world_mut().query::<&Sprite>().iter(app.world()).count();
        assert_eq!(sprites, 2, "la grilla y la neblina");
        let images = app.world().resource::<Assets<Image>>();
        let sizes: Vec<_> = images
            .iter()
            .map(|(_, i)| (i.width(), i.height()))
            .collect();
        assert!(sizes.contains(&(64, 36)), "textura de la grilla: {sizes:?}");
        assert!(
            sizes.contains(&(11, 6)),
            "neblina de bloques de 6 celdas: {sizes:?}"
        );
    }

    #[test]
    fn a_change_in_the_grid_reaches_the_texture() {
        let mut app = app(64, 36);
        // En pausa, para que la arena no se mueva antes de mirar la textura.
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        app.world_mut()
            .resource_mut::<SimGrid>()
            .0
            .set(0, 0, Cell::Sand);
        app.update();
        let handle = app.world().resource::<SimTexture>().0.clone();
        let images = app.world().resource::<Assets<Image>>();
        let data = images.get(&handle).unwrap().data.as_ref().unwrap();
        assert_eq!(data[3], 0xff, "la arena es opaca");
    }

    #[test]
    fn bodies_with_a_collider_block_the_material_and_push_it_when_they_move() {
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Simulation>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(100),
            ))
            .add_plugins(SimViewPlugin {
                width: 96,
                height: 54,
                redraw_every_frame: false,
            });
        // Cada celda mide 10 px: un piso de 960 × 100 px debajo del centro de la escena.
        app.world_mut().spawn((
            Transform::from_xyz(0., -170., 0.),
            Collider {
                half: Vec2::new(480., 50.),
            },
        ));
        let body = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0., -100., 0.),
                Collider {
                    half: Vec2::new(480., 20.),
                },
            ))
            .id();
        app.update();
        {
            let mut sim = app.world_mut().resource_mut::<SimGrid>();
            sim.0 = Grid::new(96, 54);
            sim.0.set(48, 0, Cell::Water);
        }
        for _ in 0..80 {
            app.update();
        }
        let grid = &app.world().resource::<SimGrid>().0;
        // El piso empieza en y = -120: fila (270 + 120) / 10 = 39. El cuerpo, de -120 a -80 en la
        // fila 35 a 39, está sobre él: el agua queda encima del cuerpo, fila 34.
        assert_eq!(
            grid.get(48, 34),
            Cell::Water,
            "el agua se apoya en el cuerpo"
        );
        // El cuerpo sube 10 px (una fila) y pasa por donde está el agua: la empuja hacia arriba.
        app.world_mut()
            .get_mut::<Transform>(body)
            .unwrap()
            .translation
            .y = -90.;
        for _ in 0..40 {
            app.update();
        }
        let grid = &app.world().resource::<SimGrid>().0;
        let water = grid.cells().iter().filter(|c| **c == Cell::Water).count();
        assert_eq!(water, 1, "no se pierde agua");
        assert_eq!(
            grid.get(48, 33),
            Cell::Water,
            "queda sobre el cuerpo, ya subido"
        );
    }

    #[test]
    fn the_world_steps_and_a_paused_world_does_not() {
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Simulation>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(100),
            ))
            .add_plugins(SimViewPlugin {
                width: 8,
                height: 8,
                redraw_every_frame: false,
            });
        app.world_mut().resource_mut::<SimGrid>().0 = Grid::new(8, 8);
        app.world_mut()
            .resource_mut::<SimGrid>()
            .0
            .set(3, 0, Cell::Sand);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(app.world().resource::<SimGrid>().0.get(3, 0), Cell::Sand);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Running;
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(app.world().resource::<SimGrid>().0.get(3, 7), Cell::Sand);
    }

    #[test]
    fn smoke_in_the_grid_darkens_the_haze_texture() {
        let mut app = app(64, 36);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        {
            let mut sim = app.world_mut().resource_mut::<SimGrid>();
            sim.0.fill_rect(0, 0, 6, 6, Cell::Smoke);
        }
        app.update();
        let handle = app.world().resource::<HazeTexture>().0.clone();
        let images = app.world().resource::<Assets<Image>>();
        let data = images.get(&handle).unwrap().data.as_ref().unwrap();
        assert!(data[3] > 100, "el bloque con humo se oscurece: {}", data[3]);
        assert_eq!(data[7], 0, "el vecino sin humo sigue claro");
    }
}
