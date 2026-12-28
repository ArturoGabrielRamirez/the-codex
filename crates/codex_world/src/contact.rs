//! Lo que toca el jugador en la grilla de material: arena bajo los pies y agua alrededor.
//! Donde dice arena vale también la ceniza apoyada ([`is_ground`]).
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
/// Hasta qué profundidad de arena sobre la línea de los pies el jugador está en la **superficie** y
/// camina normal, en celdas ([D-168](../../../docs/07-audit/decision-log.md#d-168)).
pub const SURFACE_CELLS: f32 = 2.;
/// La banda de la nariz, en píxeles del mundo sobre los pies: de la base a la punta de la nariz del
/// dibujo (la boca queda justo debajo). Si agua o arena la cubren, falta el aire
/// ([D-167](../../../docs/07-audit/decision-log.md#d-167)). Va con el sprite, no con la caja.
pub const NOSE_BAND: (f32, f32) = (66., 72.);

/// Cuánto lo cubre la arena que tiene alrededor, por la profundidad promedio sobre la línea de los
/// pies ([D-168](../../../docs/07-audit/decision-log.md#d-168)).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Zone {
    /// Hasta [`SURFACE_CELLS`] celdas: camina normal y, quieto, se hunde un poco.
    #[default]
    Surface,
    /// Hasta [`STEP_UP_CELLS`]: pesado, se libera al caminar.
    Heavy,
    /// Más profundo: enterrado, se mueve espeso y sale cavando.
    Buried,
}

/// Qué toca un cuerpo en la grilla en un instante.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Contact {
    /// Altura en el mundo de la cima de la arena más alta que hay bajo el cuerpo (entre unas celdas
    /// dentro de él y una celda bajo los pies): sobre ella se apoya, exacta, sin saltos de a celda.
    pub support: Option<f32>,
    /// Cuántas celdas de arena hay que subir (`lift` en celdas): si pasa de [`STEP_UP_CELLS`] es una pared.
    pub lift_cells: usize,
    /// Hay arena justo bajo los pies: el cuerpo está parado sobre ella.
    pub sand_below: bool,
    /// Profundidad promedio de la arena **continua** sobre la línea de los pies, en celdas, entre las columnas del
    /// cuerpo: un grano suelto casi no cuenta ([D-168](../../../docs/07-audit/decision-log.md#d-168)).
    pub depth: f32,
    /// Suelo, pesado o enterrado según [`Contact::depth`].
    pub zone: Zone,
    /// Fracción del cuerpo cubierta por agua, de 0 a 1.
    pub water: f32,
    /// Hay agua justo bajo los pies: el jugador está sobre la superficie y puede dar una brazada.
    pub water_below: bool,
    /// Celdas de fuego dentro del cuerpo o tocándolo (a una celda de distancia).
    pub fire: usize,
    /// Fracción del cuerpo cubierta por arena, de 0 a 1 (arena que lo envuelve, no la que pisa). Es
    /// lo que apaga a quien arde, así que la ceniza no cuenta: no sofoca el fuego
    /// ([D-200](../../../docs/07-audit/decision-log.md#d-200)).
    pub sand: f32,
    /// Fracción de la banda de la nariz ([`NOSE_BAND`]) cubierta por agua o arena: el material que
    /// tapa el aire.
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

