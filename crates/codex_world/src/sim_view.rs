//! Vista de la grilla de simulación (S1, paso 1): la grilla se dibuja en una sola textura.
//!
//! La grilla (`codex_sim::Grid`) es la fuente de verdad; la textura es solo su dibujo. No hay una
//! entidad por celda: una textura y un sprite, sin importar cuántas celdas haya.

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use codex_sim::{Cell, Grid};

/// Tamaño de la escena en píxeles de pantalla; la grilla se estira para cubrirlo.
const SCENE: Vec2 = Vec2::new(960., 540.);
/// Alto del piso medido desde arriba de la escena, en píxeles de pantalla.
const FLOOR_FROM_TOP: f32 = SCENE.y / 2. - crate::FLOOR_TOP;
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

/// Plugin de la vista. `width` y `height` son la resolución de la grilla en celdas.
pub struct SimViewPlugin {
    pub width: usize,
    pub height: usize,
    pub redraw_every_frame: bool,
}

impl Plugin for SimViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SimGrid(demo_grid(self.width, self.height)))
            .insert_resource(RedrawEveryFrame(self.redraw_every_frame))
            .add_systems(Startup, spawn_view)
            .add_systems(Update, upload_grid);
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
}

/// Pasa la grilla a la textura cuando cambió, o en cada cuadro si se pidió medir el peor caso.
fn upload_grid(
    grid: Res<SimGrid>,
    redraw: Res<RedrawEveryFrame>,
    texture: Option<Res<SimTexture>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(texture) = texture else { return };
    if !(grid.is_changed() || redraw.0) {
        return;
    }
    if let Some(data) = images
        .get_mut(&texture.0)
        .and_then(|image| image.data.as_mut())
    {
        grid.0.write_rgba(data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(width: usize, height: usize) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .add_plugins(SimViewPlugin {
                width,
                height,
                redraw_every_frame: false,
            });
        app.update();
        app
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
                .filter(|&(x, y)| grid.get(x, y) != Cell::Empty)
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
    fn the_view_is_one_sprite_with_one_texture_of_the_grid_size() {
        let mut app = app(64, 36);
        let sprites = app.world_mut().query::<&Sprite>().iter(app.world()).count();
        assert_eq!(sprites, 1);
        let images = app.world().resource::<Assets<Image>>();
        let (_, image) = images.iter().next().expect("falta la textura");
        assert_eq!((image.width(), image.height()), (64, 36));
    }

    #[test]
    fn a_change_in_the_grid_reaches_the_texture() {
        let mut app = app(64, 36);
        app.world_mut()
            .resource_mut::<SimGrid>()
            .0
            .set(0, 0, Cell::Wall);
        app.update();
        let handle = app.world().resource::<SimTexture>().0.clone();
        let images = app.world().resource::<Assets<Image>>();
        let data = images.get(&handle).unwrap().data.as_ref().unwrap();
        assert_eq!(&data[..4], &[0x20, 0x34, 0x4a, 0xff]);
    }
}
