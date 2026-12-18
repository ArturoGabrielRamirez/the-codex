//! Combustión de los objetos rígidos (S1, paso 4): el fuego y el agua de la grilla actúan sobre
//! ellos según lo que los toca ([D-038]: los objetos rígidos no se simulan celda a celda).
//!
//! Reglas ([materials-matrix]: madera, ignición a 300°, el agua moja y no arde mientras esté mojada):
//! - Cada tick se cuentan las celdas de agua y de fuego que tocan al cuerpo.
//! - El agua lo moja; seco otra vez poco a poco cuando nada lo toca.
//! - El fuego lo calienta, pero mientras esté mojado primero evapora la humedad.
//! - Seco y a 300° o más, arde: suelta llamas a su alrededor y se consume. El agua lo apaga, y la
//!   arena lo sofoca si lo cubre ([materials-matrix]: la arena sofoca el fuego).
//! - Sin combustible, se quema del todo y desaparece.

use bevy::prelude::*;
use codex_sim::Cell;

use crate::{Collider, sim_view::SimGrid, sim_view::body_cells};

/// Temperatura ambiente, en grados del juego.
const AMBIENT: f32 = 20.;
/// Temperatura de ignición de la madera.
const IGNITION: f32 = 300.;
/// Grados que sube por tick por cada celda de fuego que lo toca.
const HEAT_PER_FIRE: f32 = 0.6;
/// Fracción del exceso sobre el ambiente que pierde por tick cuando nada lo calienta.
const COOLING: f32 = 0.01;
/// Humedad máxima.
const MAX_WETNESS: f32 = 100.;
/// Humedad que gana por tick por cada celda de agua que lo toca.
const SOAK_PER_WATER: f32 = 4.;
/// Humedad que pierde por tick al secarse sin que nada lo toque.
const DRY_PER_TICK: f32 = 0.1;
/// Humedad que evapora por tick cada celda de fuego que lo toca.
const EVAPORATE_PER_FIRE: f32 = 0.5;
/// Ticks que arde la madera antes de consumirse (unos 14 s a 64 ticks por segundo).
const WOOD_FUEL: f32 = 900.;
/// Fracción de su contorno que la arena tiene que cubrir para sofocar un objeto en llamas.
/// Propuesta: un tercio.
const SMOTHER_FRACTION: f32 = 1. / 3.;
/// Una de cada tantas celdas libres de su contorno se prende por tick mientras arde.
const FLAME_ODDS: u64 = 5;

/// Objeto rígido que puede mojarse, calentarse y arder.
#[derive(Component, Debug, Clone)]
pub struct Burnable {
    pub temperature: f32,
    pub wetness: f32,
    pub fuel: f32,
    pub burning: bool,
}

impl Burnable {
    /// Un objeto de madera: seco, a temperatura ambiente y con combustible entero.
    pub fn wood() -> Self {
        Self {
            temperature: AMBIENT,
            wetness: 0.,
            fuel: WOOD_FUEL,
            burning: false,
        }
    }
}

