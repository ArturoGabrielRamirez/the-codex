//! Objetos con cuerpo físico ([D-156], [D-157], paso B1 del [análisis]): caen por su peso, se apoyan
//! en lo que tengan debajo y en el agua flotan o se hunden.
//!
//! [D-156]: ../../../docs/07-audit/decision-log.md
//! [D-157]: ../../../docs/07-audit/decision-log.md
//! [análisis]: ../../../docs/03-systems/body-material-interaction.md
//!
//! - **Gravedad y soporte:** se apoyan en el piso, en otro objeto sólido o en **arena** (si hay
//!   arena justo bajo la base, descansa encima de ella). Si lo de abajo desaparece, vuelven a caer:
//!   el soporte se vuelve a mirar en cada cuadro, así que no hace falta un vínculo guardado
//!   (opción E del análisis, que queda para cuando haga falta).
//! - **Agua:** la fuerza hacia arriba es `gravedad × (fracción sumergida ÷ densidad)`, con arrastre.
//!   Con densidad menor que 1 flota con esa fracción sumergida; con mayor se hunde hasta el fondo.
//! - **El material no los atraviesa:** como todo `Collider`, la grilla los toma por pared y aparta lo
//!   que tengan adentro. No se hunden en la arena ni los levanta: se asientan sobre ella.
//!
//! Hoy solo caen en vertical: no los empuja nada de costado.

use crate::{
    Velocity, contact,
    movement::{GRAVITY, MAX_FALL_SPEED, MAX_STEP, WATER_DRAG},
    sim_view::SimGrid,
};
use bevy::prelude::*;
use codex_core::{Collider, PhysicalBody, Simulation, Solid};

/// Margen para decidir si un objeto estaba apoyado sobre una cara.
const EPSILON: f32 = 0.01;

pub struct ObjectsPlugin;

impl Plugin for ObjectsPlugin {
    fn build(&self, app: &mut App) {
        // `emerge` va antes de la simulación (`FixedUpdate`), que aparta el material de la caja de
        // un objeto: hay que mirar la arena que tiene adentro antes de que se la lleve.
        app.add_systems(PreUpdate, emerge).add_systems(
            Update,
            (wake, settle.run_if(resource_equals(Simulation::Running))).chain(),
        );
    }
}

/// Un objeto recién creado que aparece **dentro de la arena** (por ejemplo el botón que se crea
/// delante de quien está parado en una pendiente) sube hasta quedar sobre su superficie, en vez de
/// quedarse enterrado en un hueco que le abre la grilla.
fn emerge(
    grid: Option<Res<SimGrid>>,
    mut new: Query<(&mut Transform, &Collider), Added<PhysicalBody>>,
) {
    let Some(grid) = grid else { return };
    for (mut transform, collider) in &mut new {
        let mut pos = transform.translation.truncate();
        // Cada vuelta sube hasta la arena más alta que roza el cuerpo; el tope evita un bucle si la
        // arena llega hasta el techo.
        for _ in 0..60 {
            let touch = contact::sample(&grid.0, pos, collider.half);
            let bottom = pos.y - collider.half.y;
            match touch.support {
                Some(support) if touch.lift_cells > 0 && support > bottom => {
                    pos.y = support + collider.half.y;
                }
                _ => break,
            }
        }
        transform.translation.y = pos.y;
    }
}

/// A todo cuerpo nuevo se le da su velocidad.
fn wake(mut commands: Commands, new: Query<Entity, (Added<PhysicalBody>, Without<Velocity>)>) {
    for entity in &new {
        commands.entity(entity).insert(Velocity::default());
    }
}

/// Una caja del mundo contra la que chocar: (quién, centro, mitad).
type Box2 = (Entity, Vec2, Vec2);

