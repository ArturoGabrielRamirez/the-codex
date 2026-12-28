//! Cuándo habla NAVI. Lógica sin pantalla: recibe lo que pasó ([`Trigger`]) y deja las líneas en
//! una fila, en orden de llegada. Cada línea sale una sola vez (D-128); las sueltas de la
//! compuerta pueden volver, nunca dos veces seguidas. Los comentarios del momento no esperan: si
//! el globo está ocupado se descartan sin darse por dichos.

use std::collections::{HashSet, VecDeque};

use bevy::prelude::*;
use codex_core::Happened;

use crate::LineId;

/// Líneas fijas ante los intentos fallidos con la compuerta.
const FIXED_ATTEMPTS: u8 = 3;
/// Cuántas frases sueltas hay.
const LOOSE_LINES: u8 = 3;

/// Algo que puede hacer hablar a NAVI.
#[derive(Debug)]
pub enum Trigger {
    /// Arrancó la sala.
    Start,
    Happened(Happened),
    /// Descansó en un santuario.
    Rested,
    /// El Hacker Mode muestra la compuerta.
    GateMarked,
    /// El Hacker Mode muestra la inscripción.
    SignMarked,
    GateOpened,
}

#[derive(Resource)]
pub struct Script {
    said: HashSet<LineId>,
    queue: VecDeque<LineId>,
    /// La línea que está en el globo.
    showing: Option<LineId>,
    gate_marked: bool,
    gate_open: bool,
    /// Botones equivocados ya contados.
    tried: HashSet<Entity>,
    seed: u32,
    last_loose: Option<u8>,
}

impl Script {
    pub fn new(seed: u32) -> Self {
        Self {
            said: HashSet::new(),
            queue: VecDeque::new(),
            showing: None,
            gate_marked: false,
            gate_open: false,
            tried: HashSet::new(),
            seed,
            last_loose: None,
        }
    }

    pub fn react(&mut self, trigger: Trigger) {
        match trigger {
            Trigger::Start => self.push(LineId::Greeting),
            Trigger::Rested => self.push(LineId::Sanctuary),
            Trigger::SignMarked => self.push(LineId::Sign),
            Trigger::GateMarked => {
                self.gate_marked = true;
                if !self.gate_open {
                    self.push(LineId::Gate);
                }
            }
            Trigger::GateOpened => {
                self.gate_open = true;
                self.queue.retain(|line| {
                    !matches!(line, LineId::Gate | LineId::Attempt(_) | LineId::Loose(_))
                });
            }
            Trigger::Happened(happened) => match happened {
                Happened::PlayerJumped => self.push(LineId::FirstJump),
                Happened::MimicBit => self.push(LineId::Mimic),
                Happened::NaranjosoSpotted => self.push(LineId::Spotted),
                Happened::NaranjosoKicked => {
                    // «Retiro lo dicho» solo tiene sentido si antes se dijo algo.
                    if self.heard_or_queued(LineId::Spotted) {
                        self.push(LineId::Kicked);
                    }
                }
                Happened::ButtonCreated => self.push(LineId::FirstButton),
                Happened::BareDivCreated => self.push(LineId::BareDiv),
                Happened::ButtonWithoutEffect { button, id } => self.wrong_button(button, &id),
                Happened::CodeRun(_) => {}
            },
        }
    }

    /// Saca la línea siguiente y la da por dicha.
    pub fn next_line(&mut self) -> Option<LineId> {
        let line = self.queue.pop_front()?;
        self.said.insert(line);
        self.showing = Some(line);
        if let LineId::Loose(pick) = line {
            self.last_loose = Some(pick);
        }
        Some(line)
    }

    /// El globo se cerró.
    pub fn screen_free(&mut self) {
        self.showing = None;
    }

    /// Vacía la fila: lo que no llegó a verse puede volver a salir.
    pub fn drop_queue(&mut self) {
        self.queue.clear();
    }

    /// Olvida todo lo dicho. La compuerta abierta sigue abierta en el mundo.
    pub fn forget(&mut self) {
        *self = Self {
            gate_open: self.gate_open,
            ..Self::new(self.seed)
        };
    }