/// Aplica a cada cuerpo `Burnable` lo que lo toca en la grilla. Corre antes de cada paso de la
/// simulación, solo con el mundo en marcha.
pub(crate) fn burn(
    mut commands: Commands,
    mut sim: ResMut<SimGrid>,
    mut bodies: Query<(
        Entity,
        &Transform,
        &Collider,
        &mut Burnable,
        Option<&mut Sprite>,
    )>,
) {
    let grid = &mut sim.bypass_change_detection().0;
    for (entity, transform, collider, mut b, sprite) in &mut bodies {
        let (x0, y0, x1, y1) = body_cells(grid, transform, collider);
        let fire = grid.count_around(x0, y0, x1, y1, Cell::Fire) as f32;
        let water = grid.count_around(x0, y0, x1, y1, Cell::Water) as f32;

        let sand = grid.count_around(x0, y0, x1, y1, Cell::Sand) as f32;
        let around = grid.around_len(x0, y0, x1, y1) as f32;
        if b.burning && around > 0. && sand / around >= SMOTHER_FRACTION {
            b.burning = false;
            b.temperature = AMBIENT.max(b.temperature * 0.5);
        }

        if water > 0. {
            b.wetness = (b.wetness + SOAK_PER_WATER * water).min(MAX_WETNESS);
            b.burning = false;
        } else {
            b.wetness = (b.wetness - DRY_PER_TICK).max(0.);
        }

        if b.burning {
            b.temperature = b.temperature.max(IGNITION);
        } else if fire > 0. {
            if b.wetness > 0. {
                b.wetness = (b.wetness - EVAPORATE_PER_FIRE * fire).max(0.);
            } else {
                b.temperature += HEAT_PER_FIRE * fire;
            }
        } else {
            b.temperature -= (b.temperature - AMBIENT) * COOLING;
        }
        if !b.burning && b.wetness <= 0. && b.temperature >= IGNITION {
            b.burning = true;
        }

        if b.burning {
            b.fuel -= 1.;
            grid.spawn_around((x0, y0, x1, y1), Cell::Fire, FLAME_ODDS, false);
            if b.fuel <= 0. {
                commands.entity(entity).despawn();
                continue;
            }
        }
        if let Some(mut sprite) = sprite {
            sprite.color = if b.burning {
                Color::srgb(1., 0.72, 0.55)
            } else if b.wetness > 30. {
                Color::srgb(0.6, 0.72, 0.9)
            } else {
                Color::WHITE
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SimViewPlugin, sim_view::SimGrid};
    use bevy::time::TimeUpdateStrategy;
    use codex_core::Simulation;
    use std::time::Duration;

    /// Cada celda mide 10 px. Piso abajo y una caja de 100 px de lado sobre él, en el medio.
    fn world() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .add_plugins(SimViewPlugin {
                width: 96,
                height: 54,
                redraw_every_frame: false,
            });
        app.world_mut().spawn((
            Transform::from_xyz(0., -170., 0.),
            Collider {
                half: Vec2::new(480., 50.),
            },
        ));
        let crate_ = app
            .world_mut()
            .spawn((
                Transform::from_xyz(0., -70., 0.),
                Collider {
                    half: Vec2::splat(50.),
                },
                Burnable::wood(),
            ))
            .id();
        app.update();
        app.world_mut().resource_mut::<SimGrid>().0 = codex_sim::Grid::new(96, 54);
        (app, crate_)
    }

    /// La caja ocupa las columnas 43 a 52 y las filas 29 a 38. Pone `cell` pegado a su costado
    /// izquierdo, en 4 filas.
    fn touch(app: &mut App, cell: Cell) {
        let mut sim = app.world_mut().resource_mut::<SimGrid>();
        for y in 31..35 {
            sim.0.set(42, y, cell);
        }
    }

    fn state(app: &App, e: Entity) -> Option<Burnable> {
        app.world().get::<Burnable>(e).cloned()
    }

    #[test]
    fn a_dry_crate_next_to_a_fire_ignites_and_burns_away() {
        let (mut app, crate_) = world();
        let mut ignited = false;
        for _ in 0..400 {
            touch(&mut app, Cell::Fire);
            app.update();
            ignited |= state(&app, crate_).is_some_and(|b| b.burning);
            if state(&app, crate_).is_none() {
                break;
            }
        }
        assert!(ignited, "la caja seca tenía que prenderse");
        assert!(state(&app, crate_).is_none(), "y consumirse del todo");
    }

    #[test]
    fn a_crate_touched_by_water_does_not_ignite_next_to_a_fire() {
        let (mut app, crate_) = world();
        for _ in 0..60 {
            // Agua del otro lado, fuego del lado de siempre.
            {
                let mut sim = app.world_mut().resource_mut::<SimGrid>();
                for y in 31..35 {
                    sim.0.set(53, y, Cell::Water);
                }
            }
            touch(&mut app, Cell::Fire);
            app.update();
        }
        let b = state(&app, crate_).unwrap();
        assert!(!b.burning, "mojada, no arde");
        assert!(b.wetness > 0.);
    }

    #[test]
    fn a_wet_crate_dries_and_then_can_ignite() {
        let (mut app, crate_) = world();
        app.world_mut().get_mut::<Burnable>(crate_).unwrap().wetness = MAX_WETNESS;
        for _ in 0..5 {
            touch(&mut app, Cell::Fire);
            app.update();
        }
        let b = state(&app, crate_).unwrap();
        assert!(
            !b.burning && b.wetness < MAX_WETNESS,
            "se está secando con el fuego cerca"
        );
        for _ in 0..400 {
            touch(&mut app, Cell::Fire);
            app.update();
            if state(&app, crate_).is_none_or(|b| b.burning) {
                return;
            }
        }
        panic!("seca, la caja tenía que prenderse");
    }

    #[test]
    fn water_puts_out_a_burning_crate() {
        let (mut app, crate_) = world();
        app.world_mut().get_mut::<Burnable>(crate_).unwrap().burning = true;
        app.update();
        assert!(state(&app, crate_).unwrap().burning);
        {
            let mut sim = app.world_mut().resource_mut::<SimGrid>();
            for y in 31..35 {
                sim.0.set(53, y, Cell::Water);
            }
        }
        app.update();
        assert!(!state(&app, crate_).unwrap().burning);
    }

    #[test]
    fn a_burning_crate_lights_flames_around_itself() {
        let (mut app, crate_) = world();
        app.world_mut().get_mut::<Burnable>(crate_).unwrap().burning = true;
        app.update();
        let sim = app.world().resource::<SimGrid>();
        let fire = sim.0.cells().iter().filter(|c| **c == Cell::Fire).count();
        assert!(fire > 0, "una caja en llamas suelta fuego");
    }

    #[test]
    fn sand_covering_a_burning_crate_smothers_it() {
        let (mut app, crate_) = world();
        app.world_mut().get_mut::<Burnable>(crate_).unwrap().burning = true;
        app.update();
        assert!(state(&app, crate_).unwrap().burning);
        {
            // Arena sobre toda la tapa de la caja (fila 28), un cuarto de su contorno, y un lado.
            let mut sim = app.world_mut().resource_mut::<SimGrid>();
            for x in 43..53 {
                sim.0.set(x, 28, Cell::Sand);
            }
            for y in 29..39 {
                sim.0.set(42, y, Cell::Sand);
            }
        }
        app.update();
        assert!(
            !state(&app, crate_).unwrap().burning,
            "cubierta de arena, se apaga"
        );
    }
}
