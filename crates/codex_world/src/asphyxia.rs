//! Asfixia con un medidor de aire ([D-152]): el agua o la arena sobre la cabeza van agotando el
//! aire del jugador; sin aire pierde vida, como con el fuego, hasta volver a respirar.
//!
//! [D-152]: ../../../docs/07-audit/decision-log.md
//!
//! - El medidor **aparece solo cuando falta aire** (bajo la vida, arriba a la izquierda) y se
//!   esconde al llenarse. Mientras falta, un filtro azul leve cubre la pantalla.
//! - Tapan el aire el agua y la arena sobre la **cabeza** (no el cuerpo): con el agua al pecho se
//!   respira. El humo todavía no cuenta, y hasta que haya oxígeno en la simulación "falta aire" se
//!   mide con las celdas de la cabeza ([I-18](../../../docs/07-audit/ideas.md)).
//! - Sin aire, 1 cuarto de corazón por segundo, y el golpe espera a que termine el período sin daño
//!   ([D-148](../../../docs/07-audit/decision-log.md)), como el fuego.

use crate::{contact, enemies::Body, sim_view::SimGrid};
use bevy::prelude::*;
use codex_core::{Collider, Damage, Grace, Player, Simulation};

/// Segundos de aire con la cabeza tapada.
pub const AIR_SECS: f32 = 8.;
/// Cuántas veces más rápido se llena el aire que lo que tarda en agotarse.
const REFILL_FACTOR: f32 = 4.;
/// Fracción de la cabeza tapada a partir de la cual no se respira.
const COVERED_AT: f32 = 0.5;
/// Segundos entre un daño y el siguiente sin aire. Igual al período sin daño.
const SUFFOCATE_TICK: f32 = 1.;
/// Cuartos de corazón que quita cada golpe sin aire.
const SUFFOCATE_QUARTERS: u8 = 1;
/// Por debajo de esta fracción de aire, el medidor se pone rojo.
const LOW_AIR: f32 = 0.25;
/// Opacidad máxima del filtro azul, con el aire agotado.
const FILTER_MAX_ALPHA: f32 = 0.3;

const BAR_W: f32 = 120.;
const BAR_H: f32 = 12.;
/// Debajo de la fila de Energy, que termina en 66 px.
const BAR_TOP: f32 = 70.;
const OUTLINE: Color = Color::srgb(0.424, 0.443, 0.537);
const TRACK: Color = Color::srgb(0.122, 0.133, 0.2);
const AIR_COLOR: Color = Color::srgb(0.37, 0.7, 0.9);
const LOW_COLOR: Color = Color::srgb(0.85, 0.31, 0.36);

/// El aire que le queda a quien respira: el jugador y los enemigos orgánicos. Quien no lo tiene no
/// se asfixia.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Air {
    pub left: f32,
    /// Segundos de aire con la cabeza tapada.
    max: f32,
    since_hit: f32,
}

impl Default for Air {
    fn default() -> Self {
        Self::with_secs(AIR_SECS)
    }
}

impl Air {
    /// Aire para `secs` segundos con la cabeza tapada.
    pub fn with_secs(secs: f32) -> Self {
        Self {
            left: secs,
            max: secs,
            since_hit: 0.,
        }
    }

    /// Fracción de aire que queda, de 0 a 1.
    pub fn fraction(&self) -> f32 {
        (self.left / self.max).clamp(0., 1.)
    }

    fn is_full(&self) -> bool {
        self.left >= self.max
    }

    /// Avanza `dt` con la cabeza tapada o no. Devuelve `true` si toca el golpe por falta de aire:
    /// espera a que termine el período sin daño en vez de perderse.
    fn breathe(&mut self, covered: bool, dt: f32, in_grace: bool) -> bool {
        if covered {
            self.left = (self.left - dt).max(0.);
        } else {
            self.left = (self.left + dt * REFILL_FACTOR).min(self.max);
            self.since_hit = 0.;
        }
        if self.left > 0. {
            self.since_hit = 0.;
            return false;
        }
        self.since_hit += dt;
        if self.since_hit >= SUFFOCATE_TICK && !in_grace {
            self.since_hit = 0.;
            return true;
        }
        false
    }
}

pub struct AsphyxiaPlugin;

impl Plugin for AsphyxiaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud).add_systems(
            Update,
            (
                (breathe, breathe_enemies).run_if(resource_equals(Simulation::Running)),
                show_hud,
            )
                .chain(),
        );
    }
}

#[allow(clippy::type_complexity)]
/// Gasta el aire con la cabeza tapada, lo llena al respirar y, sin aire, hace daño.
fn breathe(
    time: Res<Time>,
    grid: Option<Res<SimGrid>>,
    mut damage: MessageWriter<Damage>,
    mut player: Query<(Entity, &Transform, &Collider, &mut Air, Has<Grace>), With<Player>>,
) {
    let (Some(grid), Ok((entity, transform, collider, mut air, in_grace))) =
        (grid, player.single_mut())
    else {
        return;
    };
    let touch = contact::sample(&grid.0, transform.translation.truncate(), collider.half);
    let covered = touch.head_covered >= COVERED_AT;
    if air.breathe(covered, time.delta_secs(), in_grace) {
        damage.write(Damage {
            target: entity,
            quarters: SUFFOCATE_QUARTERS,
        });
    }
}

