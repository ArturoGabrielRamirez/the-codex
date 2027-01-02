//! Los textos largos se cortan en páginas de dos renglones, entre palabras.

use codex_hack::wrap_words;

/// Ancho de un renglón, en caracteres.
const LINE_CHARS: usize = 44;
const PAGE_LINES: usize = 2;

/// Ancho de un renglón de la caja del Hacker Mode, en caracteres.
const BOX_CHARS: usize = 27;

/// Las páginas de `text`, con `\n` entre los renglones de cada una.
pub fn paginate(text: &str) -> Vec<String> {
    wrap_words(text, LINE_CHARS)
        .chunks(PAGE_LINES)
        .map(|page| page.join("\n"))
        .collect()
}

/// Una página del globo acomodada en los renglones angostos de la caja: mismas palabras, sin
/// pasar de página.
pub(crate) fn rewrap(page: &str) -> String {
    wrap_words(page, BOX_CHARS).join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LineId;

    #[test]
    fn pages_keep_every_word_and_at_most_two_lines() {
        for line in LineId::all() {
            let pages = paginate(line.text());
            for page in &pages {
                assert!(page.lines().count() <= 2, "{page}");
                assert!(page.lines().all(|l| l.chars().count() <= 44), "{page}");
            }
            assert_eq!(pages.join(" ").replace('\n', " "), line.text());
        }
    }

    #[test]
    fn every_line_fits_in_the_box() {
        /// Los renglones que entran en la caja debajo del nombre.
        const BOX_LINES: usize = 4;
        for line in LineId::all() {
            for page in paginate(line.text()) {
                let boxed = rewrap(&page);
                assert!(boxed.lines().count() <= BOX_LINES, "{boxed}");
                assert!(boxed.lines().all(|l| l.chars().count() <= 27), "{boxed}");
                assert_eq!(boxed.replace('\n', " "), page.replace('\n', " "));
            }
        }
    }
}
