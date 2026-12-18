//! Grilla de celdas de la simulación de materiales (S1, [D-038]).
//!
//! Rust puro, sin Bevy: la grilla es la fuente de verdad y el dibujo es solo una vista de ella.
//! En el paso 1 solo hay datos y color; las reglas de caer y fluir llegan en el paso 2.

/// Lo que hay en una celda. Un byte por celda.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Cell {
    #[default]
    Empty = 0,
    /// Sólido fijo: piso, paredes.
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
            Cell::Empty => [0, 0, 0, 0],
            Cell::Wall => [0x20, 0x34, 0x4a, 0xff],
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
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::Empty; width * height],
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

    /// Celda en `(x, y)`. Fuera de la grilla cuenta como pared, para que nada se escape.
    pub fn get(&self, x: usize, y: usize) -> Cell {
        if x < self.width && y < self.height {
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
    fn write_rgba_paints_each_cell_and_leaves_empty_transparent() {
        let mut grid = Grid::new(2, 1);
        grid.set(1, 0, Cell::Wall);
        let mut out = [9u8; 8];
        grid.write_rgba(&mut out);
        assert_eq!(out[3], 0, "una celda vacía es transparente");
        assert_eq!(out[7], 0xff, "una pared es opaca");
        assert_eq!(&out[4..7], &[0x20, 0x34, 0x4a]);
    }

    #[test]
    #[should_panic(expected = "tamaño de salida incorrecto")]
    fn write_rgba_rejects_a_wrong_sized_buffer() {
        Grid::new(2, 2).write_rgba(&mut [0u8; 3]);
    }
}
