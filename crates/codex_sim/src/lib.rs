//! Grilla de celdas de la simulación de materiales (S1, [D-038]).
//!
//! Rust puro, sin Bevy: la grilla es la fuente de verdad y el dibujo es solo una vista de ella.
//! Reglas de S1 paso 2: la arena cae y se apila, el agua cae, resbala en diagonal y se desparrama.
//! Son locales y deterministas: la misma grilla y los mismos cuadros dan siempre el mismo resultado.

/// Lo que hay en una celda. Un byte por celda.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Cell {
    #[default]
    Empty = 0,
    /// Sólido fijo: piso, paredes, escenario. No se dibuja: lo dibuja el fondo.
    Wall = 1,
    Sand = 2,
    Water = 3,
}

impl Cell {
    /// Color RGBA de la celda en `(x, y)`.
    ///
    /// Alterna dos tonos según la posición (sin azar) para que las masas de material no se vean planas.
    /// Colores de la paleta de la guía de estilo; los de arena y agua son provisionales.
    pub fn color(self, x: usize, y: usize) -> [u8; 4] {
        let alt = (x * 7 + y * 13).is_multiple_of(5);
        match self {
            Cell::Empty | Cell::Wall => [0, 0, 0, 0],
            Cell::Sand if alt => [0x71, 0x34, 0x35, 0xff],
            Cell::Sand => [0x9d, 0x48, 0x34, 0xff],
            Cell::Water if alt => [0x58, 0x70, 0x86, 0xff],
            Cell::Water => [0x1c, 0x40, 0x4f, 0xff],
        }
    }
}

/// Grilla rectangular de celdas, en un vector plano. La fila 0 es la de arriba.
#[derive(Clone, Debug)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    /// Celdas ocupadas por cuerpos que no son parte de la grilla (jugador, caja): para el material
    /// cuentan como pared. Se vuelven a marcar en cada paso con [`Grid::add_solid`].
    solid: Vec<bool>,
    /// Celdas que ya se movieron en este paso, para que ninguna se mueva dos veces.
    moved: Vec<bool>,
    /// Cuántos pasos se dieron; con la posición decide hacia qué lado se corre cada celda.
    tick: u64,
}

/// Hasta dónde busca el agua un hueco hacia un costado, en celdas.
const WATER_SPREAD: isize = 64;

/// Cuántas celdas puede deslizarse un grano de arena apoyado hacia un hueco, con un paso de 2.
/// Con 2 y la moneda de abajo, la pendiente de un montículo queda cerca de 34°, como la arena real.
const SAND_SLIDE: isize = 2;

