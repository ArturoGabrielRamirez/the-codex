//! Lo que dice NAVI. Los textos salen de las tablas del diseño
//! (`docs/superpowers/specs/2026-12-26-navi-dialogue-design.md`); quien revise el tono solo
//! tiene que tocar este archivo.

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
}

impl LineId {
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
