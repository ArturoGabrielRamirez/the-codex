//! El aguante ([D-200], Q-191): lo que gastan las acciones que cansan, empezando por la patada
//! cargada, y que se recupera solo.
//!
//! Es un contrato genérico: cualquier cuerpo que se canse lleva un [`Stamina`], y quien gasta usa
//! [`Stamina::try_spend`]. Dibujar la barra y recuperarla con el tiempo vive en `codex_world`; acá
//! solo están las cuentas, sin Bevy más que el `Component`.
//!
//! - Barra de [`STAMINA_MAX`] (100). La patada cargada cuesta [`CHARGED_KICK_COST`] (35).
//! - Se recupera sola tras [`RECOVER_DELAY_SECS`] sin gastar: [`RECOVER_STILL`] por segundo quieto y
//!   [`RECOVER_MOVING`] caminando.
//! - **Sin aguante la acción no sale** y **nunca quita vida** a quien la intenta: no hay castigo,
//!   solo se queda en lo más simple (D-200).
//!
//! Todos los números son provisorios: se ajustan al probar.
//!
//! [D-200]: ../../../docs/07-audit/decision-log.md

use bevy::prelude::*;

/// Aguante máximo.
pub const STAMINA_MAX: f32 = 100.;
/// Lo que cuesta una patada cargada.
pub const CHARGED_KICK_COST: f32 = 35.;
/// Segundos sin gastar antes de empezar a recuperar.
pub const RECOVER_DELAY_SECS: f32 = 0.5;
/// Aguante por segundo que se recupera quieto.
pub const RECOVER_STILL: f32 = 30.;
/// Aguante por segundo que se recupera caminando.
pub const RECOVER_MOVING: f32 = 10.;

/// El aguante que le queda a un cuerpo.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Stamina {
    current: f32,
    max: f32,
    /// Segundos desde el último gasto.
    since_spent: f32,
}

impl Default for Stamina {
    fn default() -> Self {
        Self::with_max(STAMINA_MAX)
    }
}

impl Stamina {
    /// Un aguante lleno, con ese máximo.
    pub fn with_max(max: f32) -> Self {
        Self {
            current: max,
            max,
            since_spent: RECOVER_DELAY_SECS,
        }
    }

    pub fn current(&self) -> f32 {
        self.current
    }

    pub fn max(&self) -> f32 {
        self.max
    }

    /// De 0 a 1.
    pub fn fraction(&self) -> f32 {
        if self.max <= 0. {
            return 0.;
        }
        (self.current / self.max).clamp(0., 1.)
    }

    pub fn is_full(&self) -> bool {
        self.current >= self.max
    }

    /// Si alcanza para gastar `cost`.
    pub fn can_spend(&self, cost: f32) -> bool {
        self.current >= cost
    }

    /// Gasta `cost` si alcanza y devuelve `true`; si no alcanza **no gasta nada** y devuelve
    /// `false`. Un gasto reinicia la espera para recuperar.
    pub fn try_spend(&mut self, cost: f32) -> bool {
        if !self.can_spend(cost) {
            return false;
        }
        self.current -= cost;
        self.since_spent = 0.;
        true
    }

    /// Pasa `dt` segundos: tras la espera, recupera según se mueva o no.
    pub fn recover(&mut self, dt: f32, moving: bool) {
        let waited = self.since_spent + dt;
        // Solo cuenta para recuperar el tiempo que pasó *después* de la espera.
        let recovering = (waited - RECOVER_DELAY_SECS).clamp(0., dt);
        self.since_spent = waited.min(RECOVER_DELAY_SECS);
        let rate = if moving {
            RECOVER_MOVING
        } else {
            RECOVER_STILL
        };
        self.current = (self.current + rate * recovering).min(self.max);
    }

    /// Lo vuelve a llenar (al reaparecer).
    pub fn refill(&mut self) {
        *self = Self::with_max(self.max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_full() {
        let s = Stamina::default();
        assert!(s.is_full());
        assert_eq!(s.fraction(), 1.);
        assert_eq!(s.current(), STAMINA_MAX);
    }

    #[test]
    fn spending_takes_it_and_not_enough_spends_nothing() {
        let mut s = Stamina::default();
        assert!(s.try_spend(CHARGED_KICK_COST));
        assert_eq!(s.current(), 65.);
        assert!(s.try_spend(CHARGED_KICK_COST));
        assert_eq!(s.current(), 30.);
        assert!(!s.try_spend(CHARGED_KICK_COST), "con 30 no alcanza para 35");
        assert_eq!(s.current(), 30., "si no alcanza, no gasta nada");
    }

    #[test]
    fn it_waits_half_a_second_before_recovering() {
        let mut s = Stamina::default();
        s.try_spend(50.);
        s.recover(0.4, false);
        assert_eq!(s.current(), 50.);
        s.recover(0.1, false);
        assert!(
            (s.current() - 50.).abs() < 1e-3,
            "justo en el límite todavía no"
        );
        s.recover(1., false);
        assert!((s.current() - 80.).abs() < 1e-3, "{}", s.current());
    }

    #[test]
    fn the_wait_is_split_inside_one_step() {
        let mut s = Stamina::default();
        s.try_spend(50.);
        // 1,5 s de golpe: 0,5 de espera y 1 s de recuperar quieto.
        s.recover(1.5, false);
        assert!((s.current() - 80.).abs() < 1e-3, "{}", s.current());
    }

    #[test]
    fn it_recovers_three_times_faster_standing_than_walking() {
        let mut still = Stamina::default();
        let mut walking = Stamina::default();
        still.try_spend(80.);
        walking.try_spend(80.);
        still.recover(0.5, false);
        walking.recover(0.5, true);
        still.recover(1., false);
        walking.recover(1., true);
        assert!((still.current() - 50.).abs() < 1e-3);
        assert!((walking.current() - 30.).abs() < 1e-3);
    }

    #[test]
    fn it_never_goes_over_the_maximum() {
        let mut s = Stamina::default();
        s.try_spend(5.);
        s.recover(10., false);
        assert_eq!(s.current(), STAMINA_MAX);
    }

    #[test]
    fn spending_again_restarts_the_wait() {
        let mut s = Stamina::default();
        s.try_spend(40.);
        s.recover(1., false);
        let before = s.current();
        s.try_spend(10.);
        s.recover(0.4, false);
        assert_eq!(s.current(), before - 10., "volvió a esperar");
    }

    #[test]
    fn refill_leaves_it_full() {
        let mut s = Stamina::default();
        s.try_spend(100.);
        s.refill();
        assert!(s.is_full());
    }
}
