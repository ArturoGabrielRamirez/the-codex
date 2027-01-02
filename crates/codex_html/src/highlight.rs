//! Corta HTML en tramos con su tipo, para pintarlos de distinto color.
//!
//! No valida nada: sirve igual con una línea a medio escribir y nunca cambia el texto. Las reglas
//! de qué se puede aplicar son de [`crate::parse`].

/// Qué es cada tramo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    /// `<`, `</`, el nombre de la etiqueta, `>` y `/>`.
    Tag,
    /// Dentro de una etiqueta: espacios, nombres de atributo y `=`.
    Attr,
    /// Un valor de atributo, con sus comillas.
    Value,
    /// Lo que va entre etiquetas.
    Text,
    /// `???`: lo que todavía falta.
    Missing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    pub text: &'a str,
    pub kind: TokenKind,
}

/// Dónde está el recorrido.
#[derive(Clone, Copy)]
enum State {
    Outside,
    /// Entre el nombre de la etiqueta y su `>`.
    Inside,
    /// Después de `=`, esperando el valor.
    Value,
}

/// Los tramos de `source`, en orden. Unidos dan `source`; los vecinos del mismo tipo van juntos.
pub fn highlight(source: &str) -> Vec<Token<'_>> {
    let mut runs: Vec<(usize, usize, TokenKind)> = Vec::new();
    let mut state = State::Outside;
    let mut at = 0;
    while at < source.len() {
        let rest = &source[at..];
        let ch = rest.chars().next().expect("queda texto");
        let (len, kind) = match state {
            State::Outside if opens_tag(rest) => {
                state = State::Inside;
                (name_len(rest), TokenKind::Tag)
            }
            State::Outside | State::Inside if rest.starts_with("???") => (3, TokenKind::Missing),
            State::Outside => (ch.len_utf8(), TokenKind::Text),
            State::Inside | State::Value if ch == '>' => {
                state = State::Outside;
                (1, TokenKind::Tag)
            }
            State::Inside if rest.starts_with("/>") => {
                state = State::Outside;
                (2, TokenKind::Tag)
            }
            State::Inside | State::Value if ch == '"' || ch == '\'' => {
                state = State::Inside;
                // Sin cerrar, llega hasta el final.
                let len = rest[1..].find(ch).map_or(rest.len(), |end| end + 2);
                (len, TokenKind::Value)
            }
            State::Inside => {
                if ch == '=' {
                    state = State::Value;
                }
                (ch.len_utf8(), TokenKind::Attr)
            }
            State::Value if ch.is_whitespace() => (ch.len_utf8(), TokenKind::Attr),
            State::Value => {
                state = State::Inside;
                let len = rest
                    .find(|c: char| c.is_whitespace() || c == '>')
                    .unwrap_or(rest.len());
                (len, TokenKind::Value)
            }
        };
        match runs.last_mut() {
            Some(run) if run.2 == kind => run.1 = at + len,
            _ => runs.push((at, at + len, kind)),
        }
        at += len;
    }
    runs.into_iter()
        .map(|(start, end, kind)| Token {
            text: &source[start..end],
            kind,
        })
        .collect()
}

/// Si `rest` empieza una etiqueta: `<a` o `</`. Un `<` suelto es texto.
fn opens_tag(rest: &str) -> bool {
    let mut chars = rest.chars();
    chars.next() == Some('<')
        && chars
            .next()
            .is_some_and(|c| c == '/' || c.is_ascii_alphabetic())
}

/// Largo de `<nombre` o `</nombre`.
fn name_len(rest: &str) -> usize {
    let skip = if rest.starts_with("</") { 2 } else { 1 };
    rest[skip..]
        .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
        .map_or(rest.len(), |end| skip + end)
}

#[cfg(test)]
mod tests {
    use super::TokenKind::*;
    use super::*;

    fn kinds(s: &str) -> Vec<(&str, TokenKind)> {
        highlight(s).into_iter().map(|t| (t.text, t.kind)).collect()
    }

    #[test]
    fn a_button_has_every_kind() {
        assert_eq!(
            kinds(r#"<button id="a">Abrir</button>"#),
            [
                ("<button", Tag),
                (" id=", Attr),
                (r#""a""#, Value),
                (">", Tag),
                ("Abrir", Text),
                ("</button>", Tag),
            ]
        );
    }

    #[test]
    fn question_marks_are_missing_in_text_and_inside_a_tag() {
        assert_eq!(kinds(r#"<div id="G">???</div>"#)[4], ("???", Missing));
        assert!(kinds(r#"<p id="SIGN_01" ???>"#).contains(&("???", Missing)));
        assert!(!kinds(r#"<p id="???">"#).iter().any(|t| t.1 == Missing));
    }

    #[test]
    fn an_open_quote_reaches_the_end() {
        assert_eq!(
            kinds(r#"<div id="a> b"#),
            [("<div", Tag), (" id=", Attr), (r#""a> b"#, Value)]
        );
    }

    #[test]
    fn a_loose_less_than_is_text() {
        assert_eq!(kinds("3 < 5"), [("3 < 5", Text)]);
    }

    #[test]
    fn the_pieces_always_add_up_to_the_source() {
        let full = r#"<div class="año" data-x='ñ' b=c>¿Sí? < 3 ???</div> /scan <br/>"#;
        for end in full.char_indices().map(|(i, _)| i).chain([full.len()]) {
            let source = &full[..end];
            let joined: String = highlight(source).iter().map(|t| t.text).collect();
            assert_eq!(joined, source);
        }
    }
}
