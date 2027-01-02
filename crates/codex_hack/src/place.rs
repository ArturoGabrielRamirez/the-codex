//! Geometría de lo que se dibuja junto a los objetos: dónde va cada cartel sin tapar a nadie y
//! cómo se unen. Todo en coordenadas de la interfaz: 960×540 con el origen arriba a la izquierda.

use bevy::math::{Rect, Vec2};

/// Donde puede haber carteles: la escena sin la consola.
pub(crate) const AREA: Rect = Rect {
    min: Vec2::ZERO,
    max: Vec2::new(960., 369.),
};
/// Aire entre la tarjeta y lo que no puede tapar.
pub(crate) const GAP: f32 = 6.;
/// Corazones, fila de Energy y barra de oxígeno.
pub(crate) const HUD: Rect = Rect {
    min: Vec2::new(12., 12.),
    max: Vec2::new(330., 84.),
};

/// Separación entre posiciones que se prueban.
const GRID: f32 = 4.;
/// Aire entre un nombre y su objeto, y cuánto sube cuando no entra.
const NAME_GAP: f32 = 4.;
const NAME_STEP: f32 = 20.;
const NAME_STEPS: u32 = 3;
/// Grosor de las líneas, largo de cada trazo y hueco entre trazos.
const LINE: f32 = 2.;
const DASH: f32 = 4.;

/// El rectángulo de la interfaz de algo que en el mundo está centrado en `center`.
pub(crate) fn screen_rect(center: Vec2, size: Vec2) -> Rect {
    Rect::from_center_size(Vec2::new(center.x + 480., 270. - center.y), size)
}

fn overlap(a: Rect, b: Rect) -> f32 {
    let common = a.intersect(b);
    if common.is_empty() {
        0.
    } else {
        common.width() * common.height()
    }
}

/// Las posiciones de la grilla a lo largo de un eje, con la última pegada al borde.
fn stops(room: f32) -> impl Iterator<Item = f32> {
    let room = room.max(0.);
    let steps = (room / GRID) as u32;
    (0..=steps).map(|i| i as f32 * GRID).chain([room])
}

/// Dónde va un cartel de `size` que habla de `anchor`: el lugar libre más cercano, con el menor
/// desvío horizontal; sin lugar libre, la esquina superior que menos tape.
pub(crate) fn free_spot(size: Vec2, anchor: Rect, taken: &[Rect]) -> Rect {
    let blocked: Vec<Rect> = taken.iter().map(|t| t.inflate(GAP)).collect();
    let at = |x: f32, y: f32| Rect::from_corners(Vec2::new(x, y), Vec2::new(x, y) + size);
    let cost = |spot: &Rect| {
        let gap = (anchor.min - spot.max)
            .max(spot.min - anchor.max)
            .max(Vec2::ZERO);
        gap.length() + 0.25 * (spot.center().x - anchor.center().x).abs()
    };
    let right = (AREA.width() - size.x).max(0.);
    let best = stops(AREA.height() - size.y)
        .flat_map(|y| stops(right).map(move |x| (x, y)))
        .map(|(x, y)| at(x, y))
        .filter(|spot| blocked.iter().all(|b| overlap(*spot, *b) == 0.))
        .map(|spot| (cost(&spot), spot.center().distance(anchor.center()), spot))
        // A igual costo, como al costado de algo alto, gana el más cercano al centro.
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    if let Some((.., spot)) = best {
        return spot;
    }
    let covered = |spot: &Rect| blocked.iter().map(|b| overlap(*spot, *b)).sum::<f32>();
    let (left, right) = (at(0., 0.), at(right, 0.));
    if covered(&left) <= covered(&right) {
        left
    } else {
        right
    }
}

/// Dónde va el nombre de `object`: centrado arriba, o más arriba si choca; si no entra, en
/// ningún lado.
pub(crate) fn name_spot(size: Vec2, object: Rect, taken: &[Rect]) -> Option<Rect> {
    let x = (object.center().x - size.x / 2.).clamp(AREA.min.x, (AREA.max.x - size.x).max(0.));
    (0..=NAME_STEPS)
        .map(|step| object.min.y - NAME_GAP - size.y - NAME_STEP * step as f32)
        .filter(|y| *y >= AREA.min.y && y + size.y <= AREA.max.y)
        .map(|y| Rect::from_corners(Vec2::new(x, y), Vec2::new(x, y) + size))
        .find(|spot| taken.iter().all(|t| overlap(*spot, *t) == 0.))
}

/// La línea de `from` a `to`: recta si `to` queda debajo o encima; si no, en L.
pub(crate) fn elbow(from: Rect, to: Rect) -> Vec<Rect> {
    let x = to.center().x;
    let y = from.center().y;
    let half = LINE / 2.;
    // El tramo vertical sale de `start` y llega al borde de `to` que mira hacia ahí.
    let vertical = |start: f32| {
        let end = if to.center().y > start {
            to.min.y
        } else {
            to.max.y
        };
        Rect::new(x - half, start, x + half, end)
    };
    if x >= from.min.x && x <= from.max.x {
        let start = if to.center().y > y {
            from.max.y
        } else {
            from.min.y
        };
        return vec![vertical(start)];
    }
    let side = if x > from.center().x {
        from.max.x
    } else {
        from.min.x
    };
    let across = Rect::new(side.min(x - half), y - half, side.max(x + half), y + half);
    if y >= to.min.y && y <= to.max.y {
        let edge = if x > side { to.min.x } else { to.max.x };
        return vec![Rect::new(side, y - half, edge, y + half)];
    }
    vec![across, vertical(y - half)]
}

