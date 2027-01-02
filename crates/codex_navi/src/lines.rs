//! Lo que dice NAVI. Los textos salen de las tablas del diseño
//! (`docs/superpowers/specs/2026-12-26-navi-dialogue-design.md`); quien revise el tono solo
//! tiene que tocar este archivo.

use codex_core::CodeResult;

/// Las clases de fallo que NAVI comenta.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Failure {
    Syntax,
    Denied,
    Unsupported,
    /// Un botón al que nadie contestó. Las otras tres salen de escribir código.
    NoEffect,
}

impl Failure {
    /// `None` si el resultado no es un fallo.
    pub fn of(result: CodeResult) -> Option<Failure> {
        match result {
            CodeResult::Applied => None,
            CodeResult::NoEffect => Some(Failure::NoEffect),
            CodeResult::Unsupported => Some(Failure::Unsupported),
            CodeResult::SyntaxError => Some(Failure::Syntax),
            CodeResult::Denied => Some(Failure::Denied),
        }
    }
}

/// Cada cosa que NAVI puede decir.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineId {
    Greeting,
    FirstJump,
    Mimic,
    Sanctuary,
    Gate,
    FirstButton,
    BareDiv,
    Spotted,
    Kicked,
    Sign,
    /// Los tres primeros intentos fallidos con la compuerta: 1 a 3.
    Attempt(u8),
    /// Las frases sueltas de los intentos siguientes: 0 a 2.
    Loose(u8),
    /// La primera vez que el jugador choca con esta clase de fallo.
    First(Failure),
    /// Cuando ya falló varias veces seguidas de la misma manera.
    Stuck(Failure),
}

impl LineId {
    /// Todas las líneas, para las pruebas de tamaño.
    #[cfg(test)]
    pub(crate) fn all() -> Vec<LineId> {
        use Failure::*;
        let mut lines = vec![
            Self::Greeting,
            Self::FirstJump,
            Self::Mimic,
            Self::Sanctuary,
            Self::Gate,
            Self::FirstButton,
            Self::BareDiv,
            Self::Spotted,
            Self::Kicked,
            Self::Sign,
        ];
        lines.extend((1..=3).map(Self::Attempt));
        lines.extend((0..3).map(Self::Loose));
        for failure in [Syntax, Denied, Unsupported, NoEffect] {
            lines.extend([Self::First(failure), Self::Stuck(failure)]);
        }
        lines
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::Greeting => {
                "¿H-hola? ¿Hay alguien… del otro lado? No sé bien quién soy. Sé que esto se está \
                 rompiendo. Y sé que vos podés arreglarlo."
            }
            Self::FirstJump => "Bien. Tenés piernas. Es un comienzo.",
            Self::Mimic => "Ok. Lección aprendida: mirar antes de tocar. La aprendimos los dos.",
            Self::Sanctuary => {
                "N… Me acuerdo de una N. Y de que antes había un equilibrio. Ahora puedo darte \
                 acceso a la estructura."
            }
            Self::Gate => {
                "Alguien escribió lo que esta compuerta necesita. Está ahí, a la vista. ¿Lo leemos?"
            }
            Self::FirstButton => "Eso no estaba ahí hasta que vos lo escribiste.",
            Self::BareDiv => {
                "Eso es estructura. Para pararte arriba necesita estar hecho de algo… o apoyado en \
                 algo."
            }
            Self::Spotted => "Creo que le caíste bien.",
            Self::Kicked => "Retiro lo dicho.",
            Self::Sign => "Con lo que tenemos hoy no alcanza. Lo marqué para cuando volvamos.",
            Self::Attempt(1) => {
                "Me parece que la compuerta está esperando que la llamen… y ese no fue."
            }
            Self::Attempt(2) => "Mmm. Capaz el problema no es el botón, sino cómo se llama.",
            Self::Attempt(_) => "Nop, así tampoco. A ver… ¿qué nombre decía que esperaba?",
            Self::Loose(0) => "La compuerta ni se inmutó.",
            Self::Loose(1) => "Sigue sin darse por aludida.",
            Self::Loose(_) => "Yo que vos le volvería a preguntar a ella qué espera.",
            Self::First(Failure::Syntax) => {
                "Eso no llegó a ser código. Algo quedó a medio escribir."
            }
            Self::Stuck(Failure::Syntax) => {
                "Miralo de a pares: lo que se abre, se cierra. Las comillas también."
            }
            Self::First(Failure::Denied) => "Está bien escrito. Lo que falta es con qué hacerlo.",
            Self::Stuck(Failure::Denied) => {
                "Las palabras no alcanzan. Fijate qué te queda y qué llevás encima."
            }
            Self::First(Failure::Unsupported) => {
                "Eso puede existir, pero acá todavía no lo entienden."
            }
            Self::Stuck(Failure::Unsupported) => {
                "Probá con algo que este lugar ya conozca. El Codex tiene anotado qué se puede."
            }
            Self::First(Failure::NoEffect) => "El botón está. Pero nadie contestó.",
            Self::Stuck(Failure::NoEffect) => {
                "Los mecanismos contestan a un nombre exacto. Mirá las cosas por dentro."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_lines_match_the_spec() {
        assert_eq!(
            LineId::Attempt(3).text(),
            "Nop, así tampoco. A ver… ¿qué nombre decía que esperaba?"
        );
    }
}
