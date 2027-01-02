//! El pulso de un botón pulsado ([D-172], [D-174]): hace visible que algo lo estaba esperando.
//!
//! Si alguien respondió, un punto menta sale del borde de abajo del botón y recorre la parte de
//! arriba de lo sólido que se apoya en el piso, subiendo y bajando por cada escalón, hasta la
//! base del objeto que lo escucha, aunque esté oculto. Al llegar le enciende medio contorno y, si
//! estaba oculto, lo revela. Si nadie respondió, el punto se agranda y se apaga junto al botón,
//! en el color de fallo.
//!
//! [D-172]: ../../../docs/07-audit/decision-log.md
//! [D-174]: ../../../docs/07-audit/decision-log.md

use crate::{reveal::reveal, scanner::HalfFlash};
use bevy::prelude::*;
use codex_core::Unscanned;

/// Lo que dura el pulso que se apaga junto al botón, en segundos.
pub(crate) const PULSE_SECS: f32 = 0.3;

/// Velocidad del pulso que viaja, en píxeles por segundo.
pub(crate) const PULSE_SPEED: f32 = 500.;

/// Cada cuántos píxeles se mira la altura del piso al armar el recorrido.
pub(crate) const SAMPLE_PX: f32 = 2.;

/// Cuánto puede separarse la base de un sólido de lo que tiene debajo y contar como apoyado.
const RESTING_GAP: f32 = 1.;

/// Lado del punto, en píxeles de mundo.
const PULSE_SIZE: f32 = 6.;

/// Cuánto se agranda el pulso que no encontró a nadie, al final de su vida.
const FADE_GROWTH: f32 = 3.;

/// Por encima del velo de oscuridad (z = 2): el pulso se ve también a oscuras.
const PULSE_Z: f32 = 4.;

/// Un pulso en vuelo: recorre `path`; con un solo punto, se queda y se agranda.
#[derive(Component, Clone, Debug)]
pub(crate) struct Pulse {
    pub path: Vec<Vec2>,
    pub color: Color,
    /// A quién va: al llegar se le enciende medio contorno.
    pub target: Option<Entity>,
    pub elapsed: f32,
}

impl Pulse {
    pub(crate) fn new(path: Vec<Vec2>, color: Color, target: Option<Entity>) -> Self {
        Self {
            path,
            color,
            target,
            elapsed: 0.,
        }
    }

