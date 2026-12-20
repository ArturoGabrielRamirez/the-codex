//! Percepción de los enemigos: qué ven y qué notan ([D-179], paso E0 de la
//! [arquitectura de la IA](../../../docs/05-technical/enemy-ai-architecture.md)).
//!
//! Un sistema compartido lee `Senses` (qué percibe una especie y hasta dónde) y escribe `Perceived`
//! (lo que sí percibió este cuadro). El cerebro de cada especie solo lee `Perceived`: no mide
//! distancias ni sólidos. La vista lee presentación, no el DOM ([D-011]).
//!
//! [D-179]: ../../../docs/07-audit/decision-log.md
//! [D-011]: ../../../docs/07-audit/decision-log.md

use crate::enemies::Naranjoso;
use crate::{respawn::Dead, sim_view::SCENE, sim_view::SimGrid};
use bevy::prelude::*;
use codex_core::{Collider, Player, Solid};
use codex_sim::{Cell, Grid};

/// Celdas de humo en el camino de la mirada que la tapan.
const SMOKE_BLOCKS: usize = 3;

/// Un cono de visión: alcance y mitad del ángulo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Vision {
    /// Alcance, en píxeles del mundo.
    pub range: f32,
    /// Mitad del ángulo del cono, en grados.
    pub half_angle_deg: f32,
}

/// Qué percibe una especie. Cada sentido es opcional: una especie sin vista (el Fantasma) o sin
/// cercanía (el Mímico) lo omite.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Senses {
    /// Dónde están los ojos respecto del centro del cuerpo.
    pub eye: Vec2,
    pub vision: Option<Vision>,
    /// Quien está a menos de esta distancia (en cada eje) se nota aunque no se vea, por ejemplo si
    /// quedó a la espalda. Decide el cerebro si lo usa: `Perceived::near` solo lo mide. `PROPUESTA`.
    pub notice_range: Option<f32>,
}

/// Lo que la especie percibió este cuadro. Lo escribe [`perceive`]; los cerebros lo leen.
#[derive(Component, Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Perceived {
    /// Dónde está el jugador (el objetivo de los enemigos de la rebanada).
    pub target: Vec2,
    /// Lo ve: dentro del cono y del alcance, sin un sólido ni el humo en el medio.
    pub sees: bool,
    /// Está dentro de `Senses::notice_range`.
    pub near: bool,
}

