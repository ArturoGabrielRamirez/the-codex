//! Medición de rendimiento de S1: FPS en el título y modo de prueba automática.
//!
//! Variables de entorno (todas opcionales):
//! - `CODEX_GRID=ANCHOxALTO`: resolución de la grilla en celdas (por defecto 320x180).
//! - `CODEX_STRESS=1`: vierte lluvia de agua y arena sin parar, con un desagüe en el piso, para medir
//!   con mucho material en movimiento.
//! - `CODEX_SCENE=montana|lago|avalancha|inundacion`: empieza con mucho material (la montaña llega casi
//!   al techo; el lago cubre media sala; las otras dos caen desde arriba), para medir el peor caso real.
//! - `CODEX_BENCH=SEGUNDOS`: mide ese tiempo sin límite de FPS, redibujando toda la grilla en cada
//!   cuadro, escribe el resultado en el log y cierra el juego.

use bevy::{app::AppExit, prelude::*};
use codex_sim::Cell;
use codex_world::SimGrid;
use std::time::Duration;

pub const DEFAULT_GRID: (usize, usize) = (320, 180);
/// Cuadros iniciales que no cuentan: la carga de recursos los vuelve lentos.
const WARMUP_FRAMES: u32 = 120;

/// Lee `CODEX_GRID`. Un valor mal escrito cae al tamaño por defecto.
pub fn grid_size_from_env() -> (usize, usize) {
    std::env::var("CODEX_GRID")
        .ok()
        .and_then(|v| parse_grid(&v))
        .unwrap_or(DEFAULT_GRID)
}

/// Lee `CODEX_BENCH`: los segundos que dura la medición, si se pidió.
pub fn bench_seconds_from_env() -> Option<f32> {
    std::env::var("CODEX_BENCH")
        .ok()?
        .parse()
        .ok()
        .filter(|s: &f32| *s > 0.)
}

/// Lee `CODEX_STRESS`: si está en `1`, se pide la lluvia de prueba.
pub fn stress_from_env() -> bool {
    std::env::var("CODEX_STRESS").is_ok_and(|v| v == "1")
}

/// Lee `CODEX_SCENE`: la escena cargada de material que se pidió, si se pidió una.
pub fn scene_from_env() -> Option<String> {
    std::env::var("CODEX_SCENE").ok().filter(|v| !v.is_empty())
}

/// Llena la grilla como pide `CODEX_SCENE`. Las mismas escenas que `cargo run --release -p codex_sim
/// --example bench`.
fn load_scene(scene: Res<LoadedScene>, mut sim: ResMut<SimGrid>) {
    let grid = &mut sim.0;
    let (w, h) = (grid.width(), grid.height());
    let floor = h * 366 / 540;
    match scene.0.as_str() {
        "montana" => {
            for x in 0..w {
                let t = (x as f32 / w as f32 * std::f32::consts::PI).sin();
                let high = (floor as f32 * (0.2 + 0.65 * t)) as usize;
                grid.fill_rect(x, floor - high, x + 1, floor, Cell::Sand);
            }
        }
        "lago" => grid.fill_rect(0, floor / 2, w, floor, Cell::Water),
        "avalancha" => grid.fill_rect(0, floor / 4, w, floor / 2, Cell::Sand),
        "inundacion" => grid.fill_rect(0, floor / 4, w, floor / 2, Cell::Water),
        other => warn!("CODEX_SCENE desconocida: {other}"),
    }
}

#[derive(Resource)]
struct LoadedScene(String);

/// Lluvia de prueba: agua y arena desde arriba en columnas repartidas y un desagüe sobre el piso.
fn stress_rain(mut sim: ResMut<SimGrid>, mut step: Local<usize>) {
    let grid = &mut sim.0;
    let (w, h) = (grid.width(), grid.height());
    // Fila de arriba del piso (366 de 540 px de la escena).
    let drain = h * 366 / 540 - 1;
    grid.fill_rect(0, drain, w, drain + 1, Cell::Empty);
    for x in (*step % 8..w).step_by(8) {
        grid.set(x, 0, Cell::Water);
    }
    for x in ((*step / 2) % 24..w).step_by(24) {
        grid.set(x, 0, Cell::Sand);
    }
    *step += 1;
}

fn parse_grid(text: &str) -> Option<(usize, usize)> {
    let (w, h) = text.split_once('x')?;
    let (w, h) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
    (w > 0 && h > 0).then_some((w, h))
}

#[derive(Resource)]
struct Measure {
    grid: (usize, usize),
    bench_seconds: Option<f32>,
    frames: u32,
    measured: Duration,
    measured_frames: u32,
    worst: Duration,
    title_clock: Timer,
}

pub struct MeasurePlugin {
    pub grid: (usize, usize),
    pub bench_seconds: Option<f32>,
    pub stress: bool,
    pub scene: Option<String>,
}

impl Plugin for MeasurePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Measure {
            grid: self.grid,
            bench_seconds: self.bench_seconds,
            frames: 0,
            measured: Duration::ZERO,
            measured_frames: 0,
            worst: Duration::ZERO,
            title_clock: Timer::from_seconds(0.5, TimerMode::Repeating),
        })
        .add_systems(Update, measure_frames);
        if self.stress {
            app.add_systems(FixedUpdate, stress_rain);
        }
        if let Some(scene) = &self.scene {
            app.insert_resource(LoadedScene(scene.clone()))
                .add_systems(PostStartup, load_scene);
        }
    }
}

fn measure_frames(
    time: Res<Time<Real>>,
    mut measure: ResMut<Measure>,
    mut windows: Query<&mut Window>,
    mut exit: MessageWriter<AppExit>,
) {
    let dt = time.delta();
    measure.frames += 1;
    if measure.frames > WARMUP_FRAMES {
        measure.measured += dt;
        measure.measured_frames += 1;
        measure.worst = measure.worst.max(dt);
    }
    if measure.title_clock.tick(dt).just_finished() && dt > Duration::ZERO {
        let (w, h) = measure.grid;
        for mut window in &mut windows {
            window.title = format!(
                "THE CODEX | S1 | grilla {w}x{h} | {:.0} FPS",
                1. / dt.as_secs_f32()
            );
        }
    }
    if let Some(seconds) = measure.bench_seconds
        && measure.measured.as_secs_f32() >= seconds
    {
        let secs = measure.measured.as_secs_f32();
        let (w, h) = measure.grid;
        info!(
            "BENCH grilla={w}x{h} celdas={} cuadros={} fps_medio={:.1} cuadro_medio_ms={:.2} peor_cuadro_ms={:.2}",
            w * h,
            measure.measured_frames,
            measure.measured_frames as f32 / secs,
            secs * 1000. / measure.measured_frames as f32,
            measure.worst.as_secs_f32() * 1000.,
        );
        exit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_sizes_are_parsed_and_bad_ones_rejected() {
        assert_eq!(parse_grid("512x288"), Some((512, 288)));
        assert_eq!(parse_grid(" 320 x 180 "), Some((320, 180)));
        assert_eq!(parse_grid("0x180"), None);
        assert_eq!(parse_grid("320"), None);
        assert_eq!(parse_grid("axb"), None);
    }
}
