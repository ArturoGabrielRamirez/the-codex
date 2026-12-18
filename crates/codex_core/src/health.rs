//! Vida de una criatura, guardada en cuartos de corazón ([D-150](../../../docs/07-audit/decision-log.md)).
//!
//! Es el contrato común: `codex_world` la aplica y la dibuja, y el frente de código (Scanner) puede
//! leerla. La vida del jugador está sellada: no se modifica por código del jugador
//! ([player](../../../docs/03-systems/player.md)); solo la cambian los mensajes [`Damage`] y
//! [`Heal`] que emite el mundo.

use bevy::prelude::*;

/// Cuartos de corazón que tiene un corazón entero.
pub const QUARTERS_PER_HEART: u8 = 4;
/// Corazones con los que empieza el jugador.
pub const PLAYER_START_HEARTS: u8 = 3;
/// Segundos sin recibir daño tras un golpe ([D-148](../../../docs/07-audit/decision-log.md)).
pub const DAMAGE_GRACE_SECS: f32 = 1.;

/// La vida actual y la máxima, en cuartos de corazón.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Health {
    pub quarters: u8,
    pub max: u8,
}

impl Health {
    /// Vida llena de `hearts` corazones enteros.
    pub fn hearts(hearts: u8) -> Self {
        let max = hearts.saturating_mul(QUARTERS_PER_HEART);
        Self { quarters: max, max }
    }

    /// Quita `quarters` de vida sin bajar de 0. Devuelve `true` si con este daño llegó a 0
    /// (y no estaba ya en 0).
    pub fn damage(&mut self, quarters: u8) -> bool {
        let was_alive = self.quarters > 0;
        self.quarters = self.quarters.saturating_sub(quarters);
        was_alive && self.quarters == 0
    }

    /// Devuelve `quarters` de vida sin pasar del máximo.
    pub fn heal(&mut self, quarters: u8) {
        self.quarters = self.quarters.saturating_add(quarters).min(self.max);
    }

    /// Vuelve a la vida máxima.
    pub fn restore(&mut self) {
        self.quarters = self.max;
    }

    pub fn is_dead(&self) -> bool {
        self.quarters == 0
    }

    /// Cuántos corazones se dibujan (los enteros y el último, aunque esté incompleto).
    pub fn heart_slots(&self) -> u8 {
        self.max.div_ceil(QUARTERS_PER_HEART)
    }

    /// Cuartos que se llenan del corazón número `slot` (empezando en 0), de 0 a 4.
    pub fn quarters_in_slot(&self, slot: u8) -> u8 {
        self.quarters
            .saturating_sub(slot.saturating_mul(QUARTERS_PER_HEART))
            .min(QUARTERS_PER_HEART)
    }
}

/// Una criatura recibe daño. Lo emite el mundo (fuego, enemigos, la tecla de prueba); lo aplica
/// `codex_world` respetando el período sin daño ([`DAMAGE_GRACE_SECS`]).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Damage {
    pub target: Entity,
    pub quarters: u8,
}

/// Una criatura recupera vida.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heal {
    pub target: Entity,
    pub quarters: u8,
}

/// Una criatura se quedó sin vida. La reaparición se resuelve aparte (H2).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Died {
    pub entity: Entity,
}

/// Tiempo que le queda sin recibir daño tras un golpe, en segundos.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Grace(pub f32);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_player_has_three_hearts_in_twelve_quarters() {
        let health = Health::hearts(PLAYER_START_HEARTS);
        assert_eq!((health.quarters, health.max), (12, 12));
        assert_eq!(health.heart_slots(), 3);
    }

    #[test]
    fn damage_never_goes_below_zero_and_reports_the_death_once() {
        let mut health = Health::hearts(1);
        assert!(!health.damage(3));
        assert!(health.damage(3), "llegó a 0 con este golpe");
        assert!(health.is_dead());
        assert!(!health.damage(2), "ya estaba muerto: no vuelve a morir");
        assert_eq!(health.quarters, 0);
    }

    #[test]
    fn healing_does_not_exceed_the_maximum() {
        let mut health = Health::hearts(3);
        health.damage(5);
        health.heal(2);
        assert_eq!(health.quarters, 9);
        health.heal(200);
        assert_eq!(health.quarters, 12);
        health.damage(7);
        health.restore();
        assert_eq!(health.quarters, 12);
    }

    #[test]
    fn each_heart_shows_its_own_quarters() {
        let mut health = Health::hearts(3);
        health.damage(5); // quedan 7: un corazón lleno, tres cuartos y uno vacío
        let shown: Vec<u8> = (0..health.heart_slots())
            .map(|slot| health.quarters_in_slot(slot))
            .collect();
        assert_eq!(shown, [4, 3, 0]);
    }
}