/// Lo mismo para los enemigos que respiran (D-177): con la cabeza bajo el agua o enterrados se
/// quedan sin aire de a poco y pierden vida. Naranjoso flota con los ojos sobre el agua, así que
/// solo le pasa si se sumerge a buscar al jugador o la arena la cubre.
#[allow(clippy::type_complexity)]
fn breathe_enemies(
    time: Res<Time>,
    grid: Option<Res<SimGrid>>,
    mut damage: MessageWriter<Damage>,
    mut breathers: Query<(Entity, &Transform, &Body, &mut Air, Has<Grace>), Without<Player>>,
) {
    let Some(grid) = grid else {
        return;
    };
    for (entity, transform, body, mut air, in_grace) in &mut breathers {
        let touch = contact::sample(&grid.0, transform.translation.truncate(), body.half);
        let covered = touch.head_covered >= COVERED_AT;
        if air.breathe(covered, time.delta_secs(), in_grace) {
            damage.write(Damage {
                target: entity,
                quarters: SUFFOCATE_QUARTERS,
            });
        }
    }
}

/// La barra de aire.
#[derive(Component)]
struct AirBar;

/// El relleno de la barra, que se acorta con el aire.
#[derive(Component)]
struct AirFill;

/// El filtro azul de pantalla.
#[derive(Component)]
struct AirFilter;

fn spawn_hud(mut commands: Commands) {
    commands
        .spawn((
            AirBar,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.),
                top: Val::Px(BAR_TOP),
                width: Val::Px(BAR_W),
                height: Val::Px(BAR_H),
                padding: UiRect::all(Val::Px(2.)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(OUTLINE),
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(TRACK),
            ))
            .with_children(|track| {
                track.spawn((
                    AirFill,
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    BackgroundColor(AIR_COLOR),
                ));
            });
        });
    commands.spawn((
        AirFilter,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            display: Display::None,
            ..default()
        },
        BackgroundColor(Color::srgba(0.1, 0.3, 0.55, 0.)),
        // Por debajo del fundido de la muerte (1000), por encima de lo demás.
        GlobalZIndex(900),
    ));
}

