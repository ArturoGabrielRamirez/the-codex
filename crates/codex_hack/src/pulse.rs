//! El pulso de un botón pulsado ([D-170]): hace visible que algo lo estaba esperando. Si alguien
//! respondió, un punto menta viaja del botón hasta el objeto que lo escucha, aunque esté oculto
//! (es otra manera de encontrar lo oculto, sin revelarlo). Si nadie respondió, el punto se
//! agranda y se apaga junto al botón, en el color de fallo.
//!
//! [D-170]: ../../../docs/07-audit/decision-log.md

use bevy::prelude::*;

/// Lo que dura el pulso, en segundos.
pub(crate) const PULSE_SECS: f32 = 0.3;

/// Lado del punto, en píxeles de mundo.
const PULSE_SIZE: f32 = 6.;

/// Cuánto se agranda el pulso que no encontró a nadie, al final de su vida.
const FADE_GROWTH: f32 = 3.;

/// Por encima del velo de oscuridad (z = 2): el pulso se ve también a oscuras.
const PULSE_Z: f32 = 4.;

/// Un pulso en vuelo: va de `from` a `to`; si son iguales, se queda y se agranda.
#[derive(Component, Clone, Debug)]
pub(crate) struct Pulse {
    pub from: Vec2,
    pub to: Vec2,
    pub color: Color,
    pub timer: Timer,
}

impl Pulse {
    pub(crate) fn new(from: Vec2, to: Vec2, color: Color) -> Self {
        Self {
            from,
            to,
            color,
            timer: Timer::from_seconds(PULSE_SECS, TimerMode::Once),
        }
    }

    /// Dónde está ahora: en línea recta, según lo que lleva de vida.
    pub(crate) fn position(&self) -> Vec2 {
        self.from.lerp(self.to, self.timer.fraction())
    }

    /// El que viaja no cambia de tamaño; el que se queda crece mientras se apaga.
    pub(crate) fn scale(&self) -> f32 {
        if self.from == self.to {
            1. + (FADE_GROWTH - 1.) * self.timer.fraction()
        } else {
            1.
        }
    }
}

pub(crate) struct PulsePlugin;

impl Plugin for PulsePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_pulses);
    }
}

/// Lanza un pulso desde el botón: hacia `to` si alguien lo escucha, o en el lugar si no.
pub(crate) fn spawn_pulse(commands: &mut Commands, from: Vec2, to: Option<Vec2>, color: Color) {
    let pulse = Pulse::new(from, to.unwrap_or(from), color);
    commands.spawn((
        Sprite::from_color(color, Vec2::splat(PULSE_SIZE)),
        Transform::from_translation(from.extend(PULSE_Z)),
        pulse,
    ));
}

/// Mueve cada pulso, lo apaga hacia el final y lo quita al terminar.
fn move_pulses(
    mut commands: Commands,
    time: Res<Time>,
    mut pulses: Query<(Entity, &mut Pulse, &mut Transform, &mut Sprite)>,
) {
    for (entity, mut pulse, mut transform, mut sprite) in &mut pulses {
        pulse.timer.tick(time.delta());
        if pulse.timer.is_finished() {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation = pulse.position().extend(PULSE_Z);
        transform.scale = Vec3::splat(pulse.scale());
        sprite.color = pulse.color.with_alpha(1. - pulse.timer.fraction());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_lerps_from_the_button_to_the_listener() {
        let mut pulse = Pulse::new(Vec2::ZERO, Vec2::new(100., 0.), Color::WHITE);
        pulse
            .timer
            .tick(std::time::Duration::from_secs_f32(PULSE_SECS / 2.));
        assert!(
            (pulse.position().x - 50.).abs() < 0.01,
            "{}",
            pulse.position()
        );
    }

    #[test]
    fn a_pulse_that_stays_grows_as_it_fades() {
        let mut pulse = Pulse::new(Vec2::ZERO, Vec2::ZERO, Color::WHITE);
        let start = pulse.scale();
        pulse
            .timer
            .tick(std::time::Duration::from_secs_f32(PULSE_SECS));
        assert!(pulse.scale() > start);
    }
}
