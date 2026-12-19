//! El fuego quema al jugador (H3, solo fuego): ver [I-19] y el [health-plan].
//!
//! [I-19]: ../../../docs/07-audit/ideas.md
//! [health-plan]: ../../../docs/06-production/health-plan.md
//!
//! Reglas (provisorias, a ajustar jugando):
//! - Tocar fuego un rato **prende** al jugador (un roce no alcanza). Prendido, pierde vida cada
//!   segundo, y **empeora** mientras siga en el fuego: 1, 2 y hasta 3 cuartos por golpe.
//! - Al salir del fuego sigue ardiendo unos segundos y se apaga solo.
//! - **El agua lo apaga** y lo deja mojado un rato: mojado no prende, igual que la caja de madera.
//!   **La arena que lo cubre también lo apaga.**
//! - El fuego respeta el período sin daño ([D-148](../../../docs/07-audit/decision-log.md)).
//!
//! Todavía no hace nada con el humo, el aceite ni la madera, y el jugador en llamas no prende
//! fuego a su alrededor.

use crate::{contact, sim_view::SimGrid};
use bevy::prelude::*;
use codex_core::{Collider, Damage, Grace, Player, Simulation};

/// Celdas de fuego que tienen que tocar el cuerpo para contar como estar en el fuego.
const MIN_FIRE_CELLS: usize = 2;
/// Segundos seguidos en el fuego hasta prenderse (un roce no prende).
const IGNITE_AFTER: f32 = 0.3;
/// Segundos que sigue ardiendo después de salir del fuego.
const BURN_SECS: f32 = 3.;
/// Segundos entre un daño y el siguiente mientras arde. Igual al período sin daño.
const BURN_TICK: f32 = 1.;
/// Segundos más en el fuego que hacen subir un nivel (hasta [`MAX_INTENSITY`]).
const RAMP_SECS: f32 = 1.5;
const MAX_INTENSITY: u8 = 3;
/// Fracción del cuerpo en agua que lo apaga.
const WATER_PUTS_OUT: f32 = 0.25;
/// Fracción del cuerpo cubierta de arena que lo apaga.
const SAND_PUTS_OUT: f32 = 0.3;
/// Segundos que queda mojado tras salir del agua.
const WET_SECS: f32 = 4.;
/// Cuántas veces más rápido se seca el cuerpo mojado si está en el fuego.
const WET_DRIES_FASTER: f32 = 3.;

/// El jugador está en llamas.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Burning {
    /// Nivel de 1 a 3: cuartos de corazón que quita cada golpe.
    pub intensity: u8,
    left: f32,
    since_hit: f32,
    in_fire: f32,
}

impl Default for Burning {
    fn default() -> Self {
        Self {
            intensity: 1,
            left: BURN_SECS,
            since_hit: 0.,
            in_fire: 0.,
        }
    }
}

/// Segundos que lleva en el fuego sin arder todavía, para que un roce no prenda.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Heat(pub f32);

/// Segundos que le quedan mojado: mojado no se prende.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Wet(pub f32);

pub struct BurningPlugin;

impl Plugin for BurningPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (burn.run_if(resource_equals(Simulation::Running)), tint).chain(),
        );
    }
}

#[allow(clippy::type_complexity)]
fn burn(
    mut commands: Commands,
    time: Res<Time>,
    grid: Option<Res<SimGrid>>,
    mut damage: MessageWriter<Damage>,
    mut player: Query<
        (
            Entity,
            &Transform,
            &Collider,
            &mut Heat,
            &mut Wet,
            Option<&mut Burning>,
            Has<Grace>,
        ),
        With<Player>,
    >,
) {
    let (Some(grid), Ok((entity, transform, collider, mut heat, mut wet, burning, in_grace))) =
        (grid, player.single_mut())
    else {
        return;
    };
    let dt = time.delta_secs();
    let touch = contact::sample(&grid.0, transform.translation.truncate(), collider.half);
    let in_fire = touch.fire >= MIN_FIRE_CELLS;

    if touch.water >= WATER_PUTS_OUT {
        wet.0 = WET_SECS;
    } else if in_fire {
        wet.0 = (wet.0 - dt * WET_DRIES_FASTER).max(0.);
    } else {
        wet.0 = (wet.0 - dt).max(0.);
    }

    // El agua y la arena que lo cubre apagan al jugador y lo enfrían.
    if touch.water >= WATER_PUTS_OUT || touch.sand >= SAND_PUTS_OUT {
        heat.0 = 0.;
        if burning.is_some() {
            commands.entity(entity).remove::<Burning>();
        }
        return;
    }

    let Some(mut burning) = burning else {
        if in_fire && wet.0 <= 0. {
            heat.0 += dt;
        } else {
            heat.0 = (heat.0 - 2. * dt).max(0.);
        }
        if heat.0 >= IGNITE_AFTER {
            heat.0 = 0.;
            commands.entity(entity).insert(Burning::default());
        }
        return;
    };

    if in_fire {
        burning.left = BURN_SECS;
        burning.in_fire += dt;
        burning.intensity = 1 + ((burning.in_fire / RAMP_SECS) as u8).min(MAX_INTENSITY - 1);
    } else {
        burning.in_fire = 0.;
        burning.left -= dt;
    }
    burning.since_hit += dt;
    // El golpe espera a que termine el período sin daño en vez de perderse.
    if burning.since_hit >= BURN_TICK && !in_grace {
        burning.since_hit = 0.;
        damage.write(Damage {
            target: entity,
            quarters: burning.intensity,
        });
    }
    if burning.left <= 0. {
        commands.entity(entity).remove::<Burning>();
    }
}