    /// El nombre que muestra el globo: la N vuelve con la línea del santuario.
    pub fn name(&self) -> &'static str {
        if self.said.contains(&LineId::Sanctuary) {
            "N _ _ _"
        } else {
            "_ _ _ _"
        }
    }

    fn heard_or_queued(&self, line: LineId) -> bool {
        self.said.contains(&line) || self.queue.contains(&line)
    }

    fn push(&mut self, line: LineId) {
        let repeatable = matches!(line, LineId::Loose(_));
        if self.queue.contains(&line) || (!repeatable && self.said.contains(&line)) {
            return;
        }
        if of_the_moment(line) && !self.fits_now(line) {
            return;
        }
        self.queue.push_back(line);
    }

    /// Con el globo libre, o la patada justo detrás de «le caíste bien», que es su respuesta.
    fn fits_now(&self, line: LineId) -> bool {
        let previous = self.queue.back().copied().or(self.showing);
        previous.is_none() || (line == LineId::Kicked && previous == Some(LineId::Spotted))
    }

    /// Un botón que no hizo nada: cuenta una vez, si es un intento con la compuerta cerrada.
    fn wrong_button(&mut self, button: Entity, id: &str) {
        // `light` es un intento con el panel de luz.
        if !self.gate_marked || self.gate_open || id.to_lowercase().contains("light") {
            return;
        }
        if !self.tried.insert(button) {
            return;
        }
        // La que sigue es la primera que todavía no se vio: si la muerte se llevó una de la
        // fila, la cadena no saltea.
        let pending = (1..=FIXED_ATTEMPTS)
            .map(LineId::Attempt)
            .find(|line| !self.heard_or_queued(*line));
        if let Some(line) = pending {
            self.push(line);
        } else if self.roll(3) == 0 {
            let pick = match self.last_loose {
                Some(last) => {
                    (last + 1 + self.roll(u32::from(LOOSE_LINES) - 1) as u8) % LOOSE_LINES
                }
                None => self.roll(u32::from(LOOSE_LINES)) as u8,
            };
            self.push(LineId::Loose(pick));
        }
    }

    /// Un número al azar de 0 a `n - 1`, del mismo generador que usa Naranjoso.
    fn roll(&mut self, n: u32) -> u32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        let unit = (self.seed >> 8) as f32 / (1u32 << 24) as f32;
        ((unit * n as f32) as u32).min(n - 1)
    }
}