    fn length(&self) -> f32 {
        self.path.windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    fn stays(&self) -> bool {
        self.length() == 0.
    }

    /// Lo que tarda: el que viaja, a velocidad constante; el que se queda, `PULSE_SECS`.
    pub(crate) fn duration(&self) -> f32 {
        if self.stays() {
            PULSE_SECS
        } else {
            self.length() / PULSE_SPEED
        }
    }

    fn fraction(&self) -> f32 {
        (self.elapsed / self.duration()).min(1.)
    }

    /// Dónde está ahora: a lo largo del recorrido, según lo que lleva de vida.
    pub(crate) fn position(&self) -> Vec2 {
        let mut left = self.fraction() * self.length();
        for w in self.path.windows(2) {
            let span = w[0].distance(w[1]);
            if left <= span && span > 0. {
                return w[0].lerp(w[1], left / span);
            }
            left -= span;
        }
        self.path.last().copied().unwrap_or_default()
    }

    /// El que viaja no cambia de tamaño; el que se queda crece mientras se apaga.
    pub(crate) fn scale(&self) -> f32 {
        if self.stays() {
            1. + (FADE_GROWTH - 1.) * self.fraction()
        } else {
            1.
        }
    }

    /// El que viaja se ve firme; el que se queda se apaga.
    fn alpha(&self) -> f32 {
        if self.stays() {
            1. - self.fraction()
        } else {
            1.
        }
    }
}

/// La altura del piso en `x`: la base es el sólido más bajo que pasa por ahí, y encima se apila
/// lo que se apoya en él (pedestal, caja, botones). Lo que flota no cuenta. Sin sólidos, `None`.
fn surface_at(x: f32, solids: &[Rect]) -> Option<f32> {
    let over: Vec<&Rect> = solids
        .iter()
        .filter(|r| r.min.x <= x && x <= r.max.x)
        .collect();
    let mut top = over.iter().map(|r| r.max.y).reduce(f32::min)?;
    while let Some(higher) = over
        .iter()
        .filter(|r| r.min.y <= top + RESTING_GAP && r.max.y > top)
        .map(|r| r.max.y)
        .reduce(f32::max)
    {
        top = higher;
    }
    Some(top)
}

/// El recorrido del pulso de `from` a `to` por la parte de arriba del piso: tramos horizontales
/// y verticales, sin puntos de más. Al final sube o baja hasta `to`.
pub(crate) fn surface_path(from: Vec2, to: Vec2, solids: &[Rect]) -> Vec<Vec2> {
    let mut path = vec![from];
    let mut y = from.y;
    let mut step = |x: f32, path: &mut Vec<Vec2>| {
        let ground = surface_at(x, solids).unwrap_or(y);
        if ground != y {
            path.push(Vec2::new(x, y));
            path.push(Vec2::new(x, ground));
            y = ground;
        }
    };
    let dx = to.x - from.x;
    let samples = (dx.abs() / SAMPLE_PX).floor() as i32;
    for i in 0..=samples {
        step(from.x + dx.signum() * i as f32 * SAMPLE_PX, &mut path);
    }
    step(to.x, &mut path);
    path.push(Vec2::new(to.x, y));
    path.push(to);
    path.dedup();
    path
}

pub(crate) struct PulsePlugin;

impl Plugin for PulsePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_pulses);
    }
}

/// Lanza un pulso por `path`. Con `target`, al llegar le enciende medio contorno.
pub(crate) fn spawn_pulse(
    commands: &mut Commands,
    path: Vec<Vec2>,
    color: Color,
    target: Option<Entity>,
) {
    let start = path.first().copied().unwrap_or_default();
    commands.spawn((
        Sprite::from_color(color, Vec2::splat(PULSE_SIZE)),
        Transform::from_translation(start.extend(PULSE_Z)),
        Pulse::new(path, color, target),
        codex_core::NoCode,
    ));
}