/// Un tramo cortado en trazos, para una línea punteada.
pub(crate) fn dashes(segment: Rect) -> Vec<Rect> {
    let flat = segment.width() >= segment.height();
    let length = if flat {
        segment.width()
    } else {
        segment.height()
    };
    (0..)
        .map(|i| i as f32 * DASH * 2.)
        .take_while(|start| *start < length)
        .map(|start| {
            let end = (start + DASH).min(length);
            let min = segment.min;
            if flat {
                Rect::new(min.x + start, min.y, min.x + end, segment.max.y)
            } else {
                Rect::new(min.x, min.y + start, segment.max.x, min.y + end)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::new(x, y, x + w, y + h)
    }

    fn free_of(spot: Rect, taken: &[Rect]) -> bool {
        taken.iter().all(|t| overlap(spot, t.inflate(GAP)) == 0.)
    }

    fn inside(spot: Rect) -> bool {
        spot.min.x >= AREA.min.x
            && spot.min.y >= AREA.min.y
            && spot.max.x <= AREA.max.x
            && spot.max.y <= AREA.max.y
    }

    #[test]
    fn world_becomes_screen() {
        assert_eq!(
            screen_rect(Vec2::new(0., -96.), Vec2::new(20., 20.)),
            Rect::new(470., 356., 490., 376.)
        );
    }

    #[test]
    fn the_spot_covers_nothing() {
        let mut taken: Vec<Rect> = (0..5)
            .map(|i| rect(200. + 90. * i as f32, 306., 60., 60.))
            .collect();
        taken.push(HUD);
        let size = Vec2::new(340., 130.);
        let spot = free_spot(size, taken[2], &taken);
        assert_eq!(spot.size(), size);
        assert!(inside(spot), "{spot:?}");
        assert!(free_of(spot, &taken), "{spot:?}");
    }

    #[test]
    fn the_spot_stays_inside_at_every_edge() {
        for x in [0., 450., 900.] {
            for y in [0., 150., 309.] {
                let anchor = rect(x, y, 60., 60.);
                let spot = free_spot(Vec2::new(340., 130.), anchor, &[anchor]);
                assert!(inside(spot), "{anchor:?} {spot:?}");
                assert!(free_of(spot, &[anchor]), "{anchor:?} {spot:?}");
            }
        }
    }

    /// Junto a algo alto, como la compuerta, todos los lugares del costado están igual de cerca:
    /// gana el que queda a su altura media.
    #[test]
    fn beside_something_tall_it_stays_level_with_its_middle() {
        let tall = rect(868., 0., 24., 369.);
        let spot = free_spot(Vec2::new(200., 100.), tall, &[tall]);
        assert!(
            (spot.center().y - tall.center().y).abs() <= GRID,
            "{spot:?}"
        );
    }

    #[test]
    fn without_room_it_takes_a_top_corner() {
        let taken = [rect(0., 0., 660., 369.), rect(660., 40., 300., 329.)];
        let spot = free_spot(Vec2::new(340., 130.), rect(400., 300., 40., 40.), &taken);
        assert_eq!(spot.min, Vec2::new(620., 0.));
    }

    #[test]
    fn a_name_climbs_or_gives_up() {
        let object = rect(400., 300., 40., 40.);
        let size = Vec2::new(60., 17.);
        assert_eq!(
            name_spot(size, object, &[object]),
            Some(rect(390., 279., 60., 17.))
        );
        let low = rect(380., 270., 100., 20.);
        let climbed = name_spot(size, object, &[object, low]).unwrap();
        assert!(climbed.max.y < low.min.y, "{climbed:?}");
        let wall = rect(380., 0., 100., 296.);
        assert_eq!(name_spot(size, object, &[object, wall]), None);
    }

    #[test]
    fn a_name_near_the_edge_is_pushed_inside() {
        let object = rect(0., 300., 20., 20.);
        let spot = name_spot(Vec2::new(100., 17.), object, &[object]).unwrap();
        assert_eq!(spot.min.x, 0.);
    }

    #[test]
    fn an_elbow_joins_both_ends() {
        let from = rect(100., 100., 80., 20.);
        let above = rect(120., 300., 40., 40.);
        assert_eq!(elbow(from, above).len(), 1);
        let aside = rect(500., 300., 40., 40.);
        let pieces = elbow(from, aside);
        assert_eq!(pieces.len(), 2);
        assert!(overlap(pieces[0], pieces[1]) > 0., "{pieces:?}");
        assert_eq!(pieces[1].max.y, aside.min.y);
    }

    #[test]
    fn dashes_stay_inside_the_segment() {
        for segment in [rect(10., 10., 30., 2.), rect(10., 10., 2., 30.)] {
            let dashes = dashes(segment);
            assert_eq!(dashes.len(), 4, "{dashes:?}");
            for d in dashes {
                assert!(d.min.x >= segment.min.x && d.max.x <= segment.max.x);
                assert!(d.min.y >= segment.min.y && d.max.y <= segment.max.y);
            }
        }
    }
}
