//! Locomoción compartida de los enemigos ([D-179], paso E1 de la
//! [arquitectura de la IA](../../../docs/05-technical/enemy-ai-architecture.md)).
//!
//! El cerebro de cada especie solo escribe su [`Intent`] (adónde quiere ir, si quiere bajar al
//! fondo, si rueda); [`locomote`] lo ejecuta con lo que esa especie puede hacer ([`Locomotion`]):
//! caminar con el factor de la arena o el agua, saltar cuando algo la frena, rendirse tras varios
//! saltos, bucear y salir de la arena. El cerebro no toca la velocidad: mejorar una capacidad
//! (trepar, nadar) la mejora en todas las especies que la tengan.
//!
//! [D-179]: ../../../docs/07-audit/decision-log.md

use crate::movement::{Footing, Grounded, MAX_STEP, SWIM_ACCEL, Velocity, walk_factor};
use bevy::prelude::*;

/// Cuánto más abajo tiene que estar el objetivo para que se sumerja a buscarlo.
const DIVE_BELOW: f32 = 30.;
/// Cuánto tiene que avanzar para que cuente como que pasó el obstáculo, en píxeles.
const HOP_PROGRESS: f32 = 12.;

/// Hacia dónde mira un enemigo: 1 derecha, -1 izquierda. Lo cambian el cerebro y la locomoción; lo
/// leen la percepción (el cono de visión) y el dibujo.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Facing(pub f32);

/// Un empujón (una patada): durante `left` segundos la velocidad lateral es `vx` y se va frenando, y
/// la criatura no camina por su cuenta.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Shoved {
    pub vx: f32,
    pub left: f32,
}

/// Cuánto frena por segundo un empujón.
const SHOVE_DRAG: f32 = 4.;

/// Aplica los empujones: pisa la velocidad lateral que decidió la locomoción y los va quitando.
pub(crate) fn apply_shove(
    time: Res<Time>,
    mut commands: Commands,
    mut shoved: Query<(Entity, &mut Shoved, &mut Velocity)>,
) {
    let dt = time.delta_secs();
    for (entity, mut shove, mut velocity) in &mut shoved {
        shove.left -= dt;
        if shove.left <= 0. {
            commands.entity(entity).remove::<Shoved>();
            continue;
        }
        velocity.0.x = shove.vx;
        shove.vx *= (1. - SHOVE_DRAG * dt).max(0.);
    }
}

/// Ir caminando hacia `x` a `speed` px/s (llega justo, sin pasarse).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Walk {
    pub x: f32,
    pub speed: f32,
}

/// Lo que el cerebro quiere hacer este cuadro. Se vacía antes de cada decisión.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub(crate) struct Intent {
    /// Caminar hacia un punto.
    pub walk: Option<Walk>,
    /// Ir a esta velocidad horizontal (con signo), sin factor de terreno: rodar.
    pub drive: Option<f32>,
    /// Bajar al fondo si el objetivo está en esta altura y está en el agua.
    pub dive_to: Option<f32>,
    /// No se mueve por sí mismo: ni camina, ni salta, ni cava (desarmado, rearmándose). La física
    /// sigue actuando sobre él.
    pub frozen: bool,
}

/// Cavar para salir de la arena a saltitos: cada tanto un impulso hacia arriba, no una subida
/// continua, para que se vea el esfuerzo y no un traslado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Dig {
    /// Velocidad vertical de cada impulso, en px/s.
    pub hop: f32,
    /// Segundos entre un impulso y el siguiente.
    pub period: f32,
}

/// Cómo cavan los enemigos para salir de la arena: a saltitos de unos 180 px/s cada medio segundo,
/// una subida de unos 20 px por impulso. `PROPUESTA`.
pub(crate) const ENEMY_DIG: Dig = Dig {
    hop: crate::movement::DIG_HOP_SPEED * 0.7,
    period: 0.5,
};

/// Qué puede hacer una especie. Una capacidad que falta es `None`: el Mímico no tiene nada de esto.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Locomotion {
    /// Velocidad vertical del salto corto con el que sale de un charco o salva un escalón cuando
    /// algo la frena. `None`: no salta ([D-175]: salta, no trepa).
    ///
    /// [D-175]: ../../../docs/07-audit/decision-log.md#d-175
    pub hop_speed: Option<f32>,
    /// Cuántos saltos seguidos contra el mismo obstáculo, sin avanzar, antes de decidir que no llega.
    pub max_hops: u8,
    /// Cómo sale de la arena que lo cubre. `None`: no sale por sí mismo.
    pub dig: Option<Dig>,
}

