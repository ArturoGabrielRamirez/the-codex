//! Parte un elemento en renglones para leerlo junto al objeto: un atributo por renglón.
//!
//! Sale de [`highlight`], así que no valida y sirve con lo que haya escrito el jugador.

use crate::{Token, TokenKind, highlight};

/// Sangría del contenido entre las etiquetas.
const CONTENT_INDENT: usize = 2;

type Row = Vec<(String, TokenKind)>;

/// Los renglones de `source`, de hasta `cols` caracteres, con el tipo de cada tramo.
pub fn layout(source: &str, cols: usize) -> Vec<Vec<(String, TokenKind)>> {
    let mut rows = Rows::default();
    for token in highlight(source) {
        for text in split_tags(&token) {
            rows.add(text, token.kind);
        }
    }
    rows.done.iter().flat_map(|row| cut(row, cols)).collect()
}

/// Un tramo de etiquetas unidas (`></div>`) separado en cada una.
fn split_tags<'a>(token: &Token<'a>) -> Vec<&'a str> {
    if token.kind != TokenKind::Tag {
        return vec![token.text];
    }
    let mut pieces = Vec::new();
    let mut start = 0;
    for (at, ch) in token.text.char_indices() {
        if ch == '<' && at > start {
            pieces.push(&token.text[start..at]);
            start = at;
        }
        if ch == '>' {
            pieces.push(&token.text[start..=at]);
            start = at + 1;
        }
    }
    if start < token.text.len() {
        pieces.push(&token.text[start..]);
    }
    pieces
}

/// Los renglones a medio armar.
#[derive(Default)]
struct Rows {
    done: Vec<Row>,
    /// Columna del primer atributo, mientras se está dentro de una etiqueta de apertura.
    inside: Option<usize>,
    /// Cuántos atributos lleva la etiqueta.
    attributes: usize,
    /// El último renglón es de contenido: lo que siga de texto va con él.
    content: bool,
}

impl Rows {
    fn add(&mut self, text: &str, kind: TokenKind) {
        if kind == TokenKind::Tag && text.starts_with('<') {
            self.inside = (!text.starts_with("</")).then(|| text.chars().count() + 1);
            self.attributes = 0;
            self.start(0, text, kind);
        } else if kind == TokenKind::Tag {
            self.inside = None;
            self.push(text, kind);
        } else if let Some(column) = self.inside {
            match kind {
                TokenKind::Value => self.push(text, kind),
                _ => {
                    for word in text.split_whitespace() {
                        self.attribute(column, word, kind);
                    }
                }
            }
        } else if !text.trim().is_empty() {
            if self.content {
                self.push(text.trim_end(), kind);
            } else {
                self.start(CONTENT_INDENT, text.trim(), kind);
                self.content = true;
            }
        }
    }

    /// Un atributo (o `???`): el primero sigue a la etiqueta y cada otro va en su renglón. El `=`
    /// queda pegado al nombre.
    fn attribute(&mut self, column: usize, word: &str, kind: TokenKind) {
        if word.starts_with('=') {
            self.push(word, kind);
            return;
        }
        if self.attributes == 0 {
            self.push(" ", TokenKind::Attr);
            self.push(word, kind);
        } else {
            self.start(column, word, kind);
        }
        self.attributes += 1;
    }

    fn start(&mut self, indent: usize, text: &str, kind: TokenKind) {
        self.content = false;
        let mut row = Row::new();
        if indent > 0 {
            row.push((" ".repeat(indent), TokenKind::Attr));
        }
        row.push((text.to_string(), kind));
        self.done.push(row);
    }

    fn push(&mut self, text: &str, kind: TokenKind) {
        match self.done.last_mut() {
            Some(row) => row.push((text.to_string(), kind)),
            None => self.start(0, text, kind),
        }
    }
}

/// Corta un renglón largo en cualquier carácter; lo que sigue conserva su sangría.
fn cut(row: &Row, cols: usize) -> Vec<Row> {
    let cells: Vec<(char, TokenKind)> = row
        .iter()
        .flat_map(|(text, kind)| text.chars().map(move |c| (c, *kind)))
        .collect();
    let indent = cells.iter().take_while(|(c, _)| *c == ' ').count();
    let indent = if indent < cols / 2 { indent } else { 0 };
    let (first, rest) = cells.split_at(cells.len().min(cols.max(1)));
    let mut rows = vec![join(first)];
    for chunk in rest.chunks(cols.saturating_sub(indent).max(1)) {
        let mut cells = vec![(' ', TokenKind::Attr); indent];
        cells.extend_from_slice(chunk);
        rows.push(join(&cells));
    }
    rows
}

/// Las celdas vecinas del mismo tipo, juntas.
fn join(cells: &[(char, TokenKind)]) -> Row {
    let mut row = Row::new();
    for &(c, kind) in cells {
        match row.last_mut() {
            Some(last) if last.1 == kind => last.0.push(c),
            _ => row.push((c.to_string(), kind)),
        }
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(source: &str) -> Vec<String> {
        layout(source, 34)
            .iter()
            .map(|row| row.iter().map(|(text, _)| text.as_str()).collect())
            .collect()
    }

    const SKELETON: &str =
        r#"<div id="SKELETON_01" class="hostile" data-behavior="rebuild"></div>"#;

    #[test]
    fn an_attribute_per_row() {
        assert_eq!(
            rows(SKELETON),
            [
                r#"<div id="SKELETON_01""#,
                r#"     class="hostile""#,
                r#"     data-behavior="rebuild">"#,
                "</div>"
            ]
        );
    }

    #[test]
    fn content_has_its_own_row() {
        let source = r#"<div id="GATE_01">???</div>"#;
        assert_eq!(rows(source), [r#"<div id="GATE_01">"#, "  ???", "</div>"]);
        assert_eq!(layout(source, 34)[1].last().unwrap().1, TokenKind::Missing);
    }

    #[test]
    fn missing_inside_a_tag() {
        assert_eq!(
            rows(r#"<p id="SIGN_01" ???>"#),
            [r#"<p id="SIGN_01""#, "   ???>"]
        );
    }

    #[test]
    fn an_empty_element_has_no_empty_rows() {
        assert_eq!(rows("<div></div>"), ["<div>", "</div>"]);
        assert!(rows("").is_empty());
    }

    #[test]
    fn long_rows_are_cut() {
        let source = format!(r#"<div id="{}"></div>"#, "ñ".repeat(70));
        let all = rows(&source);
        assert!(all.iter().all(|r| r.chars().count() <= 34), "{all:?}");
    }

    #[test]
    fn nothing_is_lost() {
        let long = format!(r#"<div id="{}">Abrir la puerta</div>"#, "ñ".repeat(50));
        let squeeze = |s: &str| s.split_whitespace().collect::<String>();
        for full in [
            SKELETON,
            r#"<p id="SIGN_01" ???>"#,
            r#"<button  disabled id = a>x < y</button>"#,
            r#"<div id="a b"/>"#,
            &long,
        ] {
            for end in full.char_indices().map(|(i, _)| i).chain([full.len()]) {
                let source = &full[..end];
                assert_eq!(squeeze(&rows(source).concat()), squeeze(source), "{source}");
            }
        }
    }
}
