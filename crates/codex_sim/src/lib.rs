//! Grilla de celdas de la simulación de materiales (S1, [D-038]).
//!
//! Rust puro, sin Bevy: la grilla es la fuente de verdad y el dibujo es solo una vista de ella.
//! Reglas de S1: la arena cae y se apila, el agua cae, resbala en diagonal y se desparrama; el fuego
//! sube, se apaga con agua y se vuelve humo, y el humo sube, se desparrama bajo el techo y se disipa.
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
    /// Llama. Dura pocos pasos (`FIRE_LIFE`) si nada la alimenta; el agua la apaga.
    Fire = 4,
    /// Humo: gas que sube y se disipa (`SMOKE_LIFE`). El agua y la arena lo desplazan al caer.
    Smoke = 5,
    /// Ceniza: lo que deja la madera al arder ([D-182], [D-200]). Granular como la arena, pero de
    /// densidad 0,5: cae por el aire y el humo, se apila en el suelo y **flota en el agua**.
    ///
    /// [D-182]: ../../../docs/07-audit/decision-log.md#d-182
    /// [D-200]: ../../../docs/07-audit/decision-log.md#d-200
    Ash = 6,
}

/// Pasos que dura una celda de fuego sin combustible.
const FIRE_LIFE: u8 = 40;
/// Pasos que dura una celda de humo antes de disiparse.
const SMOKE_LIFE: u8 = 220;
/// Cuánto se multiplica la densidad de humo para sacar la opacidad de la neblina.
const HAZE_GAIN: f32 = 8.;
/// Opacidad máxima de la neblina (de 255): el humo más denso casi tapa la escena, no del todo.
const HAZE_MAX_ALPHA: u8 = 215;

impl Cell {
    /// Vida con la que nace la celda (solo el fuego y el humo se gastan).
    fn base_life(self) -> u8 {
        match self {
            Cell::Fire => FIRE_LIFE,
            Cell::Smoke => SMOKE_LIFE,
            _ => 0,
        }
    }
}

/// El material que cae lo atraviesa: el aire libre y el humo.
fn airy(cell: Cell) -> bool {
    matches!(cell, Cell::Empty | Cell::Smoke)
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
            Cell::Fire => [0xee, 0x9d, 0x53, 0xff],
            Cell::Smoke => [0x3a, 0x4f, 0x63, 0x90],
            // Provisional, a la espera del arte de Arturo (art-pending).
            Cell::Ash if alt => [0x5d, 0x5a, 0x5b, 0xff],
            Cell::Ash => [0x8a, 0x86, 0x84, 0xff],
        }
    }
}

/// Grilla rectangular de celdas, en un vector plano. La fila 0 es la de arriba.
#[derive(Clone, Debug)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    /// Vida que le queda a cada celda de fuego o de humo; en el resto no se usa.
    life: Vec<u8>,
    /// Celdas ocupadas por cuerpos que no son parte de la grilla (jugador, caja): para el material
    /// cuentan como pared. Se vuelven a marcar en cada paso con [`Grid::add_solid`].
    solid: Vec<bool>,
    /// Celdas que ya se movieron en este paso, para que ninguna se mueva dos veces.
    moved: Vec<bool>,
    /// Cuántos pasos se dieron; con la posición decide hacia qué lado se corre cada celda.
    tick: u64,
    /// Bloques de la grilla en horizontal y en vertical.
    chunks: (usize, usize),
    /// Por bloque, cuántos pasos seguidos lleva sin cambios. Un bloque con [`QUIET_STEPS`] pasos
    /// duerme: no se recorre hasta que algo cambie cerca.
    idle: Vec<u8>,
    /// Bloques donde una celda cambió de lugar o de contenido en este paso.
    changed: Vec<bool>,
    /// Bloques con celdas que se gastan solas (fuego y humo) o que se movieron en este paso.
    busy: Vec<bool>,
    /// Los sólidos como estaban en el paso anterior, para despertar los bloques donde cambiaron.
    solid_seen: Vec<bool>,
    /// Si es `false`, nada duerme y se recorre toda la grilla (la prueba de equivalencia y el bench).
    sleeping: bool,
    /// Cuántos bloques se recorrieron en el último paso.
    awake: usize,
}

/// Hasta dónde busca el agua un hueco hacia un costado, en celdas.
const WATER_SPREAD: isize = 64;

/// Lado de un bloque de la grilla, en celdas, para dejar dormir lo que está quieto (ver [`Grid::step`]).
/// Más ancho que alto: el agua busca huecos hasta [`WATER_SPREAD`] celdas hacia un costado.
const CHUNK_W: usize = 32;
const CHUNK_H: usize = 16;
/// Cuántos bloques hacia cada costado se despiertan cuando algo cambia: el agua mira hasta 64 celdas.
const WAKE_X: usize = WATER_SPREAD as usize / CHUNK_W;
/// Cuántos bloques hacia arriba y hacia abajo se despiertan.
const WAKE_Y: usize = 1;
/// Pasos seguidos sin ningún cambio tras los que un bloque se duerme. La arena que reposa en
/// pendiente resbala por una moneda al azar en cada paso: esperar tantos pasos deja la probabilidad
/// de perder un deslizamiento en 1 de cada millón.
const QUIET_STEPS: u8 = 20;

/// Cuántas celdas puede deslizarse un grano de arena apoyado hacia un hueco, con un paso de 2.
/// Con 2 y la moneda de abajo, la pendiente de un montículo queda cerca de 34°, como la arena real.
const SAND_SLIDE: isize = 2;

/// Número repetible que depende solo de la posición y del paso.
fn hash(x: usize, y: usize, tick: u64) -> u64 {
    let mut v = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ tick.wrapping_mul(0x1656_67B1_9E37_79F9);
    v ^= v >> 29;
    v = v.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    v ^ (v >> 32)
}