/// Decide un lado de forma repetible: depende solo de la posición y del paso.
fn coin(x: usize, y: usize, tick: u64) -> bool {
    let mut v = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ tick.wrapping_mul(0x1656_67B1_9E37_79F9);
    v ^= v >> 29;
    v = v.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    v ^= v >> 32;
    v & 1 == 1
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::Empty; width * height],
            solid: vec![false; width * height],
            moved: vec![false; width * height],
            tick: 0,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Celda en `(x, y)`. Fuera de la grilla, o dentro de un sólido marcado, cuenta como pared, para que nada se escape.
    pub fn get(&self, x: usize, y: usize) -> Cell {
        if x < self.width && y < self.height && !self.solid[y * self.width + x] {
            self.cells[y * self.width + x]
        } else {
            Cell::Wall
        }
    }

    /// Pone una celda. Fuera de la grilla no hace nada.
    pub fn set(&mut self, x: usize, y: usize, cell: Cell) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = cell;
        }
    }

    /// Rellena el rectángulo `[x0, x1) × [y0, y1)`, recortado a la grilla.
    pub fn fill_rect(&mut self, x0: usize, y0: usize, x1: usize, y1: usize, cell: Cell) {
        for y in y0..y1.min(self.height) {
            for x in x0..x1.min(self.width) {
                self.set(x, y, cell);
            }
        }
    }

    /// Celda en `(x, y)` con coordenadas que pueden salirse: fuera cuenta como pared.
    fn at(&self, x: isize, y: isize) -> Cell {
        if x < 0 || y < 0 {
            Cell::Wall
        } else {
            self.get(x as usize, y as usize)
        }
    }

    /// Intercambia dos celdas y marca ambas como ya movidas en este paso.
    fn swap_cells(&mut self, (x, y): (usize, usize), (nx, ny): (isize, isize)) {
        let (a, b) = (y * self.width + x, ny as usize * self.width + nx as usize);
        self.cells.swap(a, b);
        self.moved[a] = true;
        self.moved[b] = true;
    }

    /// La arena cae sobre vacío o agua (es más densa) y, si está apoyada, resbala en diagonal.
    fn step_sand(&mut self, x: usize, y: usize, tick: u64) -> bool {
        let (xi, yi) = (x as isize, y as isize);
        let sinks = |c: Cell| matches!(c, Cell::Empty | Cell::Water);
        let side = if coin(x, y, tick) { 1 } else { -1 };
        for dx in [0, side, -side] {
            if sinks(self.at(xi + dx, yi + 1)) {
                self.swap_cells((x, y), (xi + dx, yi + 1));
                return true;
            }
        }
        // Apoyado en diagonal también: a veces resbala dos celdas hacia un hueco, para que el
        // montículo no quede tan empinado. Solo en la mitad de los pasos, según la moneda.
        if coin(y, x, tick) {
            for dx in [side, -side] {
                let (mid, end) = (xi + dx, xi + dx * SAND_SLIDE);
                if self.at(mid, yi) == Cell::Empty
                    && self.at(end, yi) == Cell::Empty
                    && sinks(self.at(end, yi + 1))
                {
                    self.swap_cells((x, y), (end, yi));
                    return true;
                }
            }
        }
        false
    }

    /// El agua cae; si no puede, resbala en diagonal; si tampoco, se corre hacia un costado.
    fn step_water(&mut self, x: usize, y: usize, tick: u64) -> bool {
        let (xi, yi) = (x as isize, y as isize);
        let side = if coin(x, y, tick) { 1 } else { -1 };
        for dx in [0, side, -side] {
            if self.at(xi + dx, yi + 1) == Cell::Empty {
                self.swap_cells((x, y), (xi + dx, yi + 1));
                return true;
            }
        }
        // Sin caída posible: se corre hacia un hueco (una celda con vacío debajo) que esté a
        // la vista en su fila. Solo si hay hueco: así cada movimiento baja el agua y, cuando
        // no queda ninguno, el agua se aquieta en vez de temblar de un lado a otro.
        for dx in [side, -side] {
            for run in 1..=WATER_SPREAD {
                let (tx, below) = (xi + dx * run, yi + 1);
                if self.at(tx, yi) == Cell::Empty {
                    if self.at(tx, below) == Cell::Empty {
                        self.swap_cells((x, y), (tx, yi));
                        return true;
                    }
                } else if self.at(tx, yi) != Cell::Water || self.at(tx, yi - 1) != Cell::Empty {
                    // Una pared, la arena o una masa de agua más alta le cortan el camino; el agua
                    // a su misma altura (un escalón) no: pasa por encima.
                    break;
                }
            }
        }
        false
    }

    /// Da un paso de simulación. Devuelve cuántas celdas se movieron (0 si todo está quieto).
    ///
    /// Recorre de abajo hacia arriba, y alterna el sentido de cada fila en cada paso para que
    /// el material no tenga un lado preferido.
    pub fn step(&mut self) -> usize {
        self.moved.fill(false);
        let tick = self.tick;
        self.tick += 1;
        let mut moved = 0;
        for y in (0..self.height).rev() {
            for i in 0..self.width {
                let x = if (tick + y as u64).is_multiple_of(2) {
                    i
                } else {
                    self.width - 1 - i
                };
                if self.moved[y * self.width + x] {
                    continue;
                }
                let did = match self.cells[y * self.width + x] {
                    Cell::Sand => self.step_sand(x, y, tick),
                    Cell::Water => self.step_water(x, y, tick),
                    Cell::Empty | Cell::Wall => false,
                };
                moved += did as usize;
            }
        }
        moved
    }

    /// Suelta todos los sólidos marcados con [`Grid::add_solid`].
    pub fn clear_solids(&mut self) {
        self.solid.fill(false);
    }

    /// Marca el rectángulo `[x0, x1) × [y0, y1)` como sólido (recortado a la grilla): el material
    /// ya no entra. Lo que había adentro se desplaza hacia arriba, o a la celda libre más cercana,
    /// para no perderse. Devuelve cuántas celdas se desplazaron.
    pub fn add_solid(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) -> usize {
        let (x1, y1) = (x1.min(self.width), y1.min(self.height));
        for y in y0..y1 {
            for x in x0..x1 {
                self.solid[y * self.width + x] = true;
            }
        }
        let mut displaced = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                let cell = self.cells[y * self.width + x];
                if matches!(cell, Cell::Sand | Cell::Water) {
                    self.cells[y * self.width + x] = Cell::Empty;
                    if let Some(i) = self.free_spot_near(x, y) {
                        self.cells[i] = cell;
                    }
                    displaced += 1;
                }
            }
        }
        displaced
    }

    /// Una celda libre cerca de `(x, y)`: la primera hacia arriba en su columna o, si esa está
    /// llena, la más cercana de toda la grilla.
    fn free_spot_near(&self, x: usize, y: usize) -> Option<usize> {
        let free = |i: usize| self.cells[i] == Cell::Empty && !self.solid[i];
        (0..y)
            .rev()
            .map(|yy| yy * self.width + x)
            .find(|i| free(*i))
            .or_else(|| {
                (0..self.cells.len())
                    .filter(|i| free(*i))
                    .min_by_key(|i| (i % self.width).abs_diff(x) + (i / self.width).abs_diff(y))
            })
    }

    /// Cuántas celdas no están vacías.
    pub fn occupied(&self) -> usize {
        self.cells.iter().filter(|c| **c != Cell::Empty).count()
    }

    /// Escribe la grilla como píxeles RGBA (4 bytes por celda) en `out`.
    ///
    /// # Panics
    /// Si `out` no mide exactamente `width * height * 4` bytes.
    pub fn write_rgba(&self, out: &mut [u8]) {
        assert_eq!(
            out.len(),
            self.cells.len() * 4,
            "tamaño de salida incorrecto"
        );
        for (i, cell) in self.cells.iter().enumerate() {
            let rgba = cell.color(i % self.width, i / self.width);
            out[i * 4..i * 4 + 4].copy_from_slice(&rgba);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_grid_is_empty() {
        let grid = Grid::new(8, 4);
        assert_eq!(grid.cells().len(), 32);
        assert_eq!(grid.occupied(), 0);
    }

    #[test]
    fn set_and_get_round_trip() {
        let mut grid = Grid::new(8, 4);
        grid.set(3, 2, Cell::Water);
        assert_eq!(grid.get(3, 2), Cell::Water);
        assert_eq!(grid.get(2, 3), Cell::Empty);
    }

    #[test]
    fn outside_the_grid_reads_as_wall_and_ignores_writes() {
        let mut grid = Grid::new(8, 4);
        assert_eq!(grid.get(8, 0), Cell::Wall);
        assert_eq!(grid.get(0, 4), Cell::Wall);
        grid.set(99, 99, Cell::Sand);
        assert_eq!(grid.occupied(), 0);
    }

    #[test]
    fn fill_rect_is_clipped_to_the_grid() {
        let mut grid = Grid::new(8, 4);
        grid.fill_rect(6, 2, 20, 20, Cell::Sand);
        assert_eq!(grid.occupied(), 2 * 2);
    }

    #[test]
    fn write_rgba_paints_material_and_leaves_empty_and_walls_transparent() {
        let mut grid = Grid::new(3, 1);
        grid.set(1, 0, Cell::Wall);
        grid.set(2, 0, Cell::Water);
        let mut out = [9u8; 12];
        grid.write_rgba(&mut out);
        assert_eq!(out[3], 0, "una celda vacía es transparente");
        assert_eq!(out[7], 0, "una pared no se dibuja: la dibuja el fondo");
        assert_eq!(out[11], 0xff, "el agua es opaca");
    }

    #[test]
    #[should_panic(expected = "tamaño de salida incorrecto")]
    fn write_rgba_rejects_a_wrong_sized_buffer() {
        Grid::new(2, 2).write_rgba(&mut [0u8; 3]);
    }

    /// Arma una grilla desde un dibujo: `#` pared, `s` arena, `w` agua, `.` vacío.
    fn grid_from(rows: &[&str]) -> Grid {
        let mut grid = Grid::new(rows[0].len(), rows.len());
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                grid.set(
                    x,
                    y,
                    match c {
                        '#' => Cell::Wall,
                        's' => Cell::Sand,
                        'w' => Cell::Water,
                        _ => Cell::Empty,
                    },
                );
            }
        }
        grid
    }

    fn count(grid: &Grid, cell: Cell) -> usize {
        grid.cells().iter().filter(|c| **c == cell).count()
    }

    /// Avanza hasta que 8 pasos seguidos no muevan nada (la arena decide con una moneda).
    fn settle(grid: &mut Grid) {
        let mut quiet = 0;
        for _ in 0..2000 {
            quiet = if grid.step() == 0 { quiet + 1 } else { 0 };
            if quiet >= 8 {
                return;
            }
        }
        panic!("la grilla no se aquietó en 2000 pasos");
    }

    #[test]
    fn sand_falls_to_the_bottom() {
        let mut grid = grid_from(&[".s.", "...", "...", "..."]);
        settle(&mut grid);
        assert_eq!(count(&grid, Cell::Sand), 1);
        assert_eq!(grid.get(1, 3), Cell::Sand);
    }

    #[test]
    fn sand_piles_up_and_every_grain_ends_supported() {
        let mut grid = Grid::new(9, 8);
        for y in 0..3 {
            for x in 3..6 {
                grid.set(x, y, Cell::Sand);
            }
        }
        settle(&mut grid);
        assert_eq!(
            count(&grid, Cell::Sand),
            9,
            "la arena no se crea ni se pierde"
        );
        for y in 0..8 {
            for x in 0..9 {
                if grid.get(x, y) == Cell::Sand {
                    let blocked =
                        |dx: isize| grid.at(x as isize + dx, y as isize + 1) != Cell::Empty;
                    assert!(
                        blocked(0) && blocked(-1) && blocked(1),
                        "el grano de ({x}, {y}) podría seguir cayendo"
                    );
                }
            }
        }
    }

    #[test]
    fn water_spreads_into_a_flat_layer_on_the_floor() {
        let mut grid = grid_from(&["....wwww....", "............", "............"]);
        settle(&mut grid);
        assert_eq!(count(&grid, Cell::Water), 4);
        let bottom = (0..12).filter(|x| grid.get(*x, 2) == Cell::Water).count();
        assert_eq!(bottom, 4, "toda el agua queda en la fila de abajo");
    }

    #[test]
    fn water_that_misses_the_basin_still_settles_and_is_conserved() {
        let mut grid = grid_from(&[
            ".........",
            ".www.....",
            ".www.....",
            "..#...#..",
            "..#...#..",
            "#########",
        ]);
        settle(&mut grid);
        assert_eq!(count(&grid, Cell::Water), 6);
    }

    #[test]
    fn a_block_of_water_levels_out_over_a_wide_floor() {
        let mut grid = Grid::new(40, 12);
        grid.fill_rect(15, 4, 25, 12, Cell::Water);
        settle(&mut grid);
        assert_eq!(count(&grid, Cell::Water), 80);
        let heights: Vec<usize> = (0..40)
            .map(|x| (0..12).filter(|y| grid.get(x, *y) == Cell::Water).count())
            .collect();
        // Todo el piso entra en el alcance del agua (WATER_SPREAD), así que las columnas con agua
        // quedan parejas: difieren como mucho en 1.
        let wet: Vec<usize> = heights.iter().copied().filter(|h| *h > 0).collect();
        let (min, max) = (wet.iter().min().unwrap(), wet.iter().max().unwrap());
        assert!(max - min <= 1, "el agua no quedó pareja: {heights:?}");
    }

    #[test]
    fn water_runs_down_a_sand_slope_to_the_floor() {
        let mut grid = Grid::new(40, 12);
        grid.fill_rect(0, 11, 40, 12, Cell::Wall);
        for dx in 0..6 {
            grid.fill_rect(20 - dx, 5 + dx, 21 + dx, 11, Cell::Sand);
        }
        for x in 18..23 {
            grid.set(x, 3, Cell::Water);
            grid.set(x, 2, Cell::Water);
        }
        settle(&mut grid);
        assert_eq!(count(&grid, Cell::Water), 10);
        for x in 0..40 {
            for y in 0..10 {
                if grid.get(x, y) == Cell::Water {
                    assert_eq!(y, 10, "agua que se quedó sobre la arena en ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn a_big_sand_pile_is_not_steeper_than_a_gentle_slope() {
        let mut grid = Grid::new(120, 40);
        grid.fill_rect(0, 39, 120, 40, Cell::Wall);
        for i in 0..400 {
            grid.set(60 + i % 3, 0, Cell::Sand);
            for _ in 0..2 {
                grid.step();
            }
            if i % 7 == 0 {
                grid.step();
            }
        }
        settle(&mut grid);
        let top = |x: usize| {
            (0..39)
                .find(|y| grid.get(x, *y) == Cell::Sand)
                .unwrap_or(39)
        };
        let height = |x: usize| 39 - top(x);
        let peak = (0..120).map(height).max().unwrap();
        let half_width = (0..120).filter(|x| height(*x) > 0).count() / 2;
        assert!(
            peak * 3 <= half_width * 2 + 3,
            "montículo muy empinado: {peak} de alto y {half_width} de medio ancho"
        );
    }

    #[test]
    fn water_rests_on_a_marked_solid_and_flows_when_it_is_released() {
        let mut grid = grid_from(&[".w.", "...", "...", "..."]);
        grid.add_solid(0, 2, 3, 4);
        settle(&mut grid);
        assert_eq!(grid.get(1, 1), Cell::Water, "queda apoyada sobre el sólido");
        grid.clear_solids();
        settle(&mut grid);
        assert_eq!(grid.get(1, 3), Cell::Water, "al soltarlo, baja");
    }

    #[test]
    fn a_solid_moving_into_material_pushes_it_out_without_losing_any() {
        let mut grid = grid_from(&["......", "......", ".sww..", ".sww..", "######"]);
        let before = (count(&grid, Cell::Sand), count(&grid, Cell::Water));
        let displaced = grid.add_solid(1, 2, 4, 4);
        assert_eq!(displaced, 6);
        for y in 2..4 {
            for x in 1..4 {
                assert_eq!(grid.get(x, y), Cell::Wall, "el sólido ocupa ({x}, {y})");
            }
        }
        assert_eq!(
            (count(&grid, Cell::Sand), count(&grid, Cell::Water)),
            before,
            "no se pierde material"
        );
    }

    #[test]
    fn material_cannot_move_into_a_marked_solid() {
        let mut grid = grid_from(&["s", ".", ".", "#"]);
        grid.add_solid(0, 2, 1, 3);
        settle(&mut grid);
        assert_eq!(grid.get(0, 1), Cell::Sand);
    }

    #[test]
    fn a_basin_below_the_water_ends_full() {
        let mut grid = grid_from(&[
            "...www...",
            "...www...",
            "..#...#..",
            "..#...#..",
            "#########",
        ]);
        settle(&mut grid);
        for y in 2..4 {
            for x in 3..6 {
                assert_eq!(grid.get(x, y), Cell::Water, "falta agua en ({x}, {y})");
            }
        }
    }

    #[test]
    fn sand_sinks_through_water() {
        let mut grid = grid_from(&["s", "w", "w", "."]);
        settle(&mut grid);
        assert_eq!(grid.get(0, 3), Cell::Sand);
        assert_eq!(grid.get(0, 2), Cell::Water);
        assert_eq!(grid.get(0, 1), Cell::Water);
    }

    #[test]
    fn walls_never_move_and_a_settled_grid_reports_no_movement() {
        let mut grid = grid_from(&["s.s", "...", "#.#"]);
        settle(&mut grid);
        assert_eq!(grid.get(0, 2), Cell::Wall);
        assert_eq!(grid.get(2, 2), Cell::Wall);
        assert_eq!(grid.step(), 0);
    }

    #[test]
    fn the_same_start_gives_the_same_result() {
        let start = [
            "..ss..ww..",
            "..ss..ww..",
            "..........",
            "..........",
            "..........",
        ];
        let (mut a, mut b) = (grid_from(&start), grid_from(&start));
        for _ in 0..40 {
            a.step();
            b.step();
            assert_eq!(a.cells(), b.cells());
        }
    }
}
