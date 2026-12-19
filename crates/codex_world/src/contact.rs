//! Lo que toca el jugador en la grilla de material: arena bajo los pies y agua alrededor.
//!
//! La grilla es la fuente de verdad ([S1](../../../docs/06-production/s1-simulation-plan.md)); acá
//! solo se la consulta desde la posición del cuerpo. Ver [I-15](../../../docs/07-audit/ideas.md).

use crate::sim_view::SCENE;
use bevy::prelude::*;
use codex_sim::{Cell, Grid};

/// Cuántas celdas de arena se pueden subir caminando sin saltar.
pub const STEP_UP_CELLS: usize = 4;
/// Hasta cuántas celdas por encima de los pies se busca arena para apoyarse (al caer sobre un montículo
/// se entra en él hasta unas pocas celdas antes de notarlo).
pub const LIFT_RANGE_CELLS: usize = 8;
/// Filas de arriba del cuerpo que cuentan como la cabeza, para saber si el jugador puede respirar.
pub const HEAD_ROWS: usize = 6;

/// Qué toca un cuerpo en la grilla en un instante.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Contact {
    /// Cuánto hay que subir al cuerpo, en píxeles del mundo, para que quede sobre la arena.
    pub lift: f32,
    /// Cuántas celdas de arena hay que subir (`lift` en celdas): si pasa de [`STEP_UP_CELLS`] es una pared.
    pub lift_cells: usize,
    /// Hay arena justo bajo los pies: el cuerpo está parado sobre ella.
    pub sand_below: bool,
    /// Distancia, en píxeles del mundo, que hay que bajar al cuerpo para apoyarlo en esa arena.
    pub snap_down: f32,
    /// Fracción del cuerpo cubierta por agua, de 0 a 1.
    pub water: f32,
    /// Hay agua justo bajo los pies: el jugador está sobre la superficie y puede dar una brazada.
    pub water_below: bool,
    /// Celdas de fuego dentro del cuerpo o tocándolo (a una celda de distancia).
    pub fire: usize,
    /// Fracción del cuerpo cubierta por arena, de 0 a 1 (arena que lo envuelve, no la que pisa).
    pub sand: f32,
    /// Fracción de la cabeza (las [`HEAD_ROWS`] filas de arriba) cubierta por agua o arena: el
    /// material que tapa el aire.
    pub head_covered: f32,
}

/// Las columnas `[x0, x1)` y las filas `[top, feet)` que cubre un cuerpo, más el alto de una celda.
fn cells_of(grid: &Grid, center: Vec2, half: Vec2) -> (usize, usize, usize, usize, f32) {
    let (w, h) = (grid.width() as f32, grid.height() as f32);
    let col = |x: f32| ((x + SCENE.x / 2.) / SCENE.x * w).round().clamp(0., w) as usize;
    let row = |y: f32| ((SCENE.y / 2. - y) / SCENE.y * h).round().clamp(0., h) as usize;
    (
        col(center.x - half.x),
        col(center.x + half.x),
        row(center.y + half.y),
        row(center.y - half.y),
        SCENE.y / h,
    )
}

/// Lo que rodea a un objeto sólido: la grilla aparta el material de su caja, así que (a diferencia de
/// [`sample`]) se mide **afuera**, a sus costados y debajo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surroundings {
    /// Fracción de agua en las celdas junto a sus dos costados, de 0 a 1: cuánto está sumergido.
    pub submerged: f32,
    /// Distancia en píxeles desde su base hasta la cima de la arena que tiene debajo, si la hay a
    /// menos de `reach` píxeles.
    pub sand_below: Option<f32>,
}