#[allow(clippy::type_complexity)]
/// Muestra el medidor y el filtro solo mientras falta aire.
fn show_hud(
    player: Query<&Air, With<Player>>,
    mut bar: Query<&mut Node, (With<AirBar>, Without<AirFill>, Without<AirFilter>)>,
    mut fill: Query<(&mut Node, &mut BackgroundColor), (With<AirFill>, Without<AirFilter>)>,
    mut filter: Query<(&mut Node, &mut BackgroundColor), (With<AirFilter>, Without<AirFill>)>,
) {
    let Ok(air) = player.single() else { return };
    let lacking = !air.is_full();
    let display = if lacking {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut bar {
        if node.display != display {
            node.display = display;
        }
    }
    for (mut node, mut color) in &mut fill {
        node.width = Val::Percent(air.fraction() * 100.);
        color.0 = if air.fraction() < LOW_AIR {
            LOW_COLOR
        } else {
            AIR_COLOR
        };
    }
    for (mut node, mut color) in &mut filter {
        if node.display != display {
            node.display = display;
        }
        color.0.set_alpha((1. - air.fraction()) * FILTER_MAX_ALPHA);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PLAYER_HALF;
    use crate::{PLAYER_START, SimViewPlugin, WorldPlugin};
    use bevy::time::TimeUpdateStrategy;
    use codex_core::Health;
    use codex_sim::Cell;
    use std::time::Duration;

    /// Qué se dibuja cada cuadro en la sala, a la altura del jugador (celdas de 3 px).
    #[derive(Resource, Default)]
    struct Scene {
        /// Agua desde el pecho hacia abajo: no tapa la cabeza.
        chest_water: bool,
        /// Agua sobre toda la altura del cuerpo: tapa la cabeza.
        head_water: bool,
    }

    fn rows() -> (usize, usize, usize, usize) {
        let col = |x: f32| ((x + 480.) / 3.) as usize;
        let row = |y: f32| ((270. - y) / 3.) as usize;
        (
            col(PLAYER_START.x - 150.),
            row(PLAYER_START.y + PLAYER_HALF.y),
            col(PLAYER_START.x + 150.),
            row(PLAYER_START.y - PLAYER_HALF.y),
        )
    }

    fn paint(mut grid: ResMut<SimGrid>, scene: Res<Scene>) {
        let (x0, y0, x1, y1) = rows();
        let floor = grid.0.height() * 366 / 540;
        let w = grid.0.width();
        grid.0.fill_rect(0, 0, w, floor, Cell::Empty);
        if scene.chest_water {
            grid.0.fill_rect(x0, y0 + 10, x1, y1, Cell::Water);
        }
        if scene.head_water {
            grid.0
                .fill_rect(x0, y0.saturating_sub(30), x1, y1, Cell::Water);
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
                100,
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
        app.update();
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

    fn air(app: &App, e: Entity) -> f32 {
        app.world().get::<Air>(e).unwrap().left
    }

    fn quarters(app: &App, e: Entity) -> u8 {
        app.world().get::<Health>(e).unwrap().quarters
    }

    fn display(app: &mut App) -> (Display, Display) {
        let world = app.world_mut();
        let bar = world
            .query_filtered::<&Node, With<AirBar>>()
            .single(world)
            .unwrap()
            .display;
        let filter = world
            .query_filtered::<&Node, With<AirFilter>>()
            .single(world)
            .unwrap()
            .display;
        (bar, filter)
    }

    #[test]
    fn with_free_air_the_meter_stays_full_and_hidden() {
        let (mut app, e) = app();
        run(&mut app, 30);
        assert_eq!(air(&app, e), AIR_SECS);
        assert_eq!(display(&mut app), (Display::None, Display::None));
        assert_eq!(quarters(&app, e), 12);
    }

    #[test]
    fn the_bar_sits_below_the_energy() {
        let (mut app, _) = app();
        let world = app.world_mut();
        let node = world
            .query_filtered::<&Node, With<AirBar>>()
            .single(world)
            .unwrap();
        assert_eq!(node.top, Val::Px(70.));
    }

    #[test]
    fn water_at_the_chest_does_not_cost_air() {
        let (mut app, e) = app();
        set(&mut app, |s| s.chest_water = true);
        run(&mut app, 40);
        assert_eq!(air(&app, e), AIR_SECS, "con la cabeza afuera se respira");
    }

    #[test]
    fn a_covered_head_spends_air_and_shows_the_meter_and_the_filter() {
        let (mut app, e) = app();
        set(&mut app, |s| s.head_water = true);
        run(&mut app, 20); // 2 s
        let left = air(&app, e);
        assert!((left - (AIR_SECS - 2.)).abs() < 0.3, "aire: {left}");
        assert_eq!(display(&mut app), (Display::Flex, Display::Flex));
        let world = app.world_mut();
        let alpha = world
            .query_filtered::<&BackgroundColor, With<AirFilter>>()
            .single(world)
            .unwrap()
            .0
            .alpha();
        assert!(
            alpha > 0.03 && alpha < FILTER_MAX_ALPHA,
            "filtro leve: {alpha}"
        );
    }

    #[test]
    fn without_air_it_hurts_a_quarter_every_second_until_it_can_breathe() {
        let (mut app, e) = app();
        set(&mut app, |s| s.head_water = true);
        run(&mut app, 80); // el aire se agota a los 8 s
        assert_eq!(quarters(&app, e), 12, "todavía le queda aire");
        run(&mut app, 35); // 3,5 s sin aire
        let hurt = 12 - quarters(&app, e);
        assert!((2..=4).contains(&hurt), "cuartos perdidos: {hurt}");
        set(&mut app, |s| s.head_water = false);
        run(&mut app, 20);
        let kept = quarters(&app, e);
        run(&mut app, 30);
        assert_eq!(quarters(&app, e), kept, "al respirar deja de dañar");
    }

    #[test]
    fn surfacing_refills_the_air_faster_than_it_ran_out_and_hides_the_meter() {
        let (mut app, e) = app();
        set(&mut app, |s| s.head_water = true);
        run(&mut app, 40); // 4 s: quedan ~4
        set(&mut app, |s| s.head_water = false);
        run(&mut app, 10); // 1 s: se llenan 4
        assert_eq!(air(&app, e), AIR_SECS);
        assert_eq!(display(&mut app), (Display::None, Display::None));
    }

    #[test]
    fn a_paused_world_does_not_spend_air() {
        let (mut app, e) = app();
        set(&mut app, |s| s.head_water = true);
        run(&mut app, 10);
        let before = air(&app, e);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        run(&mut app, 40);
        assert_eq!(air(&app, e), before);
    }

    #[test]
    fn dying_by_suffocation_restores_the_air_on_respawn() {
        let (mut app, e) = app();
        set(&mut app, |s| s.head_water = true);
        // Con la vida al mínimo se muere en cuanto falte el aire.
        app.world_mut().get_mut::<Health>(e).unwrap().quarters = 1;
        run(&mut app, 100); // se agota a los 8 s y muere al segundo siguiente
        set(&mut app, |s| s.head_water = false);
        run(&mut app, 40); // fundido y reaparición
        let health = app.world().get::<Health>(e).unwrap();
        assert_eq!(health.quarters, health.max, "reapareció con la vida llena");
        assert_eq!(air(&app, e), AIR_SECS);
    }
}
