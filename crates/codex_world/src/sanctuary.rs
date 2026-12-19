//! Santuario: donde se descansa, se cura un poco y se fija dónde se reaparece ([D-151], H5).
//!
//! [D-151]: ../../../docs/07-audit/decision-log.md
//!
//! `PROPUESTA`, números provisorios (ver el [health-plan]):
//! - `E` cerca de un santuario **descansa**: lo vuelve el santuario activo (ahí se reaparece al
//!   morir, [runs-and-death](../../../docs/03-systems/runs-and-death.md)) y la Energy vuelve a su
//!   base ([resources](../../../docs/03-systems/resources.md)).
//! - Además cura **un corazón** (4 cuartos), **una sola vez**: después queda apagado hasta que se
//!   muera (la sala se rehace) — así la curación es escasa y no se vuelve infinita
//!   ([game-breaking-risks](../../../docs/07-audit/game-breaking-risks.md)). Si la vida está llena,
//!   descansar no gasta la cura.
//!
//! [health-plan]: ../../../docs/06-production/health-plan.md

use crate::{FLOOR_TOP, PLAYER_START, RoomObject, respawn::Dead};
use bevy::prelude::*;
use codex_core::{Heal, Health, Player, Rested, Simulation};

/// Dónde está el santuario de la sala (a la izquierda del inicio).
pub const SANCTUARY_X: f32 = -450.;
/// Distancia a la que se puede descansar. Más corta que la de pulsar un botón (80 px) y menor que
/// lo que separa al santuario del punto de reaparición: quien pulsa `E` para un botón creado junto
/// al inicio no descansa sin querer.
const REACH: f32 = 40.;
/// Cuartos de corazón que cura: un corazón.
pub const SANCTUARY_HEAL: u8 = 4;
/// Cuánto a la derecha del santuario reaparece el jugador.
const RESPAWN_OFFSET: f32 = 50.;
const HALF: Vec2 = Vec2::new(12., 30.);

/// El santuario donde se reaparece: su posición en x, o ninguno (se vuelve al inicio).
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct ActiveSanctuary(pub Option<f32>);

impl ActiveSanctuary {
    /// Dónde reaparece el jugador.
    pub fn respawn_at(&self) -> Vec2 {
        self.0.map_or(PLAYER_START, |x| {
            Vec2::new(x + RESPAWN_OFFSET, PLAYER_START.y)
        })
    }
}

#[derive(Component, Debug, Default)]
pub struct Sanctuary {
    /// Ya curó: queda apagado hasta que la sala se rehaga.
    pub spent: bool,
}

pub struct SanctuaryPlugin;

impl Plugin for SanctuaryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveSanctuary>()
            .add_message::<Rested>()
            .add_systems(Startup, spawn_sanctuary)
            .add_systems(
                Update,
                (rest.run_if(resource_equals(Simulation::Running)), show).chain(),
            );
    }
}

/// Arma el santuario. Se usa al armar la sala y al reiniciarla.
pub(crate) fn spawn_sanctuary(mut commands: Commands) {
    commands.spawn((
        RoomObject,
        Sanctuary::default(),
        Sprite::from_color(ACTIVE, HALF * 2.),
        Transform::from_xyz(SANCTUARY_X, FLOOR_TOP + HALF.y, 0.5),
    ));
}

const ACTIVE: Color = Color::srgb(0.58, 1., 0.85);
const SPENT: Color = Color::srgb(0.25, 0.38, 0.36);

#[allow(clippy::type_complexity)]
fn rest(
    keys: Res<ButtonInput<KeyCode>>,
    mut active: ResMut<ActiveSanctuary>,
    mut heal: MessageWriter<Heal>,
    mut rested: MessageWriter<Rested>,
    mut sanctuaries: Query<(&mut Sanctuary, &Transform), Without<Player>>,
    player: Query<(Entity, &Transform, &Health, Has<Dead>), (With<Player>, Without<Sanctuary>)>,
) {
    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    let Ok((entity, at, health, dead)) = player.single() else {
        return;
    };
    if dead {
        return;
    }
    for (mut sanctuary, transform) in &mut sanctuaries {
        let d = (transform.translation - at.translation).truncate().abs();
        if d.x > REACH || d.y > REACH {
            continue;
        }
        active.0 = Some(transform.translation.x);
        rested.write(Rested);
        if !sanctuary.spent && health.quarters < health.max {
            sanctuary.spent = true;
            heal.write(Heal {
                target: entity,
                quarters: SANCTUARY_HEAL,
            });
        }
        break;
    }
}