/// El jugador se ve naranja y vacilante si arde, y azulado si está mojado (no se prende).
fn tint(time: Res<Time>, mut player: Query<(&mut Sprite, Option<&Burning>, &Wet), With<Player>>) {
    let Ok((mut sprite, burning, wet)) = player.single_mut() else {
        return;
    };
    let flicker = (time.elapsed_secs() * 18.).sin() * 0.5 + 0.5;
    let (r, g, b) = match (burning, wet.0 > 0.) {
        (Some(burning), _) => (
            1.,
            0.55 + 0.25 * flicker - 0.1 * burning.intensity as f32,
            0.3,
        ),
        (None, true) => (0.75, 0.88, 1.),
        (None, false) => (1., 1., 1.),
    };
    let alpha = sprite.color.alpha();
    let color = Color::srgba(r, g, b, alpha);
    if sprite.color != color {
        sprite.color = color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PLAYER_HALF;
    use crate::{PLAYER_START, SimViewPlugin, WorldPlugin};
    use bevy::time::TimeUpdateStrategy;
    use codex_core::Health;
    use codex_sim::{Cell, Grid};
    use std::time::Duration;

    /// Qué hay que dibujar cada cuadro junto al jugador, para que el fuego no se apague solo.
    #[derive(Resource, Default)]
    struct Scene {
        fire: bool,
        water: bool,
        sand: bool,
    }

    fn body_cells(grid: &Grid) -> (usize, usize, usize, usize) {
        // 320×180 sobre 960×540: cada celda mide 3 px. Cuerpo de 36×66 centrado en PLAYER_START.
        let col = |x: f32| ((x + 480.) / 3.) as usize;
        let row = |y: f32| ((270. - y) / 3.) as usize;
        let _ = grid;
        (
            col(PLAYER_START.x - 18.),
            row(PLAYER_START.y + PLAYER_HALF.y),
            col(PLAYER_START.x + 18.),
            row(PLAYER_START.y - PLAYER_HALF.y),
        )
    }

    fn paint(mut grid: ResMut<SimGrid>, scene: Res<Scene>) {
        let (x0, y0, x1, y1) = body_cells(&grid.0);
        // Sin fuego en escena se vacía el aire de la sala: la llama no se apaga de golpe sola y,
        // sin esto, un fuego ya pintado se movería hasta el cuerpo.
        let (w, floor) = (grid.0.width(), grid.0.height() * 366 / 540);
        if scene.fire {
            for (a, b) in [(x0 - 1, x0), (x1, x1 + 1)] {
                grid.0.fill_rect(a, y0 + 4, b, y1 - 4, Cell::Fire);
            }
        } else if !scene.water && !scene.sand {
            grid.0.fill_rect(0, 0, w, floor, Cell::Empty);
        }
        if scene.water {
            grid.0.fill_rect(x0, y0, x1, y1, Cell::Water);
        }
        if scene.sand {
            grid.0.fill_rect(x0, y0, x1, y1, Cell::Sand);
        }
    }

    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .init_resource::<Scene>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
            )))
            .add_plugins((
                WorldPlugin,
                SimViewPlugin {
                    width: 320,
                    height: 180,
                    redraw_every_frame: false,
                },
            ))
            .add_systems(First, paint);
        // La demo pone arena y agua lejos del jugador; se deja la sala vacía.
        app.update();
        let (w, h) = {
            let g = &app.world().resource::<SimGrid>().0;
            (g.width(), g.height())
        };
        app.world_mut()
            .resource_mut::<SimGrid>()
            .0
            .fill_rect(0, 0, w, h * 366 / 540, Cell::Empty);
        let player = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<Player>>()
                .single(world)
                .unwrap()
        };
        (app, player)
    }

    fn run(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
        }
    }

    fn set(app: &mut App, f: impl FnOnce(&mut Scene)) {
        f(&mut app.world_mut().resource_mut::<Scene>());
    }

    fn quarters(app: &App, e: Entity) -> u8 {
        app.world().get::<Health>(e).unwrap().quarters
    }

    #[test]
    fn a_graze_does_not_set_the_player_on_fire() {
        let (mut app, e) = app();
        set(&mut app, |s| s.fire = true);
        run(&mut app, 3); // 0,15 s
        set(&mut app, |s| s.fire = false);
        run(&mut app, 20);
        assert!(app.world().get::<Burning>(e).is_none());
        assert_eq!(quarters(&app, e), 12);
    }

    #[test]
    fn staying_in_the_fire_sets_the_player_on_fire_and_hurts_every_second() {
        let (mut app, e) = app();
        set(&mut app, |s| s.fire = true);
        run(&mut app, 10);
        assert!(app.world().get::<Burning>(e).is_some(), "ya está en llamas");
        run(&mut app, 30); // 1,5 s más
        assert!(quarters(&app, e) < 12, "perdió vida: {}", quarters(&app, e));
    }

    #[test]
    fn it_gets_worse_the_longer_the_player_stays_in_the_fire() {
        let (mut app, e) = app();
        set(&mut app, |s| s.fire = true);
        run(&mut app, 12);
        assert_eq!(app.world().get::<Burning>(e).unwrap().intensity, 1);
        run(&mut app, 70); // más de 3 s en el fuego
        assert_eq!(app.world().get::<Burning>(e).unwrap().intensity, 3);
    }

    #[test]
    fn after_leaving_the_fire_it_keeps_burning_a_while_and_then_goes_out() {
        let (mut app, e) = app();
        set(&mut app, |s| s.fire = true);
        run(&mut app, 12);
        set(&mut app, |s| s.fire = false);
        run(&mut app, 30); // 1,5 s fuera
        assert!(app.world().get::<Burning>(e).is_some(), "sigue ardiendo");
        run(&mut app, 40); // 2 s más: pasó el tiempo de arder
        assert!(app.world().get::<Burning>(e).is_none(), "se apagó solo");
    }

    #[test]
    fn water_puts_out_the_fire_and_leaves_the_player_wet() {
        let (mut app, e) = app();
        set(&mut app, |s| s.fire = true);
        run(&mut app, 12);
        assert!(app.world().get::<Burning>(e).is_some());
        set(&mut app, |s| {
            s.fire = false;
            s.water = true;
        });
        run(&mut app, 4);
        assert!(app.world().get::<Burning>(e).is_none(), "el agua lo apagó");
        assert!(app.world().get::<Wet>(e).unwrap().0 > 0.);
    }

    #[test]
    fn a_wet_player_does_not_catch_fire() {
        let (mut app, e) = app();
        set(&mut app, |s| s.water = true);
        run(&mut app, 4);
        set(&mut app, |s| {
            s.water = false;
            s.fire = true;
        });
        run(&mut app, 4); // 0,2 s: todavía mojado
        assert!(app.world().get::<Wet>(e).unwrap().0 > 0.);
        run(&mut app, 8);
        assert!(app.world().get::<Burning>(e).is_none(), "mojado no prende");
    }

    #[test]
    fn the_fire_dries_the_player_so_it_catches_fire_after_a_while() {
        let (mut app, e) = app();
        set(&mut app, |s| s.water = true);
        run(&mut app, 4);
        set(&mut app, |s| {
            s.water = false;
            s.fire = true;
        });
        run(&mut app, 60); // 3 s: se secó con el fuego y prende
        assert!(app.world().get::<Burning>(e).is_some());
    }

    #[test]
    fn sand_covering_the_player_puts_out_the_fire() {
        let (mut app, e) = app();
        set(&mut app, |s| s.fire = true);
        run(&mut app, 12);
        set(&mut app, |s| {
            s.fire = false;
            s.sand = true;
        });
        run(&mut app, 4);
        assert!(
            app.world().get::<Burning>(e).is_none(),
            "la arena lo sofocó"
        );
    }

    #[test]
    fn a_paused_world_does_not_burn_the_player() {
        let (mut app, e) = app();
        set(&mut app, |s| s.fire = true);
        run(&mut app, 12);
        let before = quarters(&app, e);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        run(&mut app, 60);
        assert_eq!(quarters(&app, e), before);
    }

    #[test]
    fn the_player_burns_orange_and_cools_down_after_the_fire() {
        let (mut app, e) = app();
        set(&mut app, |s| s.fire = true);
        run(&mut app, 12);
        let burning = app.world().get::<Sprite>(e).unwrap().color.to_srgba();
        assert!(
            burning.blue < 0.5 && burning.red > 0.9,
            "naranja: {burning:?}"
        );
        set(&mut app, |s| s.fire = false);
        run(&mut app, 80);
        let normal = app.world().get::<Sprite>(e).unwrap().color.to_srgba();
        assert!(normal.blue > 0.95, "ya no arde: {normal:?}");
    }
}