/// Reacciona a algo que acaba de pasar: dicha más tarde ya no tiene sentido.
fn of_the_moment(line: LineId) -> bool {
    matches!(
        line,
        LineId::FirstJump
            | LineId::Spotted
            | LineId::Kicked
            | LineId::Mimic
            | LineId::FirstButton
            | LineId::Attempt(_)
            | LineId::Loose(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LineId;
    use bevy::prelude::Entity;
    use codex_core::Happened;

    fn said(script: &mut Script) -> Vec<LineId> {
        let lines = std::iter::from_fn(|| script.next_line()).collect();
        script.screen_free();
        lines
    }

    fn wrong(n: u32, id: &str) -> Trigger {
        Trigger::Happened(Happened::ButtonWithoutEffect {
            button: Entity::from_raw_u32(n).unwrap(),
            id: id.into(),
        })
    }

    fn marked() -> Script {
        let mut script = Script::new(7);
        script.react(Trigger::GateMarked);
        assert_eq!(said(&mut script), [LineId::Gate]);
        script
    }

    #[test]
    fn each_line_is_said_once() {
        let mut script = Script::new(7);
        script.react(Trigger::Happened(Happened::PlayerJumped));
        script.react(Trigger::Happened(Happened::PlayerJumped));
        assert_eq!(said(&mut script), [LineId::FirstJump]);
        script.react(Trigger::Happened(Happened::PlayerJumped));
        assert_eq!(script.next_line(), None);
    }

    #[test]
    fn lines_come_out_in_order() {
        let mut script = Script::new(7);
        script.react(Trigger::Rested);
        script.react(Trigger::SignMarked);
        assert_eq!(said(&mut script), [LineId::Sanctuary, LineId::Sign]);
    }

    #[test]
    fn every_trigger_has_its_line() {
        let mut script = Script::new(7);
        let cases = [
            (Trigger::Start, LineId::Greeting),
            (Trigger::Happened(Happened::BareDivCreated), LineId::BareDiv),
            (Trigger::SignMarked, LineId::Sign),
            (
                Trigger::Happened(Happened::ButtonCreated),
                LineId::FirstButton,
            ),
            (Trigger::Happened(Happened::MimicBit), LineId::Mimic),
            (
                Trigger::Happened(Happened::NaranjosoSpotted),
                LineId::Spotted,
            ),
            (Trigger::Happened(Happened::NaranjosoKicked), LineId::Kicked),
        ];
        for (trigger, line) in cases {
            script.react(trigger);
            assert_eq!(said(&mut script), [line]);
        }
    }

    #[test]
    fn a_comment_of_the_moment_is_dropped_while_busy_and_comes_back() {
        let mut script = Script::new(7);
        script.react(Trigger::Start);
        assert_eq!(script.next_line(), Some(LineId::Greeting));
        script.react(Trigger::Happened(Happened::PlayerJumped));
        script.screen_free();
        assert_eq!(script.next_line(), None);
        script.react(Trigger::Happened(Happened::PlayerJumped));
        assert_eq!(said(&mut script), [LineId::FirstJump]);
    }

    #[test]
    fn the_name_grows_after_the_sanctuary_line() {
        let mut script = Script::new(7);
        script.react(Trigger::Rested);
        assert_eq!(script.name(), "_ _ _ _");
        assert_eq!(script.next_line(), Some(LineId::Sanctuary));
        assert_eq!(script.name(), "N _ _ _");
    }

    #[test]
    fn the_kick_needs_the_spotting_first() {
        let mut script = Script::new(7);
        script.react(Trigger::Happened(Happened::NaranjosoKicked));
        assert_eq!(script.next_line(), None);
    }

    #[test]
    fn three_wrong_buttons_say_the_three_lines() {
        let mut script = marked();
        for n in 1..=3 {
            script.react(wrong(n, "gatebtn"));
            assert_eq!(said(&mut script), [LineId::Attempt(n as u8)]);
        }
    }

    #[test]
    fn the_same_button_counts_once() {
        let mut script = marked();
        for _ in 0..5 {
            script.react(wrong(1, "gatebtn"));
        }
        assert_eq!(said(&mut script), [LineId::Attempt(1)]);
    }

    #[test]
    fn light_ids_do_not_count() {
        let mut script = marked();
        script.react(wrong(1, "lightbtn"));
        script.react(wrong(2, "Light-Button"));
        assert_eq!(script.next_line(), None);
    }

    #[test]
    fn nothing_before_marking_the_gate() {
        let mut script = Script::new(7);
        script.react(wrong(1, "gatebtn"));
        assert_eq!(script.next_line(), None);
        script.react(Trigger::GateMarked);
        assert_eq!(said(&mut script), [LineId::Gate]);
        script.react(wrong(1, "gatebtn"));
        assert_eq!(said(&mut script), [LineId::Attempt(1)]);
    }

    #[test]
    fn an_open_gate_ends_the_comments() {
        let mut script = marked();
        script.react(wrong(1, "gatebtn"));
        script.react(Trigger::GateOpened);
        assert_eq!(script.next_line(), None, "lo que estaba en la fila se cae");
        script.react(wrong(2, "gate"));
        assert_eq!(script.next_line(), None);
        script.forget();
        script.react(Trigger::GateMarked);
        script.react(wrong(3, "gate"));
        assert_eq!(script.next_line(), None);
    }

    #[test]
    fn later_attempts_speak_sometimes_and_never_repeat_in_a_row() {
        let mut script = marked();
        let mut loose = Vec::new();
        for n in 1..=303 {
            script.react(wrong(n, "nope"));
            loose.extend(
                said(&mut script)
                    .into_iter()
                    .filter(|l| matches!(l, LineId::Loose(_))),
            );
        }
        assert!((70..=130).contains(&loose.len()), "{}", loose.len());
        assert!(loose.windows(2).all(|w| w[0] != w[1]));
    }

    #[test]
    fn death_drops_the_queue_without_marking_lines_as_said() {
        let mut script = Script::new(7);
        script.react(Trigger::Happened(Happened::MimicBit));
        script.drop_queue();
        assert_eq!(script.next_line(), None);
        script.react(Trigger::Happened(Happened::MimicBit));
        assert_eq!(said(&mut script), [LineId::Mimic]);
    }

    #[test]
    fn death_does_not_skip_the_chain_of_gate_lines() {
        let mut script = marked();
        script.react(wrong(1, "gatebtn"));
        script.drop_queue();
        for n in 2..=4 {
            script.react(wrong(n, "gatebtn"));
            assert_eq!(said(&mut script), [LineId::Attempt(n as u8 - 1)]);
        }
    }

    /// Con la fila atrasada y muertes de por medio, lo que se oye tampoco repite.
    #[test]
    fn loose_lines_never_repeat_in_a_row_even_with_a_backlog() {
        for seed in 0..300 {
            let mut script = Script::new(seed);
            script.react(Trigger::GateMarked);
            let mut heard = Vec::new();
            for n in 1..=80 {
                script.react(wrong(n, "nope"));
                if n % 3 == 0 {
                    heard.extend(said(&mut script));
                }
                if n % 17 == 0 {
                    script.drop_queue();
                }
            }
            heard.extend(said(&mut script));
            heard.retain(|l| matches!(l, LineId::Loose(_)));
            assert!(
                heard.windows(2).all(|w| w[0] != w[1]),
                "semilla {seed}: {heard:?}"
            );
        }
    }

    #[test]
    fn forget_allows_the_greeting_again() {
        let mut script = Script::new(7);
        script.react(Trigger::Start);
        script.react(Trigger::Rested);
        said(&mut script);
        script.forget();
        assert_eq!(script.name(), "_ _ _ _");
        script.react(Trigger::Start);
        assert_eq!(said(&mut script), [LineId::Greeting]);
    }
}
