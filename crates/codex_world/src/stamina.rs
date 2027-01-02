//! El aguante del jugador en el mundo ([D-200], Q-191): se recupera con el tiempo y se ve en una
//! barra fina **junto al jugador, solo si no está llena**. Convive con la barra de aire
//! ([`crate::asphyxia`]), que va en la pantalla.
//!
//! El contrato (`Stamina` y los números) vive en `codex_core`. Quién gasta aguante lo decide cada
//! acción: hoy, la patada cargada ([`crate::kick`]).
//!
//! [D-200]: ../../../docs/07-audit/decision-log.md

use crate::PLAYER_HALF;
use crate::movement::Velocity;
use bevy::prelude::*;
use codex_core::{Player, Simulation, Stamina};

/// Alto de la barra, en píxeles del mundo.
const BAR_H: f32 = 36.;
/// Ancho de la barra.
const BAR_W: f32 = 4.;
/// Separación entre el cuerpo y la barra.
const BAR_GAP: f32 = 8.;
/// Por debajo de esta fracción se pone roja.
const LOW: f32 = 0.35;
const FILL: Color = Color::srgb(0.96, 0.78, 0.3);
const LOW_COLOR: Color = Color::srgb(0.85, 0.31, 0.36);
/// Velocidad horizontal a partir de la cual se considera que camina.
const WALKING_SPEED: f32 = 1.;

/// La barra (provisoria, [art-pending](../../../docs/00-overview/art-pending.md)).
#[derive(Component)]
struct StaminaBar;

/// El relleno de la barra.
#[derive(Component)]
struct StaminaFill;

pub struct StaminaPlugin;

impl Plugin for StaminaPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_bar).add_systems(
            Update,
            (
                recover.run_if(resource_equals(Simulation::Running)),
                show_bar,
            )
                .chain(),
        );
    }
}

fn spawn_bar(mut commands: Commands) {
    commands
        .spawn((
            StaminaBar,
            codex_core::NoCode,
            Sprite::from_color(
                Color::srgb(0.12, 0.13, 0.2),
                Vec2::new(BAR_W + 2., BAR_H + 2.),
            ),
            Transform::from_xyz(0., 0., 3.),
            Visibility::Hidden,
        ))
        .with_children(|bar| {
            bar.spawn((
                StaminaFill,
                codex_core::NoCode,
                Sprite::from_color(FILL, Vec2::new(BAR_W, BAR_H)),
                Transform::from_xyz(0., 0., 0.1),
            ));
        });
}

/// Recupera aguante: más rápido quieto que caminando.
fn recover(time: Res<Time>, mut player: Query<(&mut Stamina, &Velocity), With<Player>>) {
    for (mut stamina, velocity) in &mut player {
        if stamina.is_full() {
            continue;
        }
        let moving = velocity.0.x.abs() > WALKING_SPEED;
        stamina.recover(time.delta_secs(), moving);
    }
}

/// La barra sigue al jugador y solo se ve si falta aguante. El relleno crece hacia arriba.
#[allow(clippy::type_complexity)]
fn show_bar(
    player: Query<
        (&Transform, &Stamina),
        (With<Player>, Without<StaminaBar>, Without<StaminaFill>),
    >,
    mut bar: Query<
        (&mut Transform, &mut Visibility),
        (With<StaminaBar>, Without<Player>, Without<StaminaFill>),
    >,
    mut fill: Query<
        (&mut Transform, &mut Sprite),
        (With<StaminaFill>, Without<Player>, Without<StaminaBar>),
    >,
) {
    let Ok((at, stamina)) = player.single() else {
        return;
    };
    let Ok((mut t, mut visibility)) = bar.single_mut() else {
        return;
    };
    let want = if stamina.is_full() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    if *visibility != want {
        *visibility = want;
    }
    t.translation.x = at.translation.x - PLAYER_HALF.x - BAR_GAP;
    t.translation.y = at.translation.y;
    if let Ok((mut ft, mut sprite)) = fill.single_mut() {
        let h = BAR_H * stamina.fraction();
        sprite.custom_size = Some(Vec2::new(BAR_W, h));
        sprite.color = if stamina.fraction() < LOW {
            LOW_COLOR
        } else {
            FILL
        };
        ft.translation.y = -BAR_H / 2. + h / 2.;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .add_plugins(StaminaPlugin);
        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::from_xyz(50., -10., 1.),
                Velocity::default(),
            ))
            .id();
        app.update();
        (app, player)
    }

    fn run(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
        }
    }

    fn current(app: &App, e: Entity) -> f32 {
        app.world().get::<Stamina>(e).unwrap().current()
    }

    fn spend(app: &mut App, e: Entity, cost: f32) {
        app.world_mut()
            .get_mut::<Stamina>(e)
            .unwrap()
            .try_spend(cost);
    }

    #[test]
    fn standing_still_it_recovers_thirty_a_second_after_half_a_second() {
        let (mut app, p) = app();
        spend(&mut app, p, 60.);
        run(&mut app, 5); // 0,5 s de espera
        assert!((current(&app, p) - 40.).abs() < 1., "{}", current(&app, p));
        run(&mut app, 10); // 1 s más
        assert!((current(&app, p) - 70.).abs() < 1.5, "{}", current(&app, p));
    }

    #[test]
    fn walking_it_recovers_ten_a_second() {
        let (mut app, p) = app();
        app.world_mut().get_mut::<Velocity>(p).unwrap().0.x = 120.;
        spend(&mut app, p, 60.);
        run(&mut app, 15); // 0,5 s de espera y 1 s caminando
        assert!((current(&app, p) - 50.).abs() < 1.5, "{}", current(&app, p));
    }

    #[test]
    fn a_paused_world_does_not_recover() {
        let (mut app, p) = app();
        spend(&mut app, p, 60.);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        run(&mut app, 30);
        assert_eq!(current(&app, p), 40.);
    }

    #[test]
    fn the_bar_shows_only_when_it_is_not_full_and_follows_the_player() {
        let (mut app, p) = app();
        let bar_visibility = |app: &mut App| {
            let world = app.world_mut();
            *world
                .query_filtered::<&Visibility, With<StaminaBar>>()
                .single(world)
                .unwrap()
        };
        assert_eq!(
            bar_visibility(&mut app),
            Visibility::Hidden,
            "llena, no se ve"
        );
        spend(&mut app, p, 50.);
        app.update();
        assert_eq!(bar_visibility(&mut app), Visibility::Inherited);
        let (x, h) = {
            let world = app.world_mut();
            let x = world
                .query_filtered::<&Transform, With<StaminaBar>>()
                .single(world)
                .unwrap()
                .translation
                .x;
            let h = world
                .query_filtered::<&Sprite, With<StaminaFill>>()
                .single(world)
                .unwrap()
                .custom_size
                .unwrap()
                .y;
            (x, h)
        };
        assert!(
            x < 50. - PLAYER_HALF.x,
            "junto al jugador, a su izquierda: {x}"
        );
        assert!(
            h < BAR_H && h > BAR_H * 0.4,
            "el relleno baja con el aguante: {h}"
        );
        run(&mut app, 40);
        assert_eq!(
            bar_visibility(&mut app),
            Visibility::Hidden,
            "al llenarse se esconde"
        );
    }
}
