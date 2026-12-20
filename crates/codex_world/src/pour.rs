//! Derrame de material pedido desde el editor (I-23): un `div` con `data-material` llena de
//! agua o arena las celdas libres de su zona y desde ahí manda la simulación (D-004). También lo
//! inverso: el recipiente en la mano saca gotas de su zona con `CollectMaterial` (D-185).

use crate::sim_view::{SCENE, SimGrid};
use bevy::prelude::*;
use codex_core::{CollectMaterial, MaterialCollected, PourMaterial, SpawnMaterial};
use codex_sim::{Cell, Grid};

/// La celda de la simulación que corresponde a un material que se derrama.
fn cell_of(material: PourMaterial) -> Cell {
    match material {
        PourMaterial::Water => Cell::Water,
        PourMaterial::Sand => Cell::Sand,
    }
}

/// Las celdas `[x0, x1) × [y0, y1)` que cubre la caja de centro `center` y tamaño `size`, en
/// píxeles de mundo sobre la escena de 960 × 540 que la grilla cubre entera.
fn cell_box(grid: &Grid, center: Vec2, size: Vec2) -> (usize, usize, usize, usize) {
    let (w, h) = (grid.width() as f32, grid.height() as f32);
    let col = |x: f32| ((x + SCENE.x / 2.) / SCENE.x * w).round().clamp(0., w) as usize;
    let row = |y: f32| ((SCENE.y / 2. - y) / SCENE.y * h).round().clamp(0., h) as usize;
    let half = size / 2.;
    (
        col(center.x - half.x),
        row(center.y + half.y),
        col(center.x + half.x),
        row(center.y - half.y),
    )
}

/// Llena con `cell` las celdas **libres** de la caja de centro `center` y tamaño `size`
/// (píxeles de mundo). Las ocupadas (pared, arena, agua, fuego…) y las que están dentro de un
/// sólido no se tocan. Devuelve cuántas celdas llenó.
pub(crate) fn pour_cells(grid: &mut Grid, center: Vec2, size: Vec2, cell: Cell) -> usize {
    let (x0, y0, x1, y1) = cell_box(grid, center, size);
    let mut filled = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            if grid.get(x, y) == Cell::Empty && !grid.is_solid(x, y) {
                grid.set(x, y, cell);
                filled += 1;
            }
        }
    }
    filled
}

/// Saca de la caja del recipiente hasta `max_drops` gotas de un material que acepte: el que ya
/// lleva o, si está vacío, el primero que encuentre. `None` si no sacó nada.
pub(crate) fn collect_cells(
    grid: &mut Grid,
    request: &CollectMaterial,
) -> Option<MaterialCollected> {
    let (x0, y0, x1, y1) = cell_box(grid, request.center, request.size);
    let candidates = match request.material {
        Some(material) => vec![material],
        None => vec![PourMaterial::Water, PourMaterial::Sand],
    };
    candidates
        .into_iter()
        .filter(|m| request.kind.accepts(*m))
        .find_map(|material| {
            let taken = grid.take_in(x0, y0, x1, y1, cell_of(material), request.max_drops.into());
            (taken > 0).then_some(MaterialCollected {
                material,
                drops: taken as u16,
            })
        })
}

/// Atiende los `CollectMaterial` del recipiente en la mano y responde con lo que sacó.
pub(crate) fn collect_requests(
    mut requests: MessageReader<CollectMaterial>,
    mut grid: ResMut<SimGrid>,
    mut collected: MessageWriter<MaterialCollected>,
) {
    for request in requests.read() {
        if let Some(got) = collect_cells(&mut grid.0, request) {
            collected.write(got);
        }
    }
}