/// Lo que le pasó al cuerpo al moverse: lo mide la locomoción y lo lee el cerebro.
#[derive(Component, Debug, Default, Clone, Copy)]
pub(crate) struct Motion {
    /// Mandó caminar o rodar en el paso anterior: si la física lo dejó sin velocidad, chocó.
    pushing: bool,
    /// Chocó con algo (una caja, una pared de arena más alta que un escalón).
    pub stalled: bool,
    /// Cuánto lleva frenada contra algo, en segundos.
    pub stuck: f32,
    /// Saltos seguidos contra un obstáculo sin avanzar.
    hops: u8,
    /// Dónde estaba al empezar esos saltos.
    hop_from: f32,
    /// Saltó `max_hops` veces sin avanzar: decidió que no llega. El cerebro lo lee y lo apaga.
    pub gave_up: bool,
    /// Cuánto falta para el próximo impulso al cavar.
    dig_left: f32,
}

/// Antes del cerebro: mide si el paso anterior chocó y vacía la intención.
pub(crate) fn feel_motion(
    time: Res<Time>,
    mut bodies: Query<(&mut Motion, &mut Intent, &mut Velocity)>,
) {
    let dt = time.delta_secs();
    for (mut motion, mut intent, mut velocity) in &mut bodies {
        // La física la dejó sin velocidad después de mandarla caminar: chocó.
        motion.stalled = motion.pushing && velocity.0.x == 0.;
        motion.pushing = false;
        motion.stuck = if motion.stalled {
            motion.stuck + dt
        } else {
            0.
        };
        velocity.0.x = 0.;
        *intent = Intent::default();
    }
}

/// Después del cerebro: ejecuta la intención con lo que la especie puede.
#[allow(clippy::type_complexity)]
pub(crate) fn locomote(
    time: Res<Time>,
    mut bodies: Query<(
        &Transform,
        &Intent,
        &Locomotion,
        &mut Motion,
        &mut Facing,
        &mut Velocity,
        &Footing,
        &Grounded,
    )>,
) {
    let dt = time.delta_secs();
    let sdt = dt.min(MAX_STEP);
    for (transform, intent, loco, mut motion, mut facing, mut velocity, footing, grounded) in
        &mut bodies
    {
        let at = transform.translation.truncate();
        if intent.frozen {
            // Desarmado: la física lo sigue moviendo (cae, lo cubre la arena), pero él no hace nada.
            motion.hops = 0;
            continue;
        }
        if let Some(v) = intent.drive {
            velocity.0.x = v;
            motion.pushing = true;
        }
        if let Some(walk) = intent.walk {
            // El mismo paso que da la física (que no pasa de `MAX_STEP`): llega justo adonde va.
            let step = (walk.x - at.x).clamp(-walk.speed * sdt, walk.speed * sdt);
            if step != 0. {
                facing.0 = step.signum();
                velocity.0.x = step / sdt * walk_factor(footing);
                motion.pushing = true;
            }
        }
        let in_water = footing.water > 0. || footing.water_below;
        // Nada hacia abajo si el objetivo está más abajo, bajo el agua (D-177: si quiere bajar, nada).
        if in_water && intent.dive_to.is_some_and(|y| y < at.y - DIVE_BELOW) {
            velocity.0.y -= SWIM_ACCEL * sdt;
        }
        if motion.hops > 0 && (at.x - motion.hop_from).abs() >= HOP_PROGRESS {
            // Pasó el obstáculo: empieza de nuevo.
            motion.hops = 0;
        }
        match loco.hop_speed {
            Some(hop) if motion.stalled && (grounded.0 || in_water) => {
                // Frenada contra un escalón o la orilla: salta.
                if motion.hops == 0 {
                    motion.hop_from = at.x;
                }
                motion.hops += 1;
                if motion.hops > loco.max_hops {
                    // Después de varios saltos sin avanzar decide que no llega.
                    motion.hops = 0;
                    motion.gave_up = true;
                } else {
                    velocity.0.y = hop;
                }
            }
            _ if footing.zone == crate::contact::Zone::Buried && !in_water => {
                // Enterrado, se sacude y sale a saltitos, como el toque de salto del jugador
                // (D-177): un impulso cada tanto, no una subida continua.
                if let Some(dig) = loco.dig {
                    motion.dig_left -= dt;
                    if motion.dig_left <= 0. {
                        velocity.0.y = velocity.0.y.max(dig.hop);
                        motion.dig_left = dig.period;
                    }
                }
            }
            _ => {}
        }
    }
}
