//! Mide cuánto cuesta cada paso de la simulación, sin Bevy ni ventana (S1, paso 6).
//!
//! Uso: `cargo run --release -p codex_sim --example bench`
//!
//! Para cada resolución de grilla y cada escena imprime el tiempo por paso. La simulación corre a
//! 64 pasos por segundo, así que un paso tiene que costar bastante menos que 15,6 ms para dejar
//! lugar al dibujo, al jugador y al resto del juego.

use codex_sim::{Cell, Grid};
use std::time::Instant;

const WARMUP_STEPS: usize = 600;
const MEASURED_STEPS: usize = 600;
/// Presupuesto de un paso a 64 por segundo, en milisegundos.
const STEP_BUDGET_MS: f64 = 1000. / 64.;

/// Piso sólido desde el 68 % de la altura hacia abajo (como en la sala: 366 de 540 px).
fn floor_row(grid: &Grid) -> usize {
    grid.height() * 366 / 540
}

fn with_floor(width: usize, height: usize) -> Grid {
    let mut grid = Grid::new(width, height);
    let floor = floor_row(&grid);
    grid.fill_rect(0, floor, width, height, Cell::Wall);
    grid
}

/// Un montículo de arena y un charco, quietos: el caso de reposo.
fn rest(width: usize, height: usize) -> Grid {
    let mut grid = with_floor(width, height);
    let floor = floor_row(&grid);
    grid.fill_rect(width / 8, floor - height / 8, width / 3, floor, Cell::Sand);
    grid.fill_rect(
        width * 2 / 3,
        floor - height / 10,
        width * 7 / 8,
        floor,
        Cell::Water,
    );
    grid
}

/// Cada paso se vierte agua y arena desde arriba en columnas repartidas: mucho material cayendo.
/// La fila de arriba del piso es un desagüe (se vacía en cada paso) para que la lluvia no llene la
/// grilla y quede quieta: así siempre hay material en movimiento.
fn rain(grid: &mut Grid, step: usize) {
    let (w, floor) = (grid.width(), floor_row(grid));
    grid.fill_rect(0, floor - 1, w, floor, Cell::Empty);
    for x in (step % 8..w).step_by(8) {
        grid.set(x, 0, Cell::Water);
    }
    for x in ((step / 2) % 24..w).step_by(24) {
        grid.set(x, 0, Cell::Sand);
    }
}

/// Un incendio: llamas en un bloque del piso que se renuevan y llenan de humo la sala.
fn blaze(grid: &mut Grid, _step: usize) {
    let (w, floor) = (grid.width(), floor_row(grid));
    grid.spawn_around((w / 3, floor - 30, w * 2 / 3, floor), Cell::Fire, 3, false);
}

fn measure(name: &str, mut grid: Grid, mut feed: impl FnMut(&mut Grid, usize)) {
    for step in 0..WARMUP_STEPS {
        feed(&mut grid, step);
        grid.step();
    }
    let mut times = Vec::with_capacity(MEASURED_STEPS);
    let mut buffer = vec![0u8; grid.width() * grid.height() * 4];
    for step in 0..MEASURED_STEPS {
        feed(&mut grid, WARMUP_STEPS + step);
        let start = Instant::now();
        grid.step();
        let step_ms = start.elapsed().as_secs_f64() * 1000.;
        // El dibujo de la grilla (pasar a píxeles) también se paga en cada paso que cambia algo.
        let start = Instant::now();
        grid.write_rgba(&mut buffer);
        times.push((step_ms, start.elapsed().as_secs_f64() * 1000.));
    }
    let mean = |f: fn(&(f64, f64)) -> f64| times.iter().map(f).sum::<f64>() / times.len() as f64;
    let worst = times.iter().map(|t| t.0).fold(0., f64::max);
    let (step, paint) = (mean(|t| t.0), mean(|t| t.1));
    let occupied = grid.occupied();
    println!(
        "{name:<10} celdas ocupadas {occupied:>7} | paso {step:>6.2} ms (peor {worst:>6.2}) | a píxeles {paint:>5.2} ms | {:>5.1} % del presupuesto",
        (step + paint) / STEP_BUDGET_MS * 100.
    );
}

fn main() {
    println!(
        "Presupuesto de un paso a 64/s: {STEP_BUDGET_MS:.1} ms. {WARMUP_STEPS} pasos de calentamiento y {MEASURED_STEPS} medidos."
    );
    for (w, h) in [(320, 180), (512, 288), (960, 540)] {
        println!("\nGrilla {w}x{h} ({} celdas)", w * h);
        measure("reposo", rest(w, h), |_, _| {});
        measure("lluvia", with_floor(w, h), rain);
        measure("incendio", rest(w, h), blaze);
    }
}
