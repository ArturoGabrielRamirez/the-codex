//! El chorro de volcar ([D-193](../../../docs/07-audit/decision-log.md#d-193)): la grilla no tiene
//! velocidad, así que lo que sale del recipiente vuela como gotas sueltas, con impulso y gravedad, y
//! cada una se vuelve una celda al tocar algo. Desde ahí manda la simulación (D-004). Ninguna se
//! pierde: aterriza en el último lugar libre de su camino o, si está ocupado, en el primero libre
//! hacia arriba.

use crate::RoomObject;
use crate::pour::cell_of;
use crate::sim_view::{SCENE, SimGrid};
use bevy::prelude::*;
use codex_core::{PourMaterial, SpawnMaterial};
use codex_sim::{Cell, Grid};

/// Gravedad de las gotas, en px/s²: la del hueso del Esqueleto, para que el arco se lea.
const DROP_GRAVITY: f32 = 900.;
/// Tamaño con que se dibuja una gota: una celda de la grilla (3 px).
const DROP_SIZE: f32 = 3.;
/// Cuánto varía la velocidad de una gota a otra (±15 %), para que el chorro se abra.
const SPREAD: f32 = 0.15;

/// Una gota en el aire: qué celda va a ser y con qué velocidad vuela.
#[derive(Component, Debug)]
pub(crate) struct FlyingDrop {
    cell: Cell,
    velocity: Vec2,
}

/// Larga las gotas de un pedido con velocidad: tantas como `max_drops`, desde el centro de la caja.
pub(crate) fn launch(commands: &mut Commands, request: &SpawnMaterial, cell: Cell) {
    let color = drop_color(request.material);
    // Una mano pegada al borde queda fuera de la grilla: las gotas arrancan dentro, así la primera
    // muestra cae en una celda libre y ninguna se atasca afuera (D-193).
    let half = DROP_SIZE / 2.;
    let x = request
        .center
        .x
        .clamp(-SCENE.x / 2. + half, SCENE.x / 2. - half);
    let start = Vec2::new(x, request.center.y);
    for i in 0..request.max_drops {
        let velocity = request.velocity * (1. + SPREAD * jitter(i));
        commands.spawn((
            FlyingDrop { cell, velocity },
            RoomObject,
            Sprite::from_color(color, Vec2::splat(DROP_SIZE)),
            Transform::from_translation(start.extend(3.)),
        ));
    }
}

/// Un número fijo entre -1 y 1 por gota: el chorro se abre igual cada vez, sin azar.
fn jitter(i: u16) -> f32 {
    let k = (u32::from(i) * 7919) % 31;
    k as f32 / 15. - 1.
}

fn drop_color(material: PourMaterial) -> Color {
    let [r, g, b, a] = cell_of(material).color(0, 0);
    Color::srgba_u8(r, g, b, a)
}

/// Mueve las gotas y las vuelve celdas cuando tocan algo. Corre solo con el mundo andando.
pub(crate) fn fly_drops(
    mut commands: Commands,
    time: Res<Time>,
    mut grid: ResMut<SimGrid>,
    mut drops: Query<(Entity, &mut FlyingDrop, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut drop, mut transform) in &mut drops {
        drop.velocity.y -= DROP_GRAVITY * dt;
        let from = transform.translation.truncate();
        let to = from + drop.velocity * dt;
        match travel(&grid.0, from, to) {
            Travel::Flying => transform.translation = to.extend(transform.translation.z),
            Travel::Lands(x, y) => {
                grid.0.set(x, y, drop.cell);
                commands.entity(entity).despawn();
            }
            // Todo ocupado hasta arriba: espera en el aire a que se haga lugar.
            Travel::Stuck => {}
        }
    }
}

enum Travel {
    Flying,
    Lands(usize, usize),
    Stuck,
}