/// Si la celda sostiene, entierra y tapa como la arena: la arena y la **ceniza** apoyada. La ceniza que
/// flota en el agua no cuenta: si sostuviera, un `div` de ceniza sería un puente sobre cualquier
/// estanque ([D-202](../../../docs/07-audit/decision-log.md#d-202)).
fn is_ground(grid: &Grid, x: usize, y: usize) -> bool {
    match grid.get(x, y) {
        Cell::Sand => true,
        Cell::Ash => {
            let under = (y + 1..grid.height())
                .map(|y| grid.get(x, y))
                .find(|&cell| cell != Cell::Ash);
            under != Some(Cell::Water)
        }
        _ => false,
    }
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
    let sand_below = (feet..(feet + below).min(grid.height()))
        .find(|&y| (x0..x1).any(|x| is_ground(grid, x, y)))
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
    // La arena que apoya es la **continua** desde la línea de los pies hacia arriba: un grano suelto
    // que cae por dentro de la caja no es suelo. Si no, la cima "saltaba" a cada grano que pasaba
    // y el cuerpo temblaba arriba y abajo mientras caía arena.
    let height = grid.height();
    let above = |x: usize| {
        (from..feet)
            .rev()
            .take_while(|&y| is_ground(grid, x, y))
            .count()
    };
    let at_feet = |x: usize| feet < height && is_ground(grid, x, feet);
    let lift_cells = (x0..x1).map(above).max().unwrap_or(0);
    // Un cuerpo que flota apenas sobre la arena (a menos de una celda) también se apoya en ella.
    let below = (x0..x1).any(at_feet);
    let support = (x0..x1)
        .filter_map(|x| match above(x) {
            0 if at_feet(x) => Some(feet),
            0 => None,
            run => Some(feet - run),
        })
        .min()
        .map(|row| SCENE.y / 2. - row as f32 * cell_h);
    let columns = x1.saturating_sub(x0);
    let depth = if columns == 0 {
        0.
    } else {
        // Solo cuenta la arena continua hacia arriba desde los pies: los granos sueltos que caen sin
        // haber llegado al cuerpo no lo entierran.
        (x0..x1)
            .map(|x| {
                (from..feet)
                    .rev()
                    .take_while(|&y| is_ground(grid, x, y))
                    .count()
            })
            .sum::<usize>() as f32
            / columns as f32
    };
    let zone = if depth <= SURFACE_CELLS {
        Zone::Surface
    } else if depth <= STEP_UP_CELLS as f32 {
        Zone::Heavy
    } else {
        Zone::Buried
    };
    Contact {
        support,
        lift_cells,
        sand_below: lift_cells > 0 || below,
        depth,
        zone,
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
            let rows = |px: f32| (px / cell_h).round() as usize;
            let (lo, hi) = (
                feet.saturating_sub(rows(NOSE_BAND.1)),
                feet.saturating_sub(rows(NOSE_BAND.0)),
            );
            let band_area = columns * hi.saturating_sub(lo);
            if band_area == 0 {
                0.
            } else {
                let covered = (lo..hi)
                    .flat_map(|y| (x0..x1).map(move |x| (x, y)))
                    .filter(|&(x, y)| grid.get(x, y) == Cell::Water || is_ground(grid, x, y))
                    .count();
                covered as f32 / band_area as f32
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: Vec2 = Vec2::new(18., 43.5);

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
        // La cima de la arena (fila 120, y = -90) es donde se apoya, exacta.
        assert!((contact.support.expect("hay arena") - -90.).abs() < 1e-3);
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
        // Los pies (y = -90) están justo sobre la cima: el apoyo coincide con ellos.
        assert!((contact.support.expect("hay arena") - (center.y - HALF.y)).abs() < 1e-3);
    }

    #[test]
    fn water_around_the_body_is_counted_by_fraction() {
        let mut grid = grid();
        // Agua hasta la mitad de la altura del cuerpo (29 filas de alto: 14 son casi la mitad).
        grid.fill_rect(100, 108, 220, 122, Cell::Water);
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
        grid.fill_rect(100, 93, 220, 122, Cell::Sand);
        let covered = sample(&grid, standing(0.), HALF);
        assert!(covered.sand > 0.9, "enterrado: {}", covered.sand);
        let bare = sample(&self::grid(), standing(0.), HALF);
        assert_eq!(bare.sand, 0.);
    }

    #[test]
    fn ash_holds_buries_and_covers_the_nose_like_sand() {
        for top in [121, 119, 110, 93] {
            let with = |cell| {
                let mut grid = grid();
                grid.fill_rect(100, top, 220, 122, cell);
                sample(&grid, standing(0.), HALF)
            };
            let (ash, sand) = (with(Cell::Ash), with(Cell::Sand));
            assert!(ash.sand_below, "desde la fila {top}");
            // Todo igual salvo `sand`, que apaga el fuego: la ceniza no sofoca (D-200).
            assert_eq!(ash, Contact { sand: 0., ..sand }, "desde la fila {top}");
        }
    }

    #[test]
    fn ash_floating_on_water_neither_holds_nor_covers() {
        let mut grid = grid();
        grid.fill_rect(100, 100, 220, 122, Cell::Water);
        let water = sample(&grid, standing(0.), HALF);
        grid.fill_rect(100, 96, 220, 100, Cell::Ash);
        assert_eq!(sample(&grid, standing(0.), HALF), water);
        // Parado justo encima de la capa: tampoco lo sostiene, ni a un objeto.
        let above = Vec2::new(0., 270. - 96. * 3. + HALF.y);
        let contact = sample(&grid, above, HALF);
        assert!(!contact.sand_below);
        assert_eq!(contact.support, None);
        assert_eq!(surroundings(&grid, above, HALF, 30.).sand_below, None);
    }

    #[test]
    fn an_object_finds_the_top_of_the_ash_below_it() {
        let mut grid = grid();
        grid.fill_rect(100, 118, 220, 122, Cell::Ash);
        let around = surroundings(&grid, Vec2::new(0., -78. + HALF.y), HALF, 30.);
        assert_eq!(around.sand_below, Some(6.));
    }

    #[test]
    fn only_material_over_the_nose_counts_as_covering_the_air() {
        // La banda de la nariz (66 a 72 px sobre los pies) son las filas 98 y 99.
        let mut grid = grid();
        // Agua hasta el pecho: no llega.
        grid.fill_rect(100, 111, 220, 122, Cell::Water);
        assert_eq!(sample(&grid, standing(0.), HALF).head_covered, 0.);
        // Agua hasta el cuello, apenas bajo la nariz (K-02): todavía se respira.
        grid.fill_rect(100, 100, 220, 112, Cell::Water);
        assert_eq!(sample(&grid, standing(0.), HALF).head_covered, 0.);
        // Agua que tapa la mitad de la banda: media cobertura.
        grid.fill_rect(100, 99, 220, 100, Cell::Water);
        let half = sample(&grid, standing(0.), HALF).head_covered;
        assert!((half - 0.5).abs() < 1e-3, "cubierta: {half}");
        // Agua que cubre la nariz entera: se asfixia.
        grid.fill_rect(100, 96, 220, 100, Cell::Water);
        assert!(sample(&grid, standing(0.), HALF).head_covered > 0.99);
        // La arena también tapa el aire.
        let mut sandy = self::grid();
        sandy.fill_rect(100, 96, 220, 102, Cell::Sand);
        assert!(sample(&sandy, standing(0.), HALF).head_covered > 0.99);
    }

    /// Caso 1: arena hasta el pecho alrededor del cuerpo: enterrado.
    #[test]
    fn sand_up_to_the_chest_is_buried() {
        let mut grid = grid();
        grid.fill_rect(100, 100, 220, 122, Cell::Sand);
        let contact = sample(&grid, standing(0.), HALF);
        assert_eq!(contact.zone, Zone::Buried);
        assert!(contact.depth > STEP_UP_CELLS as f32);
    }

    /// Caso 3: un grano a la altura de la nariz tapa aire sin enterrar.
    #[test]
    fn a_single_grain_at_the_nose_covers_air_without_burying() {
        let mut grid = grid();
        grid.fill_rect(160, 98, 161, 100, Cell::Sand);
        let contact = sample(&grid, standing(0.), HALF);
        assert_eq!(contact.zone, Zone::Surface);
        assert!(contact.head_covered > 0. && contact.head_covered < 0.5);
    }

    /// Caso 9: una pendiente que se sube caminando no entierra: hasta 2 celdas es superficie, de 2 a
    /// 4 pesado.
    #[test]
    fn a_step_of_sand_is_surface_up_to_two_cells_and_heavy_up_to_four() {
        let zone = |cells: usize| {
            let mut grid = grid();
            grid.fill_rect(100, 122 - cells, 220, 122, Cell::Sand);
            sample(&grid, standing(0.), HALF).zone
        };
        assert_eq!(zone(1), Zone::Surface);
        assert_eq!(zone(2), Zone::Surface);
        assert_eq!(zone(3), Zone::Heavy);
        assert_eq!(zone(4), Zone::Heavy);
        assert_eq!(zone(5), Zone::Buried);
    }

    /// Caso 10: de pie junto a una pared de arena alta, sin tocarla, no está enterrado.
    /// Bug de B3: arena suelta cayendo sobre el cuerpo (sin llegar a rodearlo) no lo entierra.
    #[test]
    fn loose_grains_falling_over_the_body_do_not_bury_it() {
        let mut grid = grid();
        // Un grano en cada columna del cuerpo, a distintas alturas sobre los pies (filas 114 a 119).
        for (i, x) in (154..166).enumerate() {
            grid.set(x, 114 + i % 6, Cell::Sand);
        }
        let contact = sample(&grid, standing(0.), HALF);
        assert_eq!(contact.zone, Zone::Surface, "profundidad {}", contact.depth);
    }

    #[test]
    fn standing_next_to_a_tall_wall_is_not_buried() {
        let mut grid = grid();
        grid.fill_rect(166, 100, 170, 122, Cell::Sand);
        let contact = sample(&grid, standing(0.), HALF);
        assert_eq!(contact.zone, Zone::Surface);
        assert_eq!(contact.depth, 0.);
    }

    /// El promedio de las columnas no se deja engañar por un grano alto suelto (K-01).
    #[test]
    fn one_tall_column_among_twelve_does_not_change_the_zone() {
        let mut grid = grid();
        grid.fill_rect(160, 114, 161, 122, Cell::Sand);
        let contact = sample(&grid, standing(0.), HALF);
        assert!(contact.depth < 1., "profundidad: {}", contact.depth);
        assert_eq!(contact.zone, Zone::Surface);
        // Pero el apoyo es la cima: se para sobre la columna alta.
        assert!(contact.support.is_some());
    }

    #[test]
    fn sand_above_the_lift_range_is_ignored_for_support() {
        let mut grid = grid();
        // Granos en la cabeza (fila 100, muy arriba de los pies): no sostienen ni suben nada.
        grid.fill_rect(140, 100, 180, 101, Cell::Sand);
        let contact = sample(&grid, standing(0.), HALF);
        assert_eq!(contact.lift_cells, 0);
        assert!(!contact.sand_below);
        assert_eq!(contact.support, None);
    }

    /// Un grano que cae por dentro de la caja, sin tocar la arena de abajo, no es suelo: la cima
    /// saltaba a cada grano y el cuerpo temblaba mientras caía arena.
    #[test]
    fn a_loose_grain_falling_through_the_box_is_not_support() {
        let mut grid = grid();
        let center = standing(0.);
        let (x0, _, _, feet, _) = cells_of(&grid, center, HALF);
        grid.set(x0 + 5, feet - 4, Cell::Sand);
        let contact = sample(&grid, center, HALF);
        assert_eq!(contact.support, None);
        assert_eq!(contact.lift_cells, 0);
        assert!(!contact.sand_below);
    }

    /// La misma altura de arena, pero continua desde los pies, sí es suelo.
    #[test]
    fn sand_connected_to_the_feet_line_is_support() {
        let mut grid = grid();
        let center = standing(0.);
        let (x0, _, _, feet, cell) = cells_of(&grid, center, HALF);
        for row in (feet - 4)..=feet {
            grid.set(x0 + 5, row, Cell::Sand);
        }
        let contact = sample(&grid, center, HALF);
        assert_eq!(contact.lift_cells, 4);
        let top = SCENE.y / 2. - (feet - 4) as f32 * cell;
        assert!((contact.support.unwrap() - top).abs() < 1e-3);
    }
}