/// Mide el entorno de un objeto sólido de centro `center` y mitad `half`, mirando hasta `reach`
/// píxeles hacia abajo en busca de arena.
pub fn surroundings(grid: &Grid, center: Vec2, half: Vec2, reach: f32) -> Surroundings {
    let (x0, x1, top, feet, cell_h) = cells_of(grid, center, half);
    let rows = feet.saturating_sub(top);
    let side = |x: usize| grid.count_in(x, top, x + 1, feet, Cell::Water);
    let water = if rows == 0 {
        0
    } else {
        side(x0.saturating_sub(1)) + side(x1)
    };
    let below = ((reach / cell_h).ceil() as usize).max(1) + 1;
    let bottom = center.y - half.y;
    let sand_below = grid
        .first_row_with(x0, x1, feet, feet + below, Cell::Sand)
        .map(|row| (bottom - (SCENE.y / 2. - row as f32 * cell_h)).max(0.));
    Surroundings {
        submerged: if rows == 0 {
            0.
        } else {
            water as f32 / (2 * rows) as f32
        },
        sand_below,
    }
}

/// Mide qué toca un cuerpo de centro `center` y mitad `half`.
pub fn sample(grid: &Grid, center: Vec2, half: Vec2) -> Contact {
    let (x0, x1, top, feet, cell_h) = cells_of(grid, center, half);
    let area = (x1 - x0) * (feet - top);
    let water = if area == 0 {
        0.
    } else {
        grid.count_in(x0, top, x1, feet, Cell::Water) as f32 / area as f32
    };
    let from = feet.saturating_sub(LIFT_RANGE_CELLS).max(top);
    let sand_top = grid.first_row_with(x0, x1, from, feet, Cell::Sand);
    let lift_cells = sand_top.map_or(0, |row| feet - row);
    // Un cuerpo que flota apenas sobre la arena (a menos de una celda) también se apoya en ella.
    let below = grid
        .first_row_with(x0, x1, feet, feet + 1, Cell::Sand)
        .is_some();
    let bottom = center.y - half.y;
    let surface = SCENE.y / 2. - feet as f32 * cell_h;
    Contact {
        lift: lift_cells as f32 * cell_h,
        lift_cells,
        sand_below: lift_cells > 0 || below,
        snap_down: if lift_cells == 0 && below {
            (bottom - surface).max(0.)
        } else {
            0.
        },
        water,
        water_below: grid
            .first_row_with(x0, x1, feet, feet + 1, Cell::Water)
            .is_some(),
        fire: grid.count_in(
            x0.saturating_sub(1),
            top.saturating_sub(1),
            x1 + 1,
            feet + 1,
            Cell::Fire,
        ),
        sand: if area == 0 {
            0.
        } else {
            grid.count_in(x0, top, x1, feet, Cell::Sand) as f32 / area as f32
        },
        head_covered: {
            let head_end = (top + HEAD_ROWS).min(feet);
            let head_area = (x1 - x0) * (head_end - top);
            if head_area == 0 {
                0.
            } else {
                let covered = grid.count_in(x0, top, x1, head_end, Cell::Water)
                    + grid.count_in(x0, top, x1, head_end, Cell::Sand);
                covered as f32 / head_area as f32
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: Vec2 = Vec2::new(18., 33.);

    /// Una grilla de 320×180 (celdas de 3 px) con piso de pared desde la fila 122 (y = -96).
    fn grid() -> Grid {
        let mut grid = Grid::new(320, 180);
        grid.fill_rect(0, 122, 320, 180, Cell::Wall);
        grid
    }

    /// Centro del jugador de pie sobre el piso, en la columna `x` del mundo.
    fn standing(x: f32) -> Vec2 {
        Vec2::new(x, -96. + HALF.y)
    }

    #[test]
    fn standing_on_bare_floor_touches_nothing() {
        let contact = sample(&grid(), standing(0.), HALF);
        assert_eq!(contact, Contact::default());
    }

    #[test]
    fn sand_inside_the_feet_asks_to_lift_the_body_onto_it() {
        let mut grid = grid();
        // Dos celdas de arena (6 px) bajo el jugador, sobre el piso (filas 120 y 121).
        grid.fill_rect(140, 120, 180, 122, Cell::Sand);
        let contact = sample(&grid, standing(0.), HALF);
        assert_eq!(contact.lift_cells, 2);
        assert!((contact.lift - 6.).abs() < 1e-3);
        assert!(contact.sand_below);
        assert!(contact.lift_cells <= STEP_UP_CELLS);
    }

    #[test]
    fn a_tall_wall_of_sand_is_more_than_a_step() {
        let mut grid = grid();
        grid.fill_rect(140, 100, 180, 122, Cell::Sand);
        let contact = sample(&grid, standing(0.), HALF);
        assert!(contact.lift_cells > STEP_UP_CELLS);
    }

    #[test]
    fn sand_just_below_the_feet_supports_without_lifting() {
        let mut grid = grid();
        // La arena llena hasta el piso y el jugador, parado sobre ella (pies en la fila 120).
        grid.fill_rect(100, 120, 220, 122, Cell::Sand);
        let center = Vec2::new(0., -90. + HALF.y);
        let contact = sample(&grid, center, HALF);
        assert_eq!(contact.lift_cells, 0);
        assert!(contact.sand_below);
        assert!(contact.snap_down.abs() < 1e-3);
    }

    #[test]
    fn water_around_the_body_is_counted_by_fraction() {
        let mut grid = grid();
        // Agua hasta la mitad de la altura del cuerpo (22 filas de alto: la mitad, 11).
        grid.fill_rect(100, 111, 220, 122, Cell::Water);
        let contact = sample(&grid, standing(0.), HALF);
        assert!(
            (contact.water - 0.5).abs() < 0.05,
            "fracción: {}",
            contact.water
        );
        assert!(!contact.sand_below);
    }

    #[test]
    fn water_right_under_the_feet_is_detected_even_with_the_body_dry() {
        let mut grid = grid();
        // Agua profunda, desde la altura de los pies hacia abajo (sobre el piso).
        grid.fill_rect(100, 120, 220, 122, Cell::Water);
        let center = Vec2::new(0., -90. + HALF.y);
        let contact = sample(&grid, center, HALF);
        assert_eq!(contact.water, 0.);
        assert!(contact.water_below);
    }

    #[test]
    fn fire_touching_the_body_is_counted_but_fire_far_away_is_not() {
        let mut grid = grid();
        let center = standing(0.);
        grid.fill_rect(200, 100, 203, 103, Cell::Fire);
        assert_eq!(sample(&grid, center, HALF).fire, 0, "lejos");
        // Justo a un lado del cuerpo (la columna 154 es su borde izquierdo): toca.
        grid.fill_rect(153, 110, 154, 112, Cell::Fire);
        assert_eq!(sample(&grid, center, HALF).fire, 2);
    }

    #[test]
    fn sand_covering_the_body_is_measured_as_a_fraction() {
        let mut grid = grid();
        grid.fill_rect(100, 100, 220, 122, Cell::Sand);
        let covered = sample(&grid, standing(0.), HALF);
        assert!(covered.sand > 0.9, "enterrado: {}", covered.sand);
        let bare = sample(&self::grid(), standing(0.), HALF);
        assert_eq!(bare.sand, 0.);
    }

    #[test]
    fn only_material_over_the_head_counts_as_covering_it() {
        let mut grid = grid();
        // Agua hasta el pecho: las filas 111 a 121 (cabeza en 100 a 105).
        grid.fill_rect(100, 111, 220, 122, Cell::Water);
        assert_eq!(sample(&grid, standing(0.), HALF).head_covered, 0.);
        // Agua que llega a la cabeza.
        grid.fill_rect(100, 100, 220, 112, Cell::Water);
        assert!(sample(&grid, standing(0.), HALF).head_covered > 0.99);
        // La arena también tapa el aire.
        let mut sandy = self::grid();
        sandy.fill_rect(100, 100, 220, 106, Cell::Sand);
        assert!(sample(&sandy, standing(0.), HALF).head_covered > 0.99);
    }

    #[test]
    fn sand_above_the_lift_range_is_ignored_for_support() {
        let mut grid = grid();
        // Granos en la cabeza (fila 100, muy arriba de los pies): no sostienen ni suben nada.
        grid.fill_rect(140, 100, 180, 101, Cell::Sand);
        let contact = sample(&grid, standing(0.), HALF);
        assert_eq!(contact.lift_cells, 0);
        assert!(!contact.sand_below);
    }
}