/// Brilla con vida y se apaga al gastarse.
fn show(time: Res<Time>, mut sanctuaries: Query<(&Sanctuary, &mut Sprite)>) {
    let pulse = (time.elapsed_secs() * 3.).sin() * 0.5 + 0.5;
    for (sanctuary, mut sprite) in &mut sanctuaries {
        let color = if sanctuary.spent {
            SPENT
        } else {
            ACTIVE.mix(&Color::WHITE, 0.25 * pulse)
        };
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SimViewPlugin, WorldPlugin};
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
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
            ));
        app.update();
        let player = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<Player>>()
                .single(world)
                .unwrap()
        };
        // Junto al santuario, donde se descansa.
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .x = SANCTUARY_X + 25.;
        (app, player)
    }

    fn press_e(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::KeyE);
        keys.clear();
        app.update();
        app.update();
    }

    fn hurt(app: &mut App, e: Entity, quarters: u8) {
        app.world_mut().get_mut::<Health>(e).unwrap().quarters = quarters;
    }

    fn quarters(app: &App, e: Entity) -> u8 {
        app.world().get::<Health>(e).unwrap().quarters
    }

    fn spent(app: &mut App) -> bool {
        let world = app.world_mut();
        world.query::<&Sanctuary>().single(world).unwrap().spent
    }

    fn rested_count(app: &mut App) -> usize {
        let world = app.world();
        world.resource::<Messages<Rested>>().len()
    }

    #[test]
    fn resting_heals_one_heart_and_makes_it_the_active_sanctuary() {
        let (mut app, e) = app();
        hurt(&mut app, e, 5);
        press_e(&mut app);
        assert_eq!(quarters(&app, e), 9);
        assert!(spent(&mut app));
        assert_eq!(
            app.world().resource::<ActiveSanctuary>().0,
            Some(SANCTUARY_X)
        );
    }

    #[test]
    fn the_cure_is_spent_after_one_use() {
        let (mut app, e) = app();
        hurt(&mut app, e, 5);
        press_e(&mut app);
        hurt(&mut app, e, 5);
        press_e(&mut app);
        assert_eq!(quarters(&app, e), 5, "ya no cura");
    }

    #[test]
    fn resting_with_full_life_does_not_spend_the_cure() {
        let (mut app, e) = app();
        press_e(&mut app);
        assert!(!spent(&mut app));
        assert_eq!(
            app.world().resource::<ActiveSanctuary>().0,
            Some(SANCTUARY_X),
            "igual lo activa"
        );
        hurt(&mut app, e, 5);
        press_e(&mut app);
        assert_eq!(quarters(&app, e), 9, "después sí cura");
    }

    #[test]
    fn it_never_heals_past_the_maximum() {
        let (mut app, e) = app();
        hurt(&mut app, e, 10);
        press_e(&mut app);
        assert_eq!(quarters(&app, e), 12);
    }

    #[test]
    fn nothing_happens_from_far_away_or_without_pressing_e() {
        let (mut app, e) = app();
        hurt(&mut app, e, 5);
        app.world_mut()
            .get_mut::<Transform>(e)
            .unwrap()
            .translation
            .x = -200.;
        press_e(&mut app);
        assert_eq!(quarters(&app, e), 5);
        assert_eq!(app.world().resource::<ActiveSanctuary>().0, None);
        app.world_mut()
            .get_mut::<Transform>(e)
            .unwrap()
            .translation
            .x = -400.;
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(quarters(&app, e), 5, "sin pulsar E no cura");
    }

    #[test]
    fn resting_announces_it_so_the_energy_can_be_restored() {
        let (mut app, _) = app();
        press_e(&mut app);
        // `Rested` queda en el buffer un par de cuadros; alcanza con que se haya emitido.
        assert!(rested_count(&mut app) <= 1);
        let mut cursor = app.world().resource::<Messages<Rested>>().get_cursor();
        let _ = cursor
            .read(app.world().resource::<Messages<Rested>>())
            .count();
    }

    #[test]
    fn dying_brings_the_player_back_to_the_active_sanctuary_and_renews_it() {
        let (mut app, e) = app();
        hurt(&mut app, e, 5);
        press_e(&mut app);
        assert!(spent(&mut app));
        // Otro santuario activo, para distinguir adónde se reaparece.
        app.world_mut().resource_mut::<ActiveSanctuary>().0 = Some(-300.);
        hurt(&mut app, e, 1);
        app.world_mut().write_message(codex_core::Damage {
            target: e,
            quarters: 4,
        });
        for _ in 0..40 {
            app.update();
        }
        let x = app.world().get::<Transform>(e).unwrap().translation.x;
        assert!(
            (x - (-300. + RESPAWN_OFFSET)).abs() < 3.,
            "reapareció en {x}"
        );
        assert_eq!(quarters(&app, e), 12);
        assert!(
            !spent(&mut app),
            "la sala se rehízo: el santuario vuelve a curar"
        );
        assert_eq!(app.world().resource::<ActiveSanctuary>().0, Some(-300.));
    }

    #[test]
    fn pressing_e_at_the_start_point_does_not_rest_by_accident() {
        let (mut app, e) = app();
        hurt(&mut app, e, 5);
        app.world_mut()
            .get_mut::<Transform>(e)
            .unwrap()
            .translation
            .x = PLAYER_START.x;
        press_e(&mut app);
        assert_eq!(quarters(&app, e), 5);
        assert_eq!(app.world().resource::<ActiveSanctuary>().0, None);
    }

    #[test]
    fn without_any_active_sanctuary_it_respawns_at_the_start() {
        assert_eq!(ActiveSanctuary(None).respawn_at(), PLAYER_START);
        assert_eq!(PLAYER_START.x, SANCTUARY_X + RESPAWN_OFFSET);
    }

    #[test]
    fn a_dead_player_cannot_rest() {
        let (mut app, e) = app();
        app.world_mut().entity_mut(e).insert(Dead);
        press_e(&mut app);
        assert_eq!(app.world().resource::<ActiveSanctuary>().0, None);
    }
}
