//! Derrame de material pedido desde el editor (I-23): un `div` con `data-material` llena de
//! agua, arena o ceniza las celdas libres de su zona y desde ahí manda la simulación (D-004). También lo
//! inverso: el recipiente en la mano saca gotas de su zona con `CollectMaterial` (D-185).

use crate::sim_view::{SCENE, SimGrid};
use bevy::prelude::*;
use codex_core::{CollectMaterial, MaterialCollected, MaterialPoured, PourMaterial, SpawnMaterial};
use codex_sim::{Cell, Grid};
use std::cmp::Reverse;

/// La celda de la simulación que corresponde a un material que se derrama.
pub(crate) fn cell_of(material: PourMaterial) -> Cell {
    match material {
        PourMaterial::Water => Cell::Water,
        PourMaterial::Sand => Cell::Sand,
        PourMaterial::Ash => Cell::Ash,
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

/// Llena con `cell` hasta `max` celdas **libres** de la caja de centro `center` y tamaño `size`
/// (píxeles de mundo), empezando por la fila de abajo, como se asienta lo que cae. Las ocupadas
/// (pared, arena, agua, fuego…) y las que están dentro de un sólido no se tocan. Devuelve
/// cuántas celdas llenó.
pub(crate) fn pour_cells(
    grid: &mut Grid,
    center: Vec2,
    size: Vec2,
    cell: Cell,
    max: usize,
) -> usize {
    let (x0, y0, x1, y1) = cell_box(grid, center, size);
    let mut filled = 0;
    for y in (y0..y1).rev() {
        for x in x0..x1 {
            if filled == max {
                return filled;
            }
            if grid.get(x, y) == Cell::Empty && !grid.is_solid(x, y) {
                grid.set(x, y, cell);
                filled += 1;
            }
        }
    }
    filled
}

/// Saca de la caja del recipiente hasta `max_drops` gotas de un material que acepte: el que ya
/// lleva o, si está vacío, el que más haya en la caja. `None` si no sacó nada.
pub(crate) fn collect_cells(
    grid: &mut Grid,
    request: &CollectMaterial,
) -> Option<MaterialCollected> {
    let (x0, y0, x1, y1) = cell_box(grid, request.center, request.size);
    let mut candidates = match request.material {
        Some(material) => vec![material],
        None => vec![PourMaterial::Water, PourMaterial::Sand, PourMaterial::Ash],
    };
    // El orden es estable: empatados, gana el primero de la lista.
    candidates.sort_by_key(|m| Reverse(grid.count_in(x0, y0, x1, y1, cell_of(*m))));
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

/// Atiende los `SpawnMaterial` que emite el frente de código y responde con lo que derramó. Corre
/// aunque el mundo esté en pausa: el jugador escribe con el Hacker Mode abierto, y el material
/// empieza a moverse al reanudar.
pub(crate) fn pour_requests(
    mut commands: Commands,
    mut requests: MessageReader<SpawnMaterial>,
    mut grid: ResMut<SimGrid>,
    mut poured: MessageWriter<MaterialPoured>,
) {
    for request in requests.read() {
        let cell = cell_of(request.material);
        if request.velocity != Vec2::ZERO {
            // Volcar: cada gota vuela y termina en la grilla, así que ya están todas derramadas.
            crate::stream::launch(&mut commands, request, cell);
            poured.write(MaterialPoured {
                material: request.material,
                drops: request.max_drops,
                origin: request.origin,
            });
            continue;
        }
        let filled = pour_cells(
            &mut grid.0,
            request.center,
            request.size,
            cell,
            request.max_drops.into(),
        );
        // Responde siempre, aunque no haya entrado nada: quien vuelca espera la respuesta para
        // volver a pedir.
        poured.write(MaterialPoured {
            material: request.material,
            drops: filled as u16,
            origin: request.origin,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_core::{ContainerKind, PourOrigin};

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
        pour_cells(
            &mut grid,
            Vec2::new(0., 0.),
            Vec2::splat(48.),
            Cell::Water,
            256,
        );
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
        pour_cells(
            &mut grid,
            Vec2::new(0., 0.),
            Vec2::splat(48.),
            Cell::Sand,
            256,
        );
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
    fn an_empty_bag_takes_ash_and_a_jar_does_not() {
        let mut grid = room();
        pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Ash, 256);
        assert_eq!(
            collect_cells(&mut grid, &request(ContainerKind::Jar, None, 10)),
            None
        );
        assert_eq!(
            collect_cells(&mut grid, &request(ContainerKind::Bag, None, 10)),
            Some(MaterialCollected {
                material: PourMaterial::Ash,
                drops: 10
            })
        );
        assert_eq!(count(&grid, Cell::Ash), 16 * 16 - 10);
    }

    #[test]
    fn an_empty_bag_takes_the_granular_it_touches_the_most() {
        // La caja de `request` son las columnas 152 a 167 y las filas 82 a 97: 16 × 16.
        for (sand_columns, expected) in [
            (1, PourMaterial::Ash),
            (15, PourMaterial::Sand),
            // Empatados, la arena.
            (8, PourMaterial::Sand),
        ] {
            let mut grid = room();
            grid.fill_rect(152, 82, 168, 98, Cell::Ash);
            grid.fill_rect(152, 82, 152 + sand_columns, 98, Cell::Sand);
            let got = collect_cells(&mut grid, &request(ContainerKind::Bag, None, 10));
            assert_eq!(
                got,
                Some(MaterialCollected {
                    material: expected,
                    drops: 10
                }),
                "{sand_columns} columnas de arena"
            );
        }
        // La que ya lleva arena sigue con arena, aunque toque más ceniza.
        let mut grid = room();
        grid.fill_rect(152, 82, 168, 98, Cell::Ash);
        grid.fill_rect(152, 82, 153, 98, Cell::Sand);
        let sand = request(ContainerKind::Bag, Some(PourMaterial::Sand), 10);
        let got = collect_cells(&mut grid, &sand).expect("junta arena");
        assert_eq!(got.material, PourMaterial::Sand);
    }

    #[test]
    fn a_bag_with_sand_does_not_take_ash() {
        let mut grid = room();
        pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Ash, 256);
        let sand = request(ContainerKind::Bag, Some(PourMaterial::Sand), 10);
        assert_eq!(collect_cells(&mut grid, &sand), None);
        assert_eq!(count(&grid, Cell::Ash), 16 * 16);
    }

    #[test]
    fn pour_cells_stops_at_the_cap_and_fills_from_the_bottom() {
        let mut grid = room();
        let filled = pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Water, 100);
        assert_eq!(filled, 100);
        assert_eq!(count(&grid, Cell::Water), 100);
        // La caja va de la fila 82 a la 97 (el centro, y = 0, es la fila 90): la de abajo se
        // llena entera y la de arriba queda vacía.
        assert_eq!(grid.count_in(152, 97, 168, 98, Cell::Water), 16);
        assert_eq!(grid.count_in(152, 82, 168, 83, Cell::Water), 0);
    }

    #[test]
    fn pour_cells_in_a_half_occupied_box_fills_only_the_free_cells() {
        let mut grid = room();
        pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Sand, 100);
        let filled = pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Water, 256);
        assert_eq!(filled, 256 - 100);
    }

    #[test]
    fn the_system_answers_with_what_it_poured() {
        let mut grid = room();
        pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Sand, 100);
        let mut app = App::new();
        app.add_message::<SpawnMaterial>()
            .add_message::<MaterialPoured>()
            .insert_resource(SimGrid(grid))
            .add_systems(Update, pour_requests);
        app.world_mut().write_message(SpawnMaterial {
            center: Vec2::ZERO,
            size: Vec2::splat(48.),
            material: PourMaterial::Water,
            max_drops: 256,
            origin: PourOrigin::Div,
            velocity: Vec2::ZERO,
        });
        app.update();
        let mut cursor = app
            .world_mut()
            .resource_mut::<Messages<MaterialPoured>>()
            .get_cursor();
        let answers: Vec<MaterialPoured> = cursor
            .read(app.world().resource::<Messages<MaterialPoured>>())
            .copied()
            .collect();
        assert_eq!(
            answers,
            [MaterialPoured {
                material: PourMaterial::Water,
                drops: 156,
                origin: PourOrigin::Div,
            }]
        );
    }

    #[test]
    fn a_48_px_box_fills_16_by_16_cells() {
        let mut grid = room();
        let filled = pour_cells(
            &mut grid,
            Vec2::new(0., 0.),
            Vec2::splat(48.),
            Cell::Water,
            256,
        );
        assert_eq!(filled, 16 * 16);
        assert_eq!(count(&grid, Cell::Water), 16 * 16);
    }

    #[test]
    fn occupied_cells_are_not_overwritten() {
        let mut grid = room();
        // Una pared en medio de la zona: el centro (160, 90) cae en la columna 160, fila 90.
        grid.fill_rect(150, 85, 170, 95, Cell::Wall);
        let walls = count(&grid, Cell::Wall);
        let filled = pour_cells(
            &mut grid,
            Vec2::new(0., 0.),
            Vec2::splat(48.),
            Cell::Sand,
            256,
        );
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
            256,
        );
        assert_eq!(filled, 0);
        // Medio afuera por la izquierda: solo entra la mitad.
        let filled = pour_cells(
            &mut grid,
            Vec2::new(-480., 0.),
            Vec2::splat(48.),
            Cell::Water,
            256,
        );
        assert_eq!(filled, 8 * 16);
    }

    #[test]
    fn poured_water_in_the_air_falls_and_spreads_and_is_conserved() {
        let mut grid = room();
        let center = Vec2::new(0., 100.);
        let filled = pour_cells(&mut grid, center, Vec2::splat(48.), Cell::Water, 256);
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
        let filled = pour_cells(
            &mut grid,
            Vec2::new(0., 100.),
            Vec2::splat(48.),
            Cell::Sand,
            256,
        );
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
            .add_message::<MaterialPoured>()
            .insert_resource(SimGrid(room()))
            .add_systems(Update, pour_requests);
        app.world_mut().write_message(SpawnMaterial {
            center: Vec2::ZERO,
            size: Vec2::splat(48.),
            material: PourMaterial::Water,
            max_drops: 256,
            origin: PourOrigin::Div,
            velocity: Vec2::ZERO,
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