/// Recorre el camino de `from` a `to` de a medio celda y dice si la gota sigue volando o dónde
/// aterriza.
fn travel(grid: &Grid, from: Vec2, to: Vec2) -> Travel {
    let step = DROP_SIZE / 2.;
    let samples = ((to - from).length() / step).ceil().max(1.) as usize;
    let mut last_free = None;
    for k in 0..=samples {
        let at = from.lerp(to, k as f32 / samples as f32);
        match cell_at(grid, at) {
            // Por encima de la grilla sigue volando: la gravedad la trae de vuelta.
            Spot::Above => {}
            Spot::Free(x, y) => last_free = Some((x, y)),
            Spot::Blocked(x, y) => {
                return match last_free {
                    Some((fx, fy)) => Travel::Lands(fx, fy),
                    None => free_above(grid, x, y),
                };
            }
            Spot::Outside => {
                return match last_free {
                    Some((fx, fy)) => Travel::Lands(fx, fy),
                    None => Travel::Stuck,
                };
            }
        }
    }
    Travel::Flying
}

enum Spot {
    Above,
    Free(usize, usize),
    Blocked(usize, usize),
    Outside,
}

fn cell_at(grid: &Grid, at: Vec2) -> Spot {
    let (w, h) = (grid.width() as f32, grid.height() as f32);
    let x = ((at.x + SCENE.x / 2.) / SCENE.x * w).floor();
    let y = ((SCENE.y / 2. - at.y) / SCENE.y * h).floor();
    if x < 0. || x >= w || y >= h {
        return Spot::Outside;
    }
    if y < 0. {
        return Spot::Above;
    }
    let (x, y) = (x as usize, y as usize);
    if grid.get(x, y) == Cell::Empty {
        Spot::Free(x, y)
    } else {
        Spot::Blocked(x, y)
    }
}