/// Mueve cada pulso; al llegar enciende medio contorno en su destino, lo revela si estaba
/// oculto, y quita el pulso.
fn move_pulses(
    mut commands: Commands,
    time: Res<Time>,
    mut pulses: Query<(Entity, &mut Pulse, &mut Transform, &mut Sprite)>,
    targets: Query<(&Sprite, Has<Unscanned>), Without<Pulse>>,
) {
    for (entity, mut pulse, mut transform, mut sprite) in &mut pulses {
        pulse.elapsed += time.delta_secs();
        if pulse.elapsed >= pulse.duration() {
            commands.entity(entity).despawn();
            let Some(target) = pulse.target else {
                continue;
            };
            let Ok((body, hidden)) = targets.get(target) else {
                continue;
            };
            commands.entity(target).insert(HalfFlash);
            if hidden {
                reveal(&mut commands, target, body.color);
            }
            continue;
        }
        transform.translation = pulse.position().extend(PULSE_Z);
        transform.scale = Vec3::splat(pulse.scale());
        sprite.color = pulse.color.with_alpha(pulse.alpha());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOOR: f32 = -96.;

    /// Un sólido de `x0` a `x1` y de `y0` a `y1`.
    fn solid(x0: f32, x1: f32, y0: f32, y1: f32) -> Rect {
        Rect::new(x0, y0, x1, y1)
    }

    fn floor() -> Rect {
        solid(-600., 600., FLOOR - 200., FLOOR)
    }

    fn highest(path: &[Vec2]) -> f32 {
        path.iter().map(|p| p.y).fold(f32::MIN, f32::max)
    }

    #[test]
    fn on_a_flat_floor_the_path_is_one_straight_segment() {
        let path = surface_path(Vec2::new(0., FLOOR), Vec2::new(100., FLOOR), &[floor()]);
        assert_eq!(path, vec![Vec2::new(0., FLOOR), Vec2::new(100., FLOOR)]);
    }

    #[test]
    fn the_path_climbs_over_a_step_and_comes_back_down() {
        let step = solid(40., 60., FLOOR, -60.);
        let path = surface_path(
            Vec2::new(0., FLOOR),
            Vec2::new(100., FLOOR),
            &[floor(), step],
        );
        assert_eq!(highest(&path), -60.);
        assert_eq!(path.last(), Some(&Vec2::new(100., FLOOR)));
        // Sube cerca del borde izquierdo del escalón y baja cerca del derecho.
        assert!(
            path.iter()
                .any(|p| p.y == -60. && (p.x - 40.).abs() <= SAMPLE_PX)
        );
        assert!(
            path.iter()
                .any(|p| p.y == -60. && (p.x - 60.).abs() <= SAMPLE_PX)
        );
        // Nunca atraviesa: cada tramo es horizontal o vertical.
        for pair in path.windows(2) {
            assert!(pair[0].x == pair[1].x || pair[0].y == pair[1].y, "{pair:?}");
        }
    }

    #[test]
    fn a_crate_on_a_pedestal_is_climbed_to_its_top() {
        let pedestal = solid(-100., 100., FLOOR, -60.);
        let crate_box = solid(-48., 48., -60., 36.);
        let path = surface_path(
            Vec2::new(-200., FLOOR),
            Vec2::new(200., FLOOR),
            &[floor(), pedestal, crate_box],
        );
        assert_eq!(highest(&path), 36.);
    }

    #[test]
    fn a_floating_platform_is_not_part_of_the_floor() {
        let platform = solid(40., 60., -50., -40.);
        let path = surface_path(
            Vec2::new(0., FLOOR),
            Vec2::new(100., FLOOR),
            &[floor(), platform],
        );
        assert_eq!(highest(&path), FLOOR);
    }

    #[test]
    fn from_a_floating_button_the_pulse_drops_to_the_floor_first() {
        let path = surface_path(Vec2::new(0., -50.), Vec2::new(100., FLOOR), &[floor()]);
        assert_eq!(path[0], Vec2::new(0., -50.));
        assert_eq!(path[1], Vec2::new(0., FLOOR));
    }

    #[test]
    fn a_target_above_the_floor_is_reached_by_climbing_at_the_end() {
        let path = surface_path(Vec2::new(0., FLOOR), Vec2::new(100., -40.), &[floor()]);
        let n = path.len();
        assert_eq!(path[n - 2], Vec2::new(100., FLOOR));
        assert_eq!(path[n - 1], Vec2::new(100., -40.));
    }

    #[test]
    fn without_solids_the_path_keeps_its_height_and_climbs_at_the_end() {
        let path = surface_path(Vec2::new(0., 0.), Vec2::new(-50., 10.), &[]);
        assert_eq!(
            path,
            vec![Vec2::new(0., 0.), Vec2::new(-50., 0.), Vec2::new(-50., 10.)]
        );
    }

    #[test]
    fn a_travelling_pulse_moves_at_constant_speed_along_its_path() {
        let path = vec![Vec2::ZERO, Vec2::new(100., 0.), Vec2::new(100., 100.)];
        let mut pulse = Pulse::new(path, Color::WHITE, None);
        assert!((pulse.duration() - 200. / PULSE_SPEED).abs() < 1e-4);
        pulse.elapsed = pulse.duration() * 0.75;
        let at = pulse.position();
        assert!((at - Vec2::new(100., 50.)).length() < 0.01, "{at}");
    }

    #[test]
    fn a_pulse_that_stays_grows_as_it_fades() {
        let mut pulse = Pulse::new(vec![Vec2::ZERO], Color::WHITE, None);
        assert_eq!(pulse.duration(), PULSE_SECS);
        let start = pulse.scale();
        pulse.elapsed = PULSE_SECS;
        assert!(pulse.scale() > start);
    }
}
