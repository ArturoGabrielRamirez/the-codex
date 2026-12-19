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

/// Un lago: la sala llena de agua hasta la mitad de la altura. Mucha masa, y en reposo.
fn lake(width: usize, height: usize) -> Grid {
    let mut grid = with_floor(width, height);
    let floor = floor_row(&grid);
    grid.fill_rect(0, floor / 2, width, floor, Cell::Water);
    grid
}

/// Una montaña de arena casi hasta el techo, en reposo: el caso de «mucha arena» que se ve en el juego.
fn mountain(width: usize, height: usize) -> Grid {
    let mut grid = with_floor(width, height);
    let floor = floor_row(&grid);
    for x in 0..width {
        // Una loma ancha: la altura va de un 20 % a un 85 % de lo que hay entre el piso y el techo.
        let t = (x as f32 / width as f32 * std::f32::consts::PI).sin();
        let high = (floor as f32 * (0.2 + 0.65 * t)) as usize;
        grid.fill_rect(x, floor - high, x + 1, floor, Cell::Sand);
    }
    grid
}

/// Arena cayendo: la mitad de arriba de la sala se llena de arena suelta que se va a desmoronar.
fn avalanche(width: usize, height: usize) -> Grid {
    let mut grid = with_floor(width, height);
    let floor = floor_row(&grid);
    grid.fill_rect(0, floor / 4, width, floor / 2, Cell::Sand);
    grid
}

/// Agua cayendo: igual que la avalancha, pero con agua.
fn flood(width: usize, height: usize) -> Grid {
    let mut grid = with_floor(width, height);
    let floor = floor_row(&grid);
    grid.fill_rect(0, floor / 4, width, floor / 2, Cell::Water);
    grid
}

/// Un incendio: llamas en un bloque del piso que se renuevan y llenan de humo la sala.
fn blaze(grid: &mut Grid, _step: usize) {
    let (w, floor) = (grid.width(), floor_row(grid));
    grid.spawn_around((w / 3, floor - 30, w * 2 / 3, floor), Cell::Fire, 3, false);
}

/// Mide una escena y devuelve el paso medio y el peor, el costo de pasar a píxeles y los bloques despiertos.
fn run(
    mut grid: Grid,
    sleeping: bool,
    mut feed: impl FnMut(&mut Grid, usize),
) -> (f64, f64, f64, usize) {
    grid.set_sleeping(sleeping);
    for step in 0..WARMUP_STEPS {
        feed(&mut grid, step);
        grid.step();
    }
    let mut times = Vec::with_capacity(MEASURED_STEPS);
    let mut buffer = vec![0u8; grid.width() * grid.height() * 4];
    let mut awake = 0;
    for step in 0..MEASURED_STEPS {
        feed(&mut grid, WARMUP_STEPS + step);
        let start = Instant::now();
        let moved = grid.step();
        let step_ms = start.elapsed().as_secs_f64() * 1000.;
        awake += grid.awake_chunks().0;
        // El dibujo de la grilla (pasar a píxeles) solo se paga en los pasos donde algo cambió.
        let paint = if moved > 0 || !sleeping {
            let start = Instant::now();
            grid.write_rgba(&mut buffer);
            start.elapsed().as_secs_f64() * 1000.
        } else {
            0.
        };
        times.push((step_ms, paint));
    }
    let n = times.len() as f64;
    let worst = times.iter().map(|t| t.0).fold(0., f64::max);
    (
        times.iter().map(|t| t.0).sum::<f64>() / n,
        worst,
        times.iter().map(|t| t.1).sum::<f64>() / n,
        awake / MEASURED_STEPS,
    )
}

fn measure(name: &str, grid: Grid, mut feed: impl FnMut(&mut Grid, usize)) {
    let total = grid.awake_chunks().1;
    let (all, all_worst, all_paint, _) = run(grid.clone(), false, &mut feed);
    let (nap, nap_worst, nap_paint, awake) = run(grid, true, &mut feed);
    let pct = |step: f64, paint: f64| (step + paint) / STEP_BUDGET_MS * 100.;
    println!(
        "{name:<10} todo: paso {all:>5.2} ms (peor {all_worst:>5.2}) + píxeles {all_paint:>4.2} = {:>5.1} % | durmiendo: paso {nap:>5.2} ms (peor {nap_worst:>5.2}) + píxeles {nap_paint:>4.2} = {:>5.1} % | bloques despiertos {awake}/{total}",
        pct(all, all_paint),
        pct(nap, nap_paint),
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
        measure("lago", lake(w, h), |_, _| {});
        measure("montana", mountain(w, h), |_, _| {});
        measure("avalancha", avalanche(w, h), |_, _| {});
        measure("inundacion", flood(w, h), |_, _| {});
    }
}