/// El primer lugar libre hacia arriba de una celda ocupada, si hay uno.
fn free_above(grid: &Grid, x: usize, y: usize) -> Travel {
    (0..y)
        .rev()
        .find(|&up| grid.get(x, up) == Cell::Empty)
        .map_or(Travel::Stuck, |up| Travel::Lands(x, up))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pour::pour_requests;
    use bevy::time::TimeUpdateStrategy;
    use codex_core::{MaterialPoured, PourOrigin, Simulation, SpawnMaterial};
    use codex_sim::Cell;
    use std::time::Duration;

    /// Una grilla de 320×180 con piso de pared en las dos últimas filas.
    fn room() -> Grid {
        let mut grid = Grid::new(320, 180);
        grid.fill_rect(0, 178, 320, 180, Cell::Wall);
        grid
    }

    fn app(grid: Grid) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .init_resource::<Simulation>()
            .add_message::<SpawnMaterial>()
            .add_message::<MaterialPoured>()
            .insert_resource(SimGrid(grid))
            .add_systems(
                Update,
                (
                    pour_requests,
                    fly_drops.run_if(resource_equals(Simulation::Running)),
                )
                    .chain(),
            );
        app.update();
        app
    }

    fn launch(app: &mut App, drops: u16) {
        app.world_mut().write_message(SpawnMaterial {
            center: Vec2::ZERO,
            size: Vec2::splat(6.),
            material: PourMaterial::Water,
            max_drops: drops,
            origin: PourOrigin::Hand,
            velocity: Vec2::new(120., 40.),
        });
    }

    fn water(app: &App) -> usize {
        app.world()
            .resource::<SimGrid>()
            .0
            .cells()
            .iter()
            .filter(|c| **c == Cell::Water)
            .count()
    }

    fn flying(app: &mut App) -> Vec<Vec2> {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<FlyingDrop>>()
            .iter(world)
            .map(|t| t.translation.truncate())
            .collect()
    }

    fn answers(app: &mut App) -> Vec<MaterialPoured> {
        app.world_mut()
            .resource_mut::<Messages<MaterialPoured>>()
            .drain()
            .collect()
    }

    #[test]
    fn a_pour_from_beside_the_right_wall_still_lands_in_the_grid() {
        // La mano pegada a la pared derecha queda fuera de la grilla: ninguna gota se atasca.
        let mut app = app(room());
        app.world_mut().write_message(SpawnMaterial {
            center: Vec2::new(SCENE.x / 2. + 6., 0.),
            size: Vec2::splat(6.),
            material: PourMaterial::Water,
            max_drops: 20,
            origin: PourOrigin::Hand,
            velocity: Vec2::new(120., 40.),
        });
        for _ in 0..60 {
            app.update();
        }
        assert!(
            flying(&mut app).is_empty(),
            "ninguna se queda atascada afuera"
        );
        assert_eq!(water(&app), 20, "todas aterrizaron en la grilla");
    }

    #[test]
    fn drops_land_on_a_solid_floor_not_inside_it() {
        let mut grid = Grid::new(320, 180);
        grid.add_solid(0, 170, 320, 180);
        let mut app = app(grid);
        launch(&mut app, 10);
        for _ in 0..60 {
            app.update();
        }
        assert!(flying(&mut app).is_empty(), "todas aterrizaron");
        let grid = &app.world().resource::<SimGrid>().0;
        let inside = (170..180)
            .flat_map(|y| (0..320).map(move |x| (x, y)))
            .filter(|&(x, y)| grid.get(x, y) == Cell::Water)
            .count();
        assert_eq!(inside, 0, "ninguna entra en el sólido");
        assert_eq!(water(&app), 10);
    }

    #[test]
    fn a_launch_answers_at_once_and_leaves_the_grid_untouched() {
        let mut app = app(room());
        launch(&mut app, 20);
        app.update();
        assert_eq!(
            answers(&mut app),
            [MaterialPoured {
                material: PourMaterial::Water,
                drops: 20,
                origin: PourOrigin::Hand,
            }]
        );
        assert_eq!(water(&app), 0, "todavía están en el aire");
        assert_eq!(flying(&mut app).len(), 20);
    }

    #[test]
    fn launched_drops_fly_forward_and_fall() {
        let mut app = app(room());
        launch(&mut app, 10);
        for _ in 0..4 {
            app.update();
        }
        let drops = flying(&mut app);
        assert_eq!(drops.len(), 10);
        for drop in drops {
            assert!(drop.x > 10., "salen con impulso hacia adelante: {drop}");
            assert!(drop.y < 0., "la gravedad los curva hacia abajo: {drop}");
        }
    }

    #[test]
    fn every_launched_drop_becomes_a_cell_and_none_is_lost() {
        let mut grid = room();
        // Un charco ya en el piso donde caen: las gotas se apilan encima.
        grid.fill_rect(150, 170, 200, 178, Cell::Water);
        let before = grid.cells().iter().filter(|c| **c == Cell::Water).count();
        let mut app = app(grid);
        launch(&mut app, 50);
        for _ in 0..60 {
            app.update();
        }
        assert!(flying(&mut app).is_empty(), "todas aterrizaron");
        assert_eq!(water(&app), before + 50, "ninguna se perdió ni se creó");
    }

    #[test]
    fn drops_wait_in_the_air_while_paused() {
        let mut app = app(room());
        launch(&mut app, 5);
        app.update();
        let still = flying(&mut app);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(flying(&mut app), still);
    }

    #[test]
    fn flying_drops_go_with_the_room() {
        let mut app = app(room());
        launch(&mut app, 3);
        app.update();
        let world = app.world_mut();
        let in_room = world
            .query_filtered::<(), (With<FlyingDrop>, With<RoomObject>)>()
            .iter(world)
            .count();
        assert_eq!(in_room, 3);
    }

    #[test]
    fn a_div_without_velocity_still_fills_its_box_at_once() {
        let mut app = app(room());
        app.world_mut().write_message(SpawnMaterial {
            center: Vec2::ZERO,
            size: Vec2::splat(48.),
            material: PourMaterial::Water,
            max_drops: 256,
            origin: PourOrigin::Div,
            velocity: Vec2::ZERO,
        });
        app.update();
        assert_eq!(water(&app), 256);
        assert!(flying(&mut app).is_empty());
    }
}
