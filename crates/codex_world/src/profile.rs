//! Qué le hace el material a cada especie ([D-179], paso E3 de la
//! [arquitectura de la IA](../../../docs/05-technical/enemy-ai-architecture.md)).
//!
//! [`BodyProfile`] dice cómo reacciona el cuerpo de una especie al agua y a la arena. Si respira lo
//! dice la presencia de un [`Air`](crate::Air) propio: el que no lo tiene (un esqueleto) no se
//! asfixia. Más adelante entran aquí el arder y las debilidades e inmunidades por especie
//! ([D-175](../../../docs/07-audit/decision-log.md#d-175)).
//!
//! [D-179]: ../../../docs/07-audit/decision-log.md

use bevy::prelude::*;

/// Cómo reacciona el cuerpo al material.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct BodyProfile {
    /// Cuánto más empuja el agua a este cuerpo que al jugador: 1 como él, más de 1 flota, menos de 1
    /// se hunde ([D-177](../../../docs/07-audit/decision-log.md#d-177)).
    pub water_lift: f32,
}