/// Atiende los `SpawnMaterial` que emite el editor. Corre aunque el mundo esté en pausa: el
/// jugador escribe con el Hacker Mode abierto, y el material empieza a moverse al reanudar.
pub(crate) fn pour_requests(mut requests: MessageReader<SpawnMaterial>, mut grid: ResMut<SimGrid>) {
    for request in requests.read() {
        let cell = cell_of(request.material);
        pour_cells(&mut grid.0, request.center, request.size, cell);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_core::ContainerKind;

    /// Una grilla de 320×180 con piso de pared en las dos últimas filas.
    fn room() -> Grid {
        let mut grid = Grid::new(320, 180);
        grid.fill_rect(0, 178, 320, 180, Cell::Wall);
        grid
    }

    fn count(grid: &Grid, cell: Cell) -> usize {
        grid.cells().iter().filter(|c| **c == cell).count()
    }

    fn request(
        kind: ContainerKind,
        material: Option<PourMaterial>,
        max_drops: u16,
    ) -> CollectMaterial {
        CollectMaterial {
            center: Vec2::new(0., 0.),
            size: Vec2::splat(48.),
            kind,
            material,
            max_drops,
        }
    }

    #[test]
    fn a_jar_in_water_takes_up_to_its_limit() {
        let mut grid = room();
        pour_cells(&mut grid, Vec2::new(0., 0.), Vec2::splat(48.), Cell::Water);
        let got = collect_cells(&mut grid, &request(ContainerKind::Jar, None, 3));
        assert_eq!(
            got,
            Some(MaterialCollected {
                material: PourMaterial::Water,
                drops: 3
            })
        );
        assert_eq!(count(&grid, Cell::Water), 16 * 16 - 3);
    }

    #[test]
    fn a_container_only_takes_what_it_accepts_and_what_it_already_carries() {
        let mut grid = room();
        pour_cells(&mut grid, Vec2::new(0., 0.), Vec2::splat(48.), Cell::Sand);
        assert_eq!(
            collect_cells(&mut grid, &request(ContainerKind::Jar, None, 10)),
            None
        );
        assert_eq!(
            collect_cells(
                &mut grid,
                &request(ContainerKind::Bag, Some(PourMaterial::Water), 10)
            ),
            None
        );
        assert_eq!(count(&grid, Cell::Sand), 16 * 16);
        assert_eq!(
            collect_cells(&mut grid, &request(ContainerKind::Bag, None, 10)),
            Some(MaterialCollected {
                material: PourMaterial::Sand,
                drops: 10
            })
        );
    }

    #[test]
    fn a_48_px_box_fills_16_by_16_cells() {
        let mut grid = room();
        let filled = pour_cells(&mut grid, Vec2::new(0., 0.), Vec2::splat(48.), Cell::Water);
        assert_eq!(filled, 16 * 16);
        assert_eq!(count(&grid, Cell::Water), 16 * 16);
    }

    #[test]
    fn occupied_cells_are_not_overwritten() {
        let mut grid = room();
        // Una pared en medio de la zona: el centro (160, 90) cae en la columna 160, fila 90.
        grid.fill_rect(150, 85, 170, 95, Cell::Wall);
        let walls = count(&grid, Cell::Wall);
        let filled = pour_cells(&mut grid, Vec2::new(0., 0.), Vec2::splat(48.), Cell::Sand);
        assert!(filled < 16 * 16, "{filled}");
        assert_eq!(count(&grid, Cell::Wall), walls);
        assert_eq!(count(&grid, Cell::Sand), filled);
    }

    #[test]
    fn a_box_outside_the_grid_is_clipped_not_a_panic() {
        let mut grid = room();
        let filled = pour_cells(
            &mut grid,
            Vec2::new(5000., 5000.),
            Vec2::splat(48.),
            Cell::Water,
        );
        assert_eq!(filled, 0);
        // Medio afuera por la izquierda: solo entra la mitad.
        let filled = pour_cells(
            &mut grid,
            Vec2::new(-480., 0.),
            Vec2::splat(48.),
            Cell::Water,
        );
        assert_eq!(filled, 8 * 16);
    }

    #[test]
    fn poured_water_in_the_air_falls_and_spreads_and_is_conserved() {
        let mut grid = room();
        let center = Vec2::new(0., 100.);
        let filled = pour_cells(&mut grid, center, Vec2::splat(48.), Cell::Water);
        for _ in 0..400 {
            grid.step();
        }
        assert_eq!(
            count(&grid, Cell::Water),
            filled,
            "el agua no se crea ni se pierde"
        );
        // Cayó: ya no queda nada en las filas donde se derramó (el centro, y = 100, es la fila 40).
        assert_eq!(grid.count_in(144, 32, 176, 48, Cell::Water), 0);
        // Y se esparció por el piso en una capa más ancha que los 16 de la caja.
        let on_floor = (0..320)
            .filter(|&x| grid.get(x, 177) == Cell::Water)
            .count();
        assert!(
            on_floor > 40,
            "una capa mucho más ancha que la caja de 16: {on_floor}"
        );
    }

    #[test]
    fn poured_sand_falls_and_piles_up_without_spreading_like_water() {
        let mut grid = room();
        let filled = pour_cells(&mut grid, Vec2::new(0., 100.), Vec2::splat(48.), Cell::Sand);
        for _ in 0..400 {
            grid.step();
        }
        assert_eq!(count(&grid, Cell::Sand), filled);
        let width = (0..320).filter(|&x| grid.get(x, 177) == Cell::Sand).count();
        let tallest = (0..320)
            .map(|x| (0..178).filter(|&y| grid.get(x, y) == Cell::Sand).count())
            .max()
            .unwrap();
        // Un montón: ancho acotado y alto de varias celdas (el agua queda de 1 o 2 de alto).
        assert!(width < 80, "{width}");
        assert!(tallest >= 6, "{tallest}");
    }

    #[test]
    fn the_system_pours_what_the_editor_asks() {
        let mut app = App::new();
        app.add_message::<SpawnMaterial>()
            .insert_resource(SimGrid(room()))
            .add_systems(Update, pour_requests);
        app.world_mut().write_message(SpawnMaterial {
            center: Vec2::ZERO,
            size: Vec2::splat(48.),
            material: PourMaterial::Water,
        });
        app.update();
        assert_eq!(
            count(&app.world().resource::<SimGrid>().0, Cell::Water),
            16 * 16
        );
        // Un cuadro más sin pedidos no derrama otra vez.
        app.update();
        assert_eq!(
            count(&app.world().resource::<SimGrid>().0, Cell::Water),
            16 * 16
        );
    }
}