/// Decide un lado de forma repetible: depende solo de la posición y del paso.
fn coin(x: usize, y: usize, tick: u64) -> bool {
    hash(x, y, tick) & 1 == 1
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::Empty; width * height],
            life: vec![0; width * height],
            solid: vec![false; width * height],
            moved: vec![false; width * height],
            tick: 0,
            chunks: (width.div_ceil(CHUNK_W), height.div_ceil(CHUNK_H)),
            idle: vec![0; width.div_ceil(CHUNK_W) * height.div_ceil(CHUNK_H)],
            changed: vec![false; width.div_ceil(CHUNK_W) * height.div_ceil(CHUNK_H)],
            busy: vec![false; width.div_ceil(CHUNK_W) * height.div_ceil(CHUNK_H)],
            solid_seen: vec![false; width * height],
            sleeping: true,
            awake: 0,
        }
    }

    /// Activa o desactiva el sueño de los bloques quietos. Desactivado se recorre toda la grilla en
    /// cada paso: sirve para comparar y para medir el costo sin la optimización.
    pub fn set_sleeping(&mut self, sleeping: bool) {
        self.sleeping = sleeping;
        self.idle.fill(0);
    }

    /// Cuántos bloques se recorrieron en el último paso, y cuántos hay en total.
    pub fn awake_chunks(&self) -> (usize, usize) {
        (self.awake, self.idle.len())
    }

    /// Marca que la celda `(x, y)` cambió, para despertar su bloque y los de alrededor.
    fn touch(&mut self, x: usize, y: usize) {
        self.changed[y / CHUNK_H * self.chunks.0 + x / CHUNK_W] = true;
    }

    fn touch_index(&mut self, i: usize) {
        self.touch(i % self.width, i / self.width);
    }

    /// Despierta los bloques que rodean al `(cx, cy)`, él incluido.
    fn wake_around(&mut self, cx: usize, cy: usize) {
        let (ncx, ncy) = self.chunks;
        for y in cy.saturating_sub(WAKE_Y)..=(cy + WAKE_Y).min(ncy - 1) {
            for x in cx.saturating_sub(WAKE_X)..=(cx + WAKE_X).min(ncx - 1) {
                self.idle[y * ncx + x] = 0;
            }
        }
    }

    /// Marca como cambiados los bloques donde los sólidos no son los del paso anterior.
    fn see_solids(&mut self) {
        let (w, ncx) = (self.width, self.chunks.0);
        for y in 0..self.height {
            for cx in 0..ncx {
                let (a, b) = (y * w + cx * CHUNK_W, y * w + ((cx + 1) * CHUNK_W).min(w));
                if self.solid[a..b] != self.solid_seen[a..b] {
                    self.changed[y / CHUNK_H * ncx + cx] = true;
                    let (src, dst) = (&self.solid[a..b], &mut self.solid_seen[a..b]);
                    dst.copy_from_slice(src);
                }
            }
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
            self.life[y * self.width + x] = cell.base_life();
            self.touch(x, y);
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
        self.life.swap(a, b);
        self.moved[a] = true;
        self.moved[b] = true;
        self.touch_index(a);
        self.touch_index(b);
    }

    /// La arena cae sobre vacío o agua (es más densa) y, si está apoyada, resbala en diagonal.
    fn step_sand(&mut self, x: usize, y: usize, tick: u64) -> bool {
        let (xi, yi) = (x as isize, y as isize);
        let sinks = |c: Cell| airy(c) || c == Cell::Water;
        let side = if coin(x, y, tick) { 1 } else { -1 };
        for dx in [0, side, -side] {
            let below = self.at(xi + dx, yi + 1);
            if below == Cell::Fire {
                // La arena sofoca el fuego ([materials-matrix]): ocupa su lugar y deja un poco de humo.
                let (here, there) = (
                    y * self.width + x,
                    (yi + 1) as usize * self.width + (xi + dx) as usize,
                );
                self.cells[there] = Cell::Sand;
                self.life[there] = 0;
                self.cells[here] = Cell::Smoke;
                self.life[here] = SMOKE_LIFE / 3;
                self.moved[here] = true;
                self.moved[there] = true;
                self.touch_index(here);
                self.touch_index(there);
                return true;
            }
            if sinks(below) {
                self.swap_cells((x, y), (xi + dx, yi + 1));
                return true;
            }
        }
        // Apoyado en diagonal también: a veces resbala dos celdas hacia un hueco, para que el
        // montículo no quede tan empinado. Solo en la mitad de los pasos, según la moneda.
        if coin(y, x, tick) {
            for dx in [side, -side] {
                let (mid, end) = (xi + dx, xi + dx * SAND_SLIDE);
                if airy(self.at(mid, yi)) && airy(self.at(end, yi)) && sinks(self.at(end, yi + 1)) {
                    self.swap_cells((x, y), (end, yi));
                    return true;
                }
            }
        }
        false
    }

    /// La ceniza cae por el aire y el humo y se apila; no se hunde en el agua: **sube** a flote, porque
    /// pesa la mitad ([D-182]). No sofoca el fuego como la arena (queda como idea hasta probarla,
    /// [D-200]) y se queda donde cae: no se desliza de más.
    ///
    /// [D-182]: ../../../docs/07-audit/decision-log.md#d-182
    /// [D-200]: ../../../docs/07-audit/decision-log.md#d-200
    fn step_ash(&mut self, x: usize, y: usize, tick: u64) -> bool {
        let (xi, yi) = (x as isize, y as isize);
        if self.at(xi, yi - 1) == Cell::Water {
            self.swap_cells((x, y), (xi, yi - 1));
            return true;
        }
        let side = if coin(x, y, tick) { 1 } else { -1 };
        for dx in [0, side, -side] {
            if airy(self.at(xi + dx, yi + 1)) {
                self.swap_cells((x, y), (xi + dx, yi + 1));
                return true;
            }
        }
        false
    }

    /// El agua cae; si no puede, resbala en diagonal; si tampoco, se corre hacia un costado.
    fn step_water(&mut self, x: usize, y: usize, tick: u64) -> bool {
        let (xi, yi) = (x as isize, y as isize);
        let side = if coin(x, y, tick) { 1 } else { -1 };
        for dx in [0, side, -side] {
            if airy(self.at(xi + dx, yi + 1)) {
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
                if airy(self.at(tx, yi)) {
                    if airy(self.at(tx, below)) {
                        self.swap_cells((x, y), (tx, yi));
                        return true;
                    }
                } else if self.at(tx, yi) != Cell::Water || !airy(self.at(tx, yi - 1)) {
                    // Una pared, la arena o una masa de agua más alta le cortan el camino; el agua
                    // a su misma altura (un escalón) no: pasa por encima.
                    break;
                }
            }
        }
        false
    }

    /// Una de las cuatro celdas vecinas de `(x, y)`.
    fn touches(&self, x: usize, y: usize, cell: Cell) -> bool {
        let (xi, yi) = (x as isize, y as isize);
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .any(|(dx, dy)| self.at(xi + dx, yi + dy) == cell)
    }

    /// El fuego se apaga al tocar agua, se gasta con los pasos y sube parpadeando.
    fn step_fire(&mut self, x: usize, y: usize, tick: u64) -> bool {
        let i = y * self.width + x;
        // El agua lo apaga, y la arena que lo cubre por arriba lo sofoca.
        if self.touches(x, y, Cell::Water) || self.at(x as isize, y as isize - 1) == Cell::Sand {
            self.cells[i] = Cell::Smoke;
            self.life[i] = SMOKE_LIFE / 3;
            self.touch(x, y);
            return true;
        }
        if self.life[i] <= 1 {
            self.touch(x, y);
            let smoke = coin(x, y, tick);
            self.cells[i] = if smoke { Cell::Smoke } else { Cell::Empty };
            self.life[i] = if smoke { SMOKE_LIFE / 2 } else { 0 };
            return true;
        }
        self.life[i] -= 1;
        let (xi, yi) = (x as isize, y as isize);
        let side = if coin(y, x, tick) { 1 } else { -1 };
        if coin(x, y, tick) {
            for dx in [0, side] {
                if self.at(xi + dx, yi - 1) == Cell::Empty {
                    self.swap_cells((x, y), (xi + dx, yi - 1));
                    return true;
                }
            }
        }
        // De vez en cuando suelta una voluta de humo por encima.
        if self.at(xi, yi - 1) == Cell::Empty && coin(x + 3, y + 5, tick) && coin(y + 1, x, tick) {
            self.set(x, y - 1, Cell::Smoke);
        }
        true
    }

    /// El humo sube; si el techo se lo impide, se desparrama de costado; al final se disipa.
    fn step_smoke(&mut self, x: usize, y: usize, tick: u64) -> bool {
        let i = y * self.width + x;
        if self.life[i] <= 1 {
            self.cells[i] = Cell::Empty;
            self.life[i] = 0;
            self.touch(x, y);
            return true;
        }
        self.life[i] -= 1;
        let (xi, yi) = (x as isize, y as isize);
        let side = if coin(x, y, tick) { 1 } else { -1 };
        for (dx, dy) in [(0, -1), (side, -1), (-side, -1)] {
            if self.at(xi + dx, yi + dy) == Cell::Empty {
                self.swap_cells((x, y), (xi + dx, yi + dy));
                return true;
            }
        }
        if coin(y, x, tick) && self.at(xi + side, yi) == Cell::Empty {
            self.swap_cells((x, y), (xi + side, yi));
            return true;
        }
        true
    }

    /// Da un paso de simulación. Devuelve cuántas celdas cambiaron o se movieron (0 si todo está quieto;
    /// con fuego o humo en la grilla nunca es 0, porque se gastan con el tiempo).
    ///
    /// Recorre de abajo hacia arriba, y alterna el sentido de cada fila en cada paso para que
    /// el material no tenga un lado preferido.
    pub fn step(&mut self) -> usize {
        self.see_solids();
        // Lo que se cambió desde afuera (verter material, mover un sólido) despierta su zona ya.
        for cy in 0..self.chunks.1 {
            for cx in 0..self.chunks.0 {
                if std::mem::take(&mut self.changed[cy * self.chunks.0 + cx]) {
                    self.wake_around(cx, cy);
                }
            }
        }
        self.moved.fill(false);
        let tick = self.tick;
        self.tick += 1;
        let (ncx, ncy) = self.chunks;
        self.awake = if self.sleeping {
            self.idle.iter().filter(|n| **n < QUIET_STEPS).count()
        } else {
            self.idle.len()
        };
        let mut moved = 0;
        for y in (0..self.height).rev() {
            let forward = (tick + y as u64).is_multiple_of(2);
            let row = y / CHUNK_H * ncx;
            // Los bloques se recorren en el mismo sentido que las celdas de la fila: el orden es el
            // de siempre, solo se salta lo que duerme.
            for k in 0..ncx {
                let cx = if forward { k } else { ncx - 1 - k };
                if self.sleeping && self.idle[row + cx] >= QUIET_STEPS {
                    continue;
                }
                let (from, to) = (cx * CHUNK_W, ((cx + 1) * CHUNK_W).min(self.width));
                for i in 0..to - from {
                    let x = if forward { from + i } else { to - 1 - i };
                    if self.moved[y * self.width + x] {
                        continue;
                    }
                    let did = match self.cells[y * self.width + x] {
                        Cell::Sand => self.step_sand(x, y, tick),
                        Cell::Ash => self.step_ash(x, y, tick),
                        Cell::Water => self.step_water(x, y, tick),
                        Cell::Fire => self.step_fire(x, y, tick),
                        Cell::Smoke => self.step_smoke(x, y, tick),
                        Cell::Empty | Cell::Wall => false,
                    };
                    if did {
                        self.busy[row + cx] = true;
                        moved += 1;
                    }
                }
            }
        }
        // Los bloques con cambios despiertan a los de alrededor (el agua mira lejos hacia un costado);
        // los que se gastan solos (fuego, humo) se quedan despiertos; el resto va quedándose quieto.
        for cy in 0..ncy {
            for cx in 0..ncx {
                let c = cy * ncx + cx;
                if std::mem::take(&mut self.changed[c]) {
                    self.wake_around(cx, cy);
                    self.busy[c] = false;
                } else if std::mem::take(&mut self.busy[c]) {
                    self.idle[c] = 0;
                } else {
                    self.idle[c] = self.idle[c].saturating_add(1).min(QUIET_STEPS);
                }
            }
        }
        moved
    }

    /// Si la celda `(x, y)` está marcada como sólida (fuera de la grilla, no).
    pub fn is_solid(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height && self.solid[y * self.width + x]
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
                if matches!(cell, Cell::Sand | Cell::Ash | Cell::Water) {
                    self.cells[y * self.width + x] = Cell::Empty;
                    self.touch(x, y);
                    if let Some(i) = self.free_spot_near(x, y) {
                        self.cells[i] = cell;
                        self.touch_index(i);
                    }
                    displaced += 1;
                } else if matches!(cell, Cell::Fire | Cell::Smoke) {
                    // Los gases y la llama no se acumulan dentro de un cuerpo: se pierden.
                    self.cells[y * self.width + x] = Cell::Empty;
                    self.life[y * self.width + x] = 0;
                    self.touch(x, y);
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

    /// Cuántas celdas de tipo `cell` hay dentro del rectángulo `[x0, x1) × [y0, y1)` (recortado a la
    /// grilla). Sirve para saber cuánto de un cuerpo está sumergido en agua.
    pub fn count_in(&self, x0: usize, y0: usize, x1: usize, y1: usize, cell: Cell) -> usize {
        let (x1, y1) = (x1.min(self.width), y1.min(self.height));
        (y0..y1)
            .flat_map(|y| (x0..x1).map(move |x| (x, y)))
            .filter(|&(x, y)| self.get(x, y) == cell)
            .count()
    }

    /// Saca hasta `max` celdas de tipo `cell` del rectángulo `[x0, x1) × [y0, y1)` (recortado a la
    /// grilla), empezando por las filas de arriba para que el nivel baje desde la superficie. Lo que
    /// está debajo de un sólido marcado no se toca. Devuelve cuántas sacó. Sirve para juntar agua o
    /// arena con un recipiente.
    pub fn take_in(
        &mut self,
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
        cell: Cell,
        max: usize,
    ) -> usize {
        let (x1, y1) = (x1.min(self.width), y1.min(self.height));
        let mut taken = 0;
        for y in y0..y1 {
            for x in x0..x1 {
                if taken == max {
                    return taken;
                }
                if self.get(x, y) == cell {
                    self.set(x, y, Cell::Empty);
                    taken += 1;
                }
            }
        }
        taken
    }

    /// La fila más alta (la de menor `y`) de `[y0, y1)` donde alguna columna de `[x0, x1)` tiene
    /// una celda de tipo `cell`. Sirve para hallar la superficie de la arena bajo un cuerpo.
    pub fn first_row_with(
        &self,
        x0: usize,
        x1: usize,
        y0: usize,
        y1: usize,
        cell: Cell,
    ) -> Option<usize> {
        let (x1, y1) = (x1.min(self.width), y1.min(self.height));
        (y0..y1).find(|&y| (x0..x1).any(|x| self.get(x, y) == cell))
    }

    /// Cuántas celdas de tipo `cell` rodean al rectángulo `[x0, x1) × [y0, y1)`, a una celda de
    /// distancia. Sirve para saber qué toca a un cuerpo: si lo moja el agua, si lo calienta el fuego.
    pub fn count_around(&self, x0: usize, y0: usize, x1: usize, y1: usize, cell: Cell) -> usize {
        self.ring(x0, y0, x1, y1)
            .filter(|&(x, y)| self.get(x, y) == cell)
            .count()
    }

    /// Cuántas celdas de la grilla rodean al rectángulo (las de [`Grid::count_around`], dentro
    /// de la grilla).
    pub fn around_len(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> usize {
        self.ring(x0, y0, x1, y1).count()
    }

    /// Lo que deja un objeto que se consumió del todo ([D-200]): en el rectángulo `[x0, x1) × [y0, y1)`
    /// que ocupaba, una de cada cien celdas libres se vuelve **ceniza** si le toca por debajo de
    /// `ash_percent`, **humo** si le toca por debajo de `ash_percent + smoke_percent`, y el resto
    /// **se disuelve**. Mira las celdas crudas, aunque la caja esté marcada como sólida (la del cuerpo que se acaba de consumir). Reparte según la posición y el paso, así que es repetible. Solo pisa aire y
    /// humo: nunca lo que ya hay (agua, arena, sólidos). Devuelve `(ceniza, humo)` puestos.
    ///
    /// [D-200]: ../../../docs/07-audit/decision-log.md
    pub fn crumble(
        &mut self,
        (x0, y0, x1, y1): (usize, usize, usize, usize),
        ash_percent: u64,
        smoke_percent: u64,
    ) -> (usize, usize) {
        let tick = self.tick;
        let (mut ash, mut smoke) = (0, 0);
        for y in y0..y1.min(self.height) {
            for x in x0..x1.min(self.width) {
                // Se mira la celda cruda y no `get`: el cuerpo que se consumió todavía marca su caja
                // como sólida en este paso, y `get` la tomaría por pared.
                if !airy(self.cells[y * self.width + x]) {
                    continue;
                }
                let roll = hash(x, y, tick) % 100;
                if roll < ash_percent {
                    self.set(x, y, Cell::Ash);
                    ash += 1;
                } else if roll < ash_percent + smoke_percent {
                    self.set(x, y, Cell::Smoke);
                    smoke += 1;
                }
            }
        }
        (ash, smoke)
    }

    /// Pone `cell` en algunas de las celdas libres que rodean al rectángulo (una de cada `one_in`,
    /// según la posición y el paso: repetible). Sirve para que un cuerpo en llamas suelte fuego.
    /// Con `top_only`, solo sobre el borde de arriba. Devuelve cuántas puso.
    pub fn spawn_around(
        &mut self,
        (x0, y0, x1, y1): (usize, usize, usize, usize),
        cell: Cell,
        one_in: u64,
        top_only: bool,
    ) -> usize {
        let tick = self.tick;
        let spots: Vec<_> = self
            .ring(x0, y0, x1, y1)
            .filter(|&(x, y)| (!top_only || y + 1 == y0) && airy(self.get(x, y)))
            .filter(|&(x, y)| hash(x, y, tick).is_multiple_of(one_in))
            .collect();
        for &(x, y) in &spots {
            self.set(x, y, cell);
        }
        spots.len()
    }

    /// Las celdas de la grilla a una celda de distancia del rectángulo, sin las esquinas.
    fn ring(
        &self,
        x0: usize,
        y0: usize,
        x1: usize,
        y1: usize,
    ) -> impl Iterator<Item = (usize, usize)> + use<> {
        let mut out = Vec::new();
        for x in x0..x1 {
            if y0 > 0 {
                out.push((x, y0 - 1));
            }
            out.push((x, y1));
        }
        for y in y0..y1 {
            if x0 > 0 {
                out.push((x0 - 1, y));
            }
            out.push((x1, y));
        }
        let (w, h) = (self.width, self.height);
        out.into_iter().filter(move |&(x, y)| x < w && y < h)
    }

    /// Tamaño, en bloques de `block × block` celdas, de la imagen de neblina de [`Grid::write_haze`].
    pub fn haze_size(&self, block: usize) -> (usize, usize) {
        (self.width.div_ceil(block), self.height.div_ceil(block))
    }

    /// Escribe la neblina del humo: un píxel RGBA por bloque de `block × block` celdas. El color
    /// es el de la sombra de la escena y la opacidad crece con la densidad de humo del bloque
    /// (su fracción de celdas de humo): un bloque sin humo es transparente y uno muy cargado
    /// llega a `HAZE_MAX_ALPHA`. Así el humo tapa la vista según cuánto haya.
    ///
    /// # Panics
    /// Si `out` no mide `4` bytes por bloque (ver [`Grid::haze_size`]).
    pub fn write_haze(&self, block: usize, out: &mut [u8]) {
        let (bw, bh) = self.haze_size(block);
        assert_eq!(out.len(), bw * bh * 4, "tamaño de salida incorrecto");
        let mut smoke = vec![0u32; bw * bh];
        for (i, cell) in self.cells.iter().enumerate() {
            if *cell == Cell::Smoke {
                smoke[(i / self.width / block) * bw + (i % self.width) / block] += 1;
            }
        }
        for by in 0..bh {
            for bx in 0..bw {
                let cells_in_block = (block.min(self.width - bx * block)
                    * block.min(self.height - by * block))
                    as f32;
                let density = smoke[by * bw + bx] as f32 / cells_in_block;
                let alpha = (density * HAZE_GAIN).min(1.) * HAZE_MAX_ALPHA as f32;
                let o = (by * bw + bx) * 4;
                out[o..o + 4].copy_from_slice(&[0x0b, 0x12, 0x23, alpha as u8]);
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
            let rgba = match cell {
                // La llama se apaga de amarillo a naranja oscuro; el humo se vuelve más transparente.
                Cell::Fire => match self.life[i] {
                    26.. => [0xff, 0xcd, 0x80, 0xff],
                    13..=25 => [0xee, 0x9d, 0x53, 0xff],
                    _ => [0xc6, 0x70, 0x3b, 0xff],
                },
                Cell::Smoke => {
                    let alpha = 30 + (self.life[i] as u16 * 130 / SMOKE_LIFE as u16) as u8;
                    [0x3a, 0x4f, 0x63, alpha]
                }
                _ => cell.color(i % self.width, i / self.width),
            };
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
    fn take_in_removes_from_the_top_rows_first_up_to_the_limit() {
        let mut grid = Grid::new(8, 8);
        grid.fill_rect(0, 4, 8, 8, Cell::Water);
        assert_eq!(grid.take_in(0, 0, 8, 8, Cell::Water, 10), 10);
        // La fila de arriba (4) quedó vacía entera y la siguiente perdió dos.
        assert_eq!(grid.count_in(0, 4, 8, 5, Cell::Water), 0);
        assert_eq!(grid.count_in(0, 5, 8, 6, Cell::Water), 6);
        assert_eq!(grid.count_in(0, 6, 8, 8, Cell::Water), 16);
    }

    #[test]
    fn take_in_only_takes_that_cell_inside_the_box() {
        let mut grid = Grid::new(8, 4);
        grid.fill_rect(0, 2, 8, 4, Cell::Sand);
        grid.set(1, 1, Cell::Water);
        assert_eq!(grid.take_in(0, 0, 4, 4, Cell::Sand, 100), 8);
        assert_eq!(grid.get(1, 1), Cell::Water);
        assert_eq!(grid.count_in(4, 0, 8, 4, Cell::Sand), 8);
        assert_eq!(grid.take_in(0, 0, 20, 20, Cell::Fire, 5), 0);
    }

    #[test]
    fn take_in_does_not_reach_under_a_solid() {
        let mut grid = Grid::new(8, 4);
        grid.fill_rect(0, 0, 8, 4, Cell::Water);
        grid.add_solid(0, 0, 4, 4);
        assert_eq!(grid.take_in(0, 0, 8, 4, Cell::Water, 100), 16);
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

    /// Arma una grilla desde un dibujo: `#` pared, `s` arena, `a` ceniza, `w` agua, `f` fuego, `m` humo, `.` vacío.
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
                        'f' => Cell::Fire,
                        'm' => Cell::Smoke,
                        'a' => Cell::Ash,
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

    fn run(grid: &mut Grid, steps: usize) {
        for _ in 0..steps {
            grid.step();
        }
    }

    #[test]
    fn fire_without_fuel_burns_out_and_leaves_some_smoke() {
        let mut grid = grid_from(&["...", "...", "...", ".f.", "###"]);
        run(&mut grid, usize::from(FIRE_LIFE) + 10);
        assert_eq!(count(&grid, Cell::Fire), 0, "la llama se apagó sola");
    }

    #[test]
    fn water_puts_out_fire_and_is_not_used_up() {
        let mut grid = grid_from(&["...", ".fw", "###"]);
        grid.step();
        assert_eq!(count(&grid, Cell::Fire), 0);
        assert_eq!(count(&grid, Cell::Water), 1);
    }

    #[test]
    fn smoke_rises_to_the_ceiling_and_spreads_along_it() {
        let mut grid = Grid::new(9, 6);
        grid.set(4, 5, Cell::Smoke);
        run(&mut grid, 40);
        assert_eq!(
            count(&grid, Cell::Smoke),
            1,
            "sigue ahí: todavía no se disipó"
        );
        let (x, y) = (0..9)
            .flat_map(|x| (0..6).map(move |y| (x, y)))
            .find(|&(x, y)| grid.get(x, y) == Cell::Smoke)
            .unwrap();
        assert_eq!(y, 0, "el humo llegó al techo, en ({x}, {y})");
    }

    #[test]
    fn smoke_dissipates_after_a_while() {
        let mut grid = Grid::new(9, 6);
        grid.set(4, 5, Cell::Smoke);
        run(&mut grid, usize::from(SMOKE_LIFE) + 5);
        assert_eq!(count(&grid, Cell::Smoke), 0);
    }

    #[test]
    fn water_falls_through_smoke_without_losing_either() {
        let mut grid = grid_from(&["w", "m", "#"]);
        run(&mut grid, 2);
        assert_eq!(grid.get(0, 1), Cell::Water);
        assert_eq!(count(&grid, Cell::Smoke), 1);
    }

    #[test]
    fn a_body_sees_what_touches_it_and_can_light_its_surroundings() {
        let mut grid = grid_from(&["......", ".w....", "......", "......"]);
        // Cuerpo de 2×2 en las filas 1 y 2 de las columnas 2 y 3.
        assert_eq!(grid.count_around(2, 1, 4, 3, Cell::Water), 1);
        let lit = grid.spawn_around((2, 1, 4, 3), Cell::Fire, 1, false);
        assert_eq!(
            lit, 7,
            "las 8 celdas de alrededor (sin esquinas), menos la del agua"
        );
        assert_eq!(grid.count_around(2, 1, 4, 3, Cell::Fire), 7);
        assert_eq!(grid.spawn_around((2, 1, 4, 3), Cell::Fire, 1, true), 0);
    }

    #[test]
    fn a_solid_clears_the_flames_and_smoke_inside_it() {
        let mut grid = grid_from(&["fm.", "...", "###"]);
        grid.add_solid(0, 0, 2, 1);
        assert_eq!(count(&grid, Cell::Fire) + count(&grid, Cell::Smoke), 0);
    }

    #[test]
    fn a_fresh_flame_is_drawn_bright_and_smoke_is_translucent() {
        let mut grid = Grid::new(2, 1);
        grid.set(0, 0, Cell::Fire);
        grid.set(1, 0, Cell::Smoke);
        let mut out = [0u8; 8];
        grid.write_rgba(&mut out);
        assert_eq!(&out[..4], &[0xff, 0xcd, 0x80, 0xff]);
        assert!(out[7] > 0 && out[7] < 0xff);
    }

    #[test]
    fn sand_falling_on_fire_smothers_it() {
        let mut grid = grid_from(&["s", "f", "#"]);
        grid.step();
        assert_eq!(count(&grid, Cell::Fire), 0);
        assert_eq!(count(&grid, Cell::Sand), 1);
        assert_eq!(
            grid.get(0, 1),
            Cell::Sand,
            "la arena ocupa el lugar del fuego"
        );
    }

    #[test]
    fn a_flame_covered_by_sand_goes_out() {
        let mut grid = grid_from(&["#s#", "#f#", "###"]);
        grid.step();
        assert_eq!(count(&grid, Cell::Fire), 0);
    }

    #[test]
    fn haze_is_clear_without_smoke_and_grows_with_the_smoke_in_each_block() {
        let mut grid = Grid::new(16, 8);
        let (bw, bh) = grid.haze_size(8);
        assert_eq!((bw, bh), (2, 1));
        let mut out = vec![9u8; bw * bh * 4];
        grid.write_haze(8, &mut out);
        assert_eq!((out[3], out[7]), (0, 0), "sin humo, transparente");
        // Un poco de humo a la izquierda, una masa a la derecha.
        for x in 0..2 {
            grid.set(x, 0, Cell::Smoke);
        }
        grid.fill_rect(8, 0, 16, 8, Cell::Smoke);
        grid.write_haze(8, &mut out);
        assert!(
            out[3] > 0 && out[3] < out[7],
            "más humo, más opaco: {} < {}",
            out[3],
            out[7]
        );
        assert_eq!(out[7], HAZE_MAX_ALPHA, "la masa llega al tope");
    }

    #[test]
    fn haze_covers_partial_blocks_at_the_edges() {
        let grid = Grid::new(10, 5);
        assert_eq!(grid.haze_size(4), (3, 2));
        let mut out = vec![0u8; 3 * 2 * 4];
        grid.write_haze(4, &mut out);
    }

    #[test]
    fn counting_and_finding_inside_a_rectangle() {
        let mut grid = Grid::new(10, 10);
        grid.fill_rect(2, 6, 5, 10, Cell::Sand);
        grid.set(8, 3, Cell::Water);
        assert_eq!(grid.count_in(0, 0, 10, 10, Cell::Sand), 12);
        assert_eq!(
            grid.count_in(0, 0, 20, 20, Cell::Water),
            1,
            "recorta a la grilla"
        );
        assert_eq!(grid.first_row_with(0, 10, 0, 10, Cell::Sand), Some(6));
        assert_eq!(grid.first_row_with(5, 10, 0, 10, Cell::Sand), None);
        assert_eq!(grid.first_row_with(0, 10, 7, 10, Cell::Sand), Some(7));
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

    /// Piso y material de una sala de prueba grande: 160 × 64 celdas, piso en las dos últimas filas.
    fn room() -> Grid {
        let mut g = Grid::new(160, 64);
        g.fill_rect(0, 62, 160, 64, Cell::Wall);
        g
    }

    fn mountain(g: &mut Grid) {
        for x in 0..160 {
            let t = (x as f32 / 160. * std::f32::consts::PI).sin();
            let high = (62. * (0.2 + 0.6 * t)) as usize;
            g.fill_rect(x, 62 - high, x + 1, 62, Cell::Sand);
        }
    }

    #[test]
    fn a_settled_world_falls_asleep_and_costs_nothing() {
        let mut g = room();
        mountain(&mut g);
        g.fill_rect(0, 50, 20, 62, Cell::Water);
        for _ in 0..600 {
            g.step();
        }
        assert_eq!(g.step(), 0, "todo quieto");
        assert_eq!(g.awake_chunks().0, 0, "ningún bloque despierto");
        assert!(g.awake_chunks().1 > 0);
    }

    #[test]
    fn sleeping_gives_the_same_result_as_stepping_everything() {
        // Una avalancha de arena, un chorro de agua y el vertido de más material a mitad de camino.
        let build = |sleeping: bool| {
            let mut g = room();
            g.set_sleeping(sleeping);
            g.fill_rect(10, 10, 70, 30, Cell::Sand);
            g.fill_rect(90, 20, 150, 40, Cell::Water);
            g
        };
        let (mut a, mut b) = (build(true), build(false));
        for step in 0..900 {
            if step == 300 {
                for g in [&mut a, &mut b] {
                    g.fill_rect(70, 0, 90, 8, Cell::Sand);
                }
            }
            a.step();
            b.step();
            if a.cells() != b.cells() {
                let diff = a
                    .cells()
                    .iter()
                    .zip(b.cells())
                    .filter(|(x, y)| x != y)
                    .count();
                // Un bloque dormido reacciona un paso más tarde a un cambio de su vecino: se tolera
                // una diferencia mínima, nunca de masa.
                assert!(diff <= 40, "paso {step}: {diff} celdas distintas");
            }
            assert_eq!(
                a.occupied(),
                b.occupied(),
                "la masa se conserva (paso {step})"
            );
        }
        let mismatch = a
            .cells()
            .iter()
            .zip(b.cells())
            .filter(|(x, y)| x != y)
            .count();
        assert!(mismatch <= 40, "al final difieren {mismatch} celdas");
    }

    #[test]
    fn a_change_wakes_the_sleeping_world_around_it() {
        let mut g = room();
        mountain(&mut g);
        for _ in 0..600 {
            g.step();
        }
        assert_eq!(g.awake_chunks().0, 0);
        // Arena nueva en el aire, sobre un bloque dormido: cae y se apila.
        let (x, before) = (80, g.count_in(0, 0, 160, 64, Cell::Sand));
        g.set(x, 2, Cell::Sand);
        for _ in 0..200 {
            g.step();
        }
        assert_eq!(g.count_in(0, 0, 160, 64, Cell::Sand), before + 1);
        assert_eq!(g.get(x, 2), Cell::Empty, "el grano cayó");
    }

    #[test]
    fn resting_water_wakes_up_when_a_trench_opens_far_away_in_its_row() {
        // Una fila de agua quieta sobre el piso. Cuando se abre una zanja a 60 celdas, el agua de la
        // otra punta (un bloque más allá de donde cambió algo) también tiene que ir hacia ella.
        let build = |sleeping: bool| {
            let mut g = room();
            g.set_sleeping(sleeping);
            g.fill_rect(9, 55, 10, 62, Cell::Wall);
            g.fill_rect(10, 61, 79, 62, Cell::Water);
            g
        };
        let (mut a, mut b) = (build(true), build(false));
        for _ in 0..400 {
            a.step();
            b.step();
        }
        assert_eq!(a.awake_chunks().0, 0, "el agua se aquietó y durmió");
        for g in [&mut a, &mut b] {
            g.fill_rect(79, 62, 109, 64, Cell::Empty);
        }
        let before = a.count_in(10, 61, 40, 62, Cell::Water);
        for _ in 0..800 {
            a.step();
            b.step();
        }
        for g in [&a, &b] {
            assert!(
                g.count_in(10, 61, 40, 62, Cell::Water) < before,
                "el agua lejana fue a la zanja"
            );
            assert!(g.count_in(79, 62, 109, 64, Cell::Water) > 30);
        }
        let diff = a
            .cells()
            .iter()
            .zip(b.cells())
            .filter(|(x, y)| x != y)
            .count();
        assert!(
            diff <= 40,
            "{diff} celdas distintas entre dormir y recorrer todo"
        );
    }

    #[test]
    fn moving_a_solid_over_sleeping_material_pushes_it_aside() {
        let mut g = room();
        mountain(&mut g);
        for _ in 0..600 {
            g.step();
        }
        assert_eq!(g.awake_chunks().0, 0);
        g.clear_solids();
        let displaced = g.add_solid(70, 20, 90, 50);
        assert!(displaced > 0);
        g.step();
        assert!(g.awake_chunks().0 > 0, "el sólido despertó su zona");
        assert_eq!(g.count_in(70, 20, 90, 50, Cell::Sand), 0);
    }

    #[test]
    fn ash_falls_to_the_floor_and_stays_there() {
        let mut grid = grid_from(&[".a.", "...", "...", "###"]);
        settle(&mut grid);
        assert_eq!(grid.get(1, 2), Cell::Ash);
        assert_eq!(count(&grid, Cell::Ash), 1);
    }

    #[test]
    fn ash_is_conserved_while_it_piles_up() {
        let mut grid = Grid::new(12, 8);
        grid.fill_rect(0, 7, 12, 8, Cell::Wall);
        for x in 4..8 {
            for y in 0..3 {
                grid.set(x, y, Cell::Ash);
            }
        }
        settle(&mut grid);
        assert_eq!(count(&grid, Cell::Ash), 12, "no se pierde ceniza");
        assert!(count(&grid, Cell::Ash) == grid.count_in(0, 4, 12, 7, Cell::Ash));
    }

    #[test]
    fn ash_under_water_floats_to_the_surface() {
        let mut grid = grid_from(&["#...#", "#www#", "#waw#", "#####"]);
        settle(&mut grid);
        let ash_y = (0..4).find(|&y| (0..5).any(|x| grid.get(x, y) == Cell::Ash));
        assert_eq!(ash_y, Some(1), "la ceniza sale a la superficie");
        assert_eq!(count(&grid, Cell::Water), 5, "no se pierde agua");
        assert_eq!(count(&grid, Cell::Ash), 1);
    }

    #[test]
    fn ash_dropped_on_water_lies_on_top_and_does_not_sink() {
        let mut grid = grid_from(&["#.a.#", "#www#", "#www#", "#####"]);
        settle(&mut grid);
        assert_eq!(grid.get(2, 0), Cell::Ash);
        assert_eq!(count(&grid, Cell::Water), 6);
    }

    #[test]
    fn ash_falls_through_smoke() {
        let mut grid = grid_from(&[".a.", ".m.", "###"]);
        settle(&mut grid);
        assert_eq!(grid.get(1, 1), Cell::Ash, "cae hasta el suelo");
        assert_eq!(count(&grid, Cell::Ash), 1);
    }

    #[test]
    fn ash_does_not_put_out_a_fire_like_sand_does() {
        let mut ash = grid_from(&["a", "f", "#"]);
        ash.step();
        assert_eq!(count(&ash, Cell::Ash), 1);
        assert_eq!(count(&ash, Cell::Fire), 1, "la ceniza no sofoca el fuego");
        let mut sand = grid_from(&["s", "f", "#"]);
        sand.step();
        assert_eq!(count(&sand, Cell::Fire), 0, "la arena sí");
    }

    #[test]
    fn a_solid_moving_into_ash_pushes_it_out_without_losing_any() {
        let mut grid = grid_from(&["......", "......", ".aa...", ".aa...", "######"]);
        let displaced = grid.add_solid(1, 2, 3, 4);
        assert_eq!(displaced, 4);
        assert_eq!(count(&grid, Cell::Ash), 4, "no se pierde ceniza");
    }

    #[test]
    fn ash_is_drawn_opaque_and_grey() {
        let [r, g, b, a] = Cell::Ash.color(0, 0);
        assert_eq!(a, 0xff);
        assert!(r.abs_diff(g) < 16 && g.abs_diff(b) < 16, "gris, sin tinte");
    }

    #[test]
    fn crumble_leaves_roughly_the_asked_share_of_ash_and_smoke() {
        let mut g = Grid::new(60, 60);
        let (ash, smoke) = g.crumble((10, 10, 50, 50), 50, 25);
        let area = 40 * 40;
        assert_eq!(count(&g, Cell::Ash), ash);
        assert_eq!(count(&g, Cell::Smoke), smoke);
        let share = |n: usize| n as f32 / area as f32;
        assert!((share(ash) - 0.50).abs() < 0.05, "ceniza {}", share(ash));
        assert!((share(smoke) - 0.25).abs() < 0.05, "humo {}", share(smoke));
        assert!(
            count(&g, Cell::Empty) as f32 / (60. * 60.) > 0.6,
            "lo que queda se disolvió"
        );
    }

    #[test]
    fn crumble_stays_inside_the_box_and_never_overwrites_anything() {
        let mut g = Grid::new(40, 40);
        g.fill_rect(10, 10, 20, 20, Cell::Wall);
        g.set(25, 25, Cell::Water);
        g.set(26, 25, Cell::Sand);
        g.crumble((10, 10, 30, 30), 100, 0);
        assert_eq!(g.get(15, 15), Cell::Wall);
        assert_eq!(g.get(25, 25), Cell::Water);
        assert_eq!(g.get(26, 25), Cell::Sand);
        assert_eq!(g.get(9, 9), Cell::Empty, "fuera de la caja nada");
        assert_eq!(g.get(30, 30), Cell::Empty);
        assert_eq!(g.get(29, 29), Cell::Ash);
    }

    #[test]
    fn crumble_is_repeatable_and_clamped_to_the_grid() {
        let (mut a, mut b) = (Grid::new(20, 20), Grid::new(20, 20));
        assert_eq!(
            a.crumble((5, 5, 99, 99), 50, 25),
            b.crumble((5, 5, 99, 99), 50, 25)
        );
        assert_eq!(a.cells(), b.cells());
    }

    #[test]
    fn crumble_works_inside_a_box_still_marked_solid() {
        let mut g = Grid::new(30, 30);
        g.add_solid(10, 10, 20, 20);
        let (ash, _) = g.crumble((10, 10, 20, 20), 100, 0);
        assert_eq!(ash, 100, "el cuerpo que se consumió todavía marca su caja");
    }
}