#[allow(clippy::type_complexity)]
fn settle(
    time: Res<Time>,
    grid: Option<Res<SimGrid>>,
    mut bodies: Query<
        (
            Entity,
            &mut Transform,
            &Collider,
            &PhysicalBody,
            &mut Velocity,
            Has<Solid>,
        ),
        Without<crate::grab::Held>,
    >,
    statics: Query<(Entity, &Transform, &Collider), (With<Solid>, Without<PhysicalBody>)>,
) {
    let dt = time.delta_secs().min(MAX_STEP);
    // Cajas con las que chocar: los sólidos quietos y los demás objetos (se actualizan al moverse).
    let mut boxes: Vec<Box2> = statics
        .iter()
        .map(|(e, t, c)| (e, t.translation.truncate(), c.half))
        .collect();
    let mut order: Vec<(Entity, f32)> = bodies
        .iter()
        .map(|(e, t, _, _, _, solid)| {
            if solid {
                boxes.push((e, Vec2::ZERO, Vec2::ZERO));
            }
            (e, t.translation.y)
        })
        .collect();
    // De abajo hacia arriba: lo de abajo se asienta primero y lo de arriba se apoya en ello.
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (e, t, c, _, _, solid) in bodies.iter() {
        if solid && let Some(slot) = boxes.iter_mut().find(|b| b.0 == e) {
            slot.1 = t.translation.truncate();
            slot.2 = c.half;
        }
    }
    for (entity, _) in order {
        let Ok((_, mut transform, collider, body, mut velocity, _)) = bodies.get_mut(entity) else {
            continue;
        };
        let half = collider.half;
        let mut pos = transform.translation.truncate();
        let reach = velocity.0.y.abs() * dt + 1.;
        let around = grid
            .as_ref()
            .map(|g| contact::surroundings(&g.0, pos, half, reach));
        let submerged = around.as_ref().map_or(0., |a| a.submerged);
        // Peso, empuje y arrastre del agua.
        let density = body.density.max(0.05);
        velocity.0.y -= GRAVITY * (1. - submerged / density) * dt;
        if submerged > 0. {
            velocity.0.y *= (1. - WATER_DRAG * submerged * dt).max(0.);
        }
        velocity.0.y = velocity.0.y.max(-MAX_FALL_SPEED);
        let from = pos.y;
        let mut step = velocity.0.y * dt;
        // Cae sobre arena: se frena en su cima en vez de hundirse en ella.
        if step < 0.
            && let Some(gap) = around.as_ref().and_then(|a| a.sand_below)
            && -step >= gap
        {
            step = -gap;
            velocity.0.y = 0.;
        }
        pos.y += step;
        for &(other, center, other_half) in &boxes {
            if other == entity || (pos.x - center.x).abs() >= half.x + other_half.x {
                continue;
            }
            let (bottom, top) = (pos.y - half.y, pos.y + half.y);
            let (other_bottom, other_top) = (center.y - other_half.y, center.y + other_half.y);
            if velocity.0.y <= 0. && bottom < other_top && from - half.y >= other_top - EPSILON {
                // Cae sobre una cara de arriba: se apoya.
                pos.y = other_top + half.y;
                velocity.0.y = 0.;
            } else if velocity.0.y > 0.
                && top > other_bottom
                && from + half.y <= other_bottom + EPSILON
            {
                // Sube contra una cara de abajo (flotando bajo algo): se frena.
                pos.y = other_bottom - half.y;
                velocity.0.y = 0.;
            }
        }
        transform.translation.y = pos.y;
        if let Some(slot) = boxes.iter_mut().find(|b| b.0 == entity) {
            slot.1 = pos;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FLOOR_TOP, SimViewPlugin, WorldPlugin};
    use bevy::time::TimeUpdateStrategy;
    use codex_sim::Cell;
    use std::time::Duration;

    const HALF: Vec2 = Vec2::new(20., 10.);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .add_plugins((
                WorldPlugin,
                SimViewPlugin {
                    width: 320,
                    height: 180,
                    redraw_every_frame: false,
                },
            ));
        app.update();
        // Sala sin materiales ni enemigos que estorben: solo el piso, el pedestal y la caja.
        let (w, h) = {
            let g = &app.world().resource::<SimGrid>().0;
            (g.width(), g.height())
        };
        app.world_mut()
            .resource_mut::<SimGrid>()
            .0
            .fill_rect(0, 0, w, h * 366 / 540, Cell::Empty);
        app
    }

    fn drop_object(app: &mut App, x: f32, y: f32, density: f32) -> Entity {
        app.world_mut()
            .spawn((
                PhysicalBody { density },
                Collider { half: HALF },
                Solid,
                Transform::from_xyz(x, y, 0.),
            ))
            .id()
    }

    fn run(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
        }
    }

    fn y_of(app: &App, e: Entity) -> f32 {
        app.world().get::<Transform>(e).unwrap().translation.y
    }

    /// Columna de la grilla (celdas de 3 px) de una x del mundo.
    fn col(x: f32) -> usize {
        ((x + 480.) / 3.) as usize
    }

    /// Fila de la grilla de una y del mundo.
    fn row(y: f32) -> usize {
        ((270. - y) / 3.) as usize
    }

    #[test]
    fn an_object_falls_and_rests_on_the_floor() {
        let mut app = app();
        let e = drop_object(&mut app, 300., 100., 1.5);
        run(&mut app, 120);
        assert!(
            (y_of(&app, e) - (FLOOR_TOP + HALF.y)).abs() < 1.,
            "{}",
            y_of(&app, e)
        );
        let v = app.world().get::<Velocity>(e).unwrap().0.y;
        assert_eq!(v, 0.);
    }

    #[test]
    fn it_does_not_move_sideways_and_does_not_sink_into_the_floor() {
        let mut app = app();
        let e = drop_object(&mut app, 300., 40., 1.5);
        run(&mut app, 200);
        let t = app.world().get::<Transform>(e).unwrap().translation;
        assert_eq!(t.x, 300.);
        assert!(t.y >= FLOOR_TOP + HALF.y - 0.5);
    }

    #[test]
    fn one_object_lands_on_top_of_another() {
        let mut app = app();
        let low = drop_object(&mut app, 300., 20., 1.5);
        let high = drop_object(&mut app, 300., 120., 1.5);
        run(&mut app, 200);
        assert!((y_of(&app, low) - (FLOOR_TOP + HALF.y)).abs() < 1.);
        assert!(
            (y_of(&app, high) - (FLOOR_TOP + 3. * HALF.y)).abs() < 1.,
            "{}",
            y_of(&app, high)
        );
    }

    #[test]
    fn an_object_rests_on_a_sand_pile_instead_of_sinking_or_lifting() {
        let mut app = app();
        // Pila de arena de 10 celdas de alto (30 px) bajo el objeto.
        {
            let mut g = app.world_mut().resource_mut::<SimGrid>();
            g.0.fill_rect(col(300.) - 12, 112, col(300.) + 12, 122, Cell::Sand);
        }
        let e = drop_object(&mut app, 300., 100., 1.5);
        run(&mut app, 120);
        let y = y_of(&app, e);
        let sand_top = FLOOR_TOP + 30.;
        assert!(
            (y - (sand_top + HALF.y)).abs() < 8.,
            "descansa sobre la arena: y = {y}, cima de la arena = {sand_top}"
        );
        // La arena no entró en el cuerpo.
        let g = &app.world().resource::<SimGrid>().0;
        let inside = g.count_in(
            col(300. - HALF.x),
            row(y + HALF.y),
            col(300. + HALF.x),
            row(y - HALF.y),
            Cell::Sand,
        );
        assert_eq!(inside, 0, "granos dentro del objeto");
    }

    #[test]
    fn on_a_sand_slope_it_rests_on_the_highest_grain_under_it_and_never_inside_the_sand() {
        let mut app = app();
        // Pendiente: 1 celda más de alto cada 2 columnas, de 0 a 20 celdas.
        {
            let mut g = app.world_mut().resource_mut::<SimGrid>();
            for i in 0..40 {
                let height = i / 2;
                g.0.fill_rect(
                    col(300.) - 20 + i,
                    122 - height,
                    col(300.) - 19 + i,
                    122,
                    Cell::Sand,
                );
            }
        }
        let e = drop_object(&mut app, 300., 100., 1.5);
        run(&mut app, 200);
        let y = y_of(&app, e);
        let g = &app.world().resource::<SimGrid>().0;
        let (x0, x1) = (col(300. - HALF.x), col(300. + HALF.x));
        let inside = g.count_in(x0, row(y + HALF.y), x1, row(y - HALF.y), Cell::Sand);
        assert_eq!(inside, 0, "granos dentro del objeto");
        // Fila de la cima más alta de arena bajo su ancho.
        let top_row = g
            .first_row_with(x0, x1, 0, 180, Cell::Sand)
            .expect("hay arena");
        let surface = 270. - top_row as f32 * 3.;
        let bottom = y - HALF.y;
        assert!(
            (bottom - surface).abs() <= 3.5,
            "base {bottom} contra la cima más alta {surface}"
        );
    }

    #[test]
    fn sand_poured_on_top_of_a_resting_object_piles_on_it_and_does_not_move_it() {
        let mut app = app();
        let e = drop_object(&mut app, 300., 100., 1.5);
        run(&mut app, 100);
        let rest = y_of(&app, e);
        {
            let mut g = app.world_mut().resource_mut::<SimGrid>();
            let cells = crate::pour::pour_cells(
                &mut g.0,
                Vec2::new(300., rest + 60.),
                Vec2::new(40., 60.),
                Cell::Sand,
                usize::MAX,
            );
            assert!(cells > 0);
        }
        run(&mut app, 300);
        assert_eq!(y_of(&app, e), rest, "la arena no lo levanta ni lo hunde");
        let g = &app.world().resource::<SimGrid>().0;
        let on_top = g.count_in(
            col(300. - HALF.x),
            row(rest + HALF.y + 30.),
            col(300. + HALF.x),
            row(rest + HALF.y),
            Cell::Sand,
        );
        assert!(on_top > 0, "la arena se apila encima");
    }

    #[test]
    fn an_object_created_inside_a_sand_slope_comes_out_on_its_surface() {
        let mut app = app();
        {
            let mut g = app.world_mut().resource_mut::<SimGrid>();
            for i in 0..60 {
                let height = i / 2;
                g.0.fill_rect(
                    col(300.) - 30 + i,
                    122 - height,
                    col(300.) - 29 + i,
                    122,
                    Cell::Sand,
                );
            }
        }
        // Se crea a media altura de la pendiente, o sea enterrado hasta la mitad.
        let e = drop_object(&mut app, 300., FLOOR_TOP + 22., 1.5);
        run(&mut app, 3);
        let g = &app.world().resource::<SimGrid>().0;
        let y = y_of(&app, e);
        let (x0, x1) = (col(300. - HALF.x), col(300. + HALF.x));
        assert_eq!(
            g.count_in(x0, row(y + HALF.y), x1, row(y - HALF.y), Cell::Sand),
            0,
            "enterrado en y = {y}"
        );
        let top_row = g.first_row_with(x0, x1, 0, 180, Cell::Sand).unwrap();
        let surface = 270. - top_row as f32 * 3.;
        assert!(
            y - HALF.y >= surface - 3.5,
            "base {} bajo la superficie {surface}",
            y - HALF.y
        );
        assert!(
            y - HALF.y <= surface + 12.,
            "y = {y} quedó flotando sobre la pendiente"
        );
    }

    #[test]
    fn when_its_support_disappears_it_falls_again() {
        let mut app = app();
        {
            let mut g = app.world_mut().resource_mut::<SimGrid>();
            g.0.fill_rect(col(300.) - 12, 112, col(300.) + 12, 122, Cell::Sand);
        }
        let e = drop_object(&mut app, 300., 100., 1.5);
        run(&mut app, 120);
        let on_sand = y_of(&app, e);
        assert!(on_sand > FLOOR_TOP + HALF.y + 10.);
        app.world_mut().resource_mut::<SimGrid>().0.fill_rect(
            col(300.) - 12,
            112,
            col(300.) + 12,
            122,
            Cell::Empty,
        );
        run(&mut app, 120);
        assert!(
            (y_of(&app, e) - (FLOOR_TOP + HALF.y)).abs() < 1.,
            "{}",
            y_of(&app, e)
        );
    }

    /// Un estanque de 60 celdas de ancho y 30 de alto sobre el piso, con paredes para que el agua
    /// no se derrame y la superficie se quede quieta.
    fn pond(app: &mut App) {
        let mut g = app.world_mut().resource_mut::<SimGrid>();
        g.0.fill_rect(col(300.) - 31, 70, col(300.) - 30, 122, Cell::Wall);
        g.0.fill_rect(col(300.) + 30, 70, col(300.) + 31, 122, Cell::Wall);
        g.0.fill_rect(col(300.) - 30, 92, col(300.) + 30, 122, Cell::Water);
    }

    #[test]
    fn a_heavy_object_sinks_to_the_bottom_of_the_water() {
        let mut app = app();
        pond(&mut app);
        let e = drop_object(&mut app, 300., 0., 2.5);
        run(&mut app, 250);
        assert!(
            (y_of(&app, e) - (FLOOR_TOP + HALF.y)).abs() < 3.,
            "{}",
            y_of(&app, e)
        );
    }

    #[test]
    fn a_light_object_floats_with_part_of_its_body_under_water() {
        let mut app = app();
        pond(&mut app);
        let e = drop_object(&mut app, 300., -50., 0.5);
        run(&mut app, 400);
        let y = y_of(&app, e);
        // Superficie real del agua, leída de la grilla junto al objeto (el agua sube un poco al
        // desplazarla el cuerpo).
        let surface = {
            let g = &app.world().resource::<SimGrid>().0;
            let r = g
                .first_row_with(col(300.) + 15, col(300.) + 16, 0, 180, Cell::Water)
                .expect("hay agua");
            270. - r as f32 * 3.
        };
        assert!(y > FLOOR_TOP + HALF.y + 20., "no se quedó en el fondo: {y}");
        let submerged = ((surface - (y - HALF.y)) / (2. * HALF.y)).clamp(0., 1.);
        assert!(
            (0.25..=0.75).contains(&submerged),
            "sumergido {submerged:.2} (densidad 0,5), y = {y}"
        );
    }

    #[test]
    fn a_paused_world_freezes_the_objects() {
        let mut app = app();
        let e = drop_object(&mut app, 300., 100., 1.5);
        run(&mut app, 2);
        let before = y_of(&app, e);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        run(&mut app, 60);
        assert_eq!(y_of(&app, e), before);
    }

    #[test]
    fn sand_cannot_fill_the_inside_of_an_object() {
        let mut app = app();
        let e = drop_object(&mut app, 300., 100., 1.5);
        run(&mut app, 120);
        let y = y_of(&app, e);
        // Se derrama arena sobre la caja del objeto: solo entra en las celdas libres.
        let mut g = app.world_mut().resource_mut::<SimGrid>();
        let filled = crate::pour::pour_cells(
            &mut g.0,
            Vec2::new(300., y),
            HALF * 2.,
            Cell::Sand,
            usize::MAX,
        );
        assert_eq!(filled, 0, "no llena un objeto");
    }

    /// Mide el costo de 20 objetos cayendo sobre una pila de arena. Se corre a mano, en release:
    /// `cargo test --release -p codex_world perf_ -- --ignored --nocapture`.
    #[test]
    #[ignore = "medición, se corre a mano en release"]
    fn perf_twenty_objects_falling_on_a_sand_pile() {
        let mut app = app();
        {
            let mut g = app.world_mut().resource_mut::<SimGrid>();
            g.0.fill_rect(col(300.) - 40, 102, col(300.) + 40, 122, Cell::Sand);
        }
        for i in 0..20 {
            drop_object(
                &mut app,
                300. + (i % 5) as f32 * 30. - 60.,
                100. + i as f32 * 25.,
                1.5,
            );
        }
        let start = std::time::Instant::now();
        let frames = 300;
        run(&mut app, frames);
        let per_frame = start.elapsed().as_secs_f64() * 1000. / frames as f64;
        eprintln!("PERF 20 objetos sobre arena: {per_frame:.3} ms por cuadro (presupuesto 15,6)");
    }
}
