//! Los ataques de los enemigos como datos ([D-179], paso E2 de la
//! [arquitectura de la IA](../../../docs/05-technical/enemy-ai-architecture.md)).
//!
//! Cada especie declara sus ataques en [`Attacks`] (alcance, aviso, enfriamiento, daño, empuje) y su
//! cerebro decide cuándo usarlos. Una especie sin ataque a distancia omite `roll`; una que lanza un
//! hueso agrega el suyo sin tocar a las demás. El aviso (`windup`) es lo que da tiempo a esquivar.
//!
//! [D-179]: ../../../docs/07-audit/decision-log.md

use crate::Knock;
use bevy::prelude::*;
use codex_core::Damage;

/// Un golpe de cerca: patada de Naranjoso, mordida del Mímico.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Strike {
    /// Margen más allá de los cuerpos, en píxeles, dentro del cual alcanza.
    pub reach: f32,
    /// Segundos de aviso antes de pegar: lo que da tiempo a esquivar.
    pub windup: f32,
    /// Segundos entre un golpe y el siguiente.
    pub cooldown: f32,
    /// Cuartos de corazón que quita.
    pub quarters: u8,
}

/// Una embestida: se usa a media distancia, con aviso, y empuja.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Charge {
    /// Distancia mínima y máxima al objetivo para empezarla, en píxeles.
    pub min_distance: f32,
    pub max_distance: f32,
    /// Segundos de aviso antes de arrancar.
    pub windup: f32,
    /// Cuánto dura como máximo, en segundos.
    pub secs: f32,
    pub speed: f32,
    pub cooldown: f32,
    pub quarters: u8,
    /// Empujón: hacia adelante (se refleja según hacia dónde mira) y un poco hacia arriba.
    pub knock: Vec2,
}

/// Un proyectil que se lanza a media distancia, con aviso: el hueso del Esqueleto
/// ([D-180](../../../docs/07-audit/decision-log.md#d-180)).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Throw {
    /// Distancia mínima y máxima al objetivo para lanzar, en píxeles.
    pub min_distance: f32,
    pub max_distance: f32,
    /// Segundos de aviso antes de soltarlo.
    pub windup: f32,
    pub cooldown: f32,
    pub quarters: u8,
    /// Velocidad horizontal del proyectil, en px/s.
    pub speed: f32,
}

/// Los ataques de una especie. Los que no tiene son `None`.
#[derive(Component, Debug, Clone, Copy, Default)]
pub(crate) struct Attacks {
    pub strike: Option<Strike>,
    pub charge: Option<Charge>,
    pub throw: Option<Throw>,
}

/// Quita vida a `target` y, si el golpe empuja, lo empuja en la dirección `facing`.
pub(crate) fn hit(
    damage: &mut MessageWriter<Damage>,
    knock: &mut MessageWriter<Knock>,
    target: Entity,
    quarters: u8,
    push: Option<(Vec2, f32)>,
) {
    damage.write(Damage { target, quarters });
    if let Some((impulse, facing)) = push {
        knock.write(Knock {
            target,
            impulse: Vec2::new(facing * impulse.x, impulse.y),
        });
    }
}