/// Si el segmento `a`–`b` atraviesa la caja de centro `c` y mitad `h`.
fn segment_hits(a: Vec2, b: Vec2, c: Vec2, h: Vec2) -> bool {
    let d = b - a;
    let (mut t0, mut t1) = (0_f32, 1_f32);
    for (ai, di, lo, hi) in [
        (a.x, d.x, c.x - h.x, c.x + h.x),
        (a.y, d.y, c.y - h.y, c.y + h.y),
    ] {
        if di.abs() < 1e-6 {
            if ai < lo || ai > hi {
                return false;
            }
        } else {
            let (mut ta, mut tb) = ((lo - ai) / di, (hi - ai) / di);
            if ta > tb {
                std::mem::swap(&mut ta, &mut tb);
            }
            t0 = t0.max(ta);
            t1 = t1.min(tb);
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

/// Celdas de humo que atraviesa la mirada entre `a` y `b`.
fn smoke_on_the_way(grid: &Grid, a: Vec2, b: Vec2) -> usize {
    let (w, h) = (grid.width() as f32, grid.height() as f32);
    let cell = SCENE.x / w;
    let steps = ((b - a).length() / cell).ceil().max(1.) as usize;
    let mut smoke = 0;
    for i in 0..=steps {
        let p = a.lerp(b, i as f32 / steps as f32);
        let col = ((p.x + SCENE.x / 2.) / SCENE.x * w).floor();
        let row = ((SCENE.y / 2. - p.y) / SCENE.y * h).floor();
        if col >= 0.
            && row >= 0.
            && (col as usize) < grid.width()
            && (row as usize) < grid.height()
            && grid.get(col as usize, row as usize) == Cell::Smoke
        {
            smoke += 1;
        }
    }
    smoke
}

/// Si desde `eye`, mirando hacia `facing`, se ve a `target`: dentro del alcance y del cono, sin un
/// sólido ni el humo en el medio.
pub(crate) fn sees(
    vision: Vision,
    eye: Vec2,
    facing: f32,
    target: Vec2,
    solids: &[(Vec2, Vec2)],
    grid: Option<&Grid>,
) -> bool {
    let d = target - eye;
    let distance = d.length();
    if distance > vision.range {
        return false;
    }
    if distance > 1. && d.x * facing / distance < vision.half_angle_deg.to_radians().cos() {
        return false;
    }
    if solids.iter().any(|&(c, h)| segment_hits(eye, target, c, h)) {
        return false;
    }
    grid.is_none_or(|g| smoke_on_the_way(g, eye, target) < SMOKE_BLOCKS)
}

/// Mide, para cada ser con `Senses`, lo que percibe del jugador. Quien murió no se ve ni se nota.
#[allow(clippy::type_complexity)]
pub(crate) fn perceive(
    grid: Option<Res<SimGrid>>,
    player: Query<(&Transform, Has<Dead>), With<Player>>,
    solids: Query<(&Transform, &Collider), (With<Solid>, Without<Naranjoso>, Without<Player>)>,
    // La dirección en que mira sale de `Naranjoso` hasta que E1 la saque a un componente propio.
    mut seers: Query<(&Transform, &Senses, &Naranjoso, &mut Perceived), Without<Player>>,
) {
    let Ok((player_at, dead)) = player.single() else {
        return;
    };
    let target = player_at.translation.truncate();
    let solid_boxes: Vec<(Vec2, Vec2)> = solids
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.half))
        .collect();
    for (transform, senses, who, mut perceived) in &mut seers {
        let at = transform.translation.truncate();
        let sees_it = !dead
            && senses.vision.is_some_and(|vision| {
                sees(
                    vision,
                    at + senses.eye,
                    who.facing,
                    target,
                    &solid_boxes,
                    grid.as_deref().map(|g| &g.0),
                )
            });
        let near = !dead
            && senses
                .notice_range
                .is_some_and(|range| (target - at).abs().max_element() < range);
        *perceived = Perceived {
            target,
            sees: sees_it,
            near,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYE: Vec2 = Vec2::new(300., -66.);
    const VISION: Vision = Vision {
        range: 300.,
        half_angle_deg: 40.,
    };

    fn sees(
        eye: Vec2,
        facing: f32,
        target: Vec2,
        solids: &[(Vec2, Vec2)],
        grid: Option<&Grid>,
    ) -> bool {
        super::sees(VISION, eye, facing, target, solids, grid)
    }

    #[test]
    fn it_sees_what_is_in_front_within_range() {
        assert!(sees(EYE, -1., Vec2::new(235., -63.), &[], None));
    }

    #[test]
    fn it_does_not_see_behind_it_or_out_of_the_cone() {
        assert!(!sees(EYE, -1., Vec2::new(380., -63.), &[], None), "atrás");
        assert!(
            !sees(EYE, -1., Vec2::new(280., 200.), &[], None),
            "casi arriba"
        );
    }

    #[test]
    fn it_does_not_see_beyond_its_range() {
        assert!(!sees(
            EYE,
            -1.,
            Vec2::new(EYE.x - VISION.range - 10., -66.),
            &[],
            None
        ));
        assert!(sees(
            EYE,
            -1.,
            Vec2::new(EYE.x - VISION.range + 10., -66.),
            &[],
            None
        ));
    }

    #[test]
    fn a_solid_in_between_hides_the_player() {
        let wall = [(Vec2::new(200., -66.), Vec2::new(10., 30.))];
        assert!(!sees(EYE, -1., Vec2::new(100., -63.), &wall, None));
        let low = [(Vec2::new(200., -200.), Vec2::new(10., 30.))];
        assert!(
            sees(EYE, -1., Vec2::new(100., -63.), &low, None),
            "uno que no está en el medio"
        );
    }

    #[test]
    fn enough_smoke_in_between_hides_the_player_but_a_wisp_does_not() {
        let mut grid = Grid::new(320, 180);
        // Una columna de humo de 2 celdas de ancho a mitad de camino: 2 celdas de humo.
        let col = ((200. + 480.) / 3.) as usize;
        let row = ((270. + 66.) / 3.) as usize;
        grid.fill_rect(col, row - 5, col + 2, row + 5, Cell::Smoke);
        assert!(
            sees(EYE, -1., Vec2::new(100., -66.), &[], Some(&grid)),
            "un hilo no tapa"
        );
        grid.fill_rect(col, row - 5, col + 8, row + 5, Cell::Smoke);
        assert!(
            !sees(EYE, -1., Vec2::new(100., -66.), &[], Some(&grid)),
            "una nube sí"
        );
    }
}
