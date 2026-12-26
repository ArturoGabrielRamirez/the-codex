//! Los textos largos se cortan en páginas de dos renglones, entre palabras.

/// Ancho de un renglón, en caracteres.
const LINE_CHARS: usize = 44;
const PAGE_LINES: usize = 2;

/// Las páginas de `text`, con `\n` entre los renglones de cada una.
pub fn paginate(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= LINE_CHARS => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
        .chunks(PAGE_LINES)
        .map(|page| page.join("\n"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LineId;

    #[test]
    fn pages_keep_every_word_and_at_most_two_lines() {
        let fixed = [
            LineId::Greeting,
            LineId::FirstJump,
            LineId::Mimic,
            LineId::Sanctuary,
            LineId::Gate,
            LineId::FirstButton,
            LineId::BareDiv,
            LineId::Spotted,
            LineId::Kicked,
            LineId::Sign,
        ];
        let numbered = (1..=3)
            .map(LineId::Attempt)
            .chain((0..3).map(LineId::Loose));
        for line in fixed.into_iter().chain(numbered) {
            let pages = paginate(line.text());
            for page in &pages {
                assert!(page.lines().count() <= 2, "{page}");
                assert!(page.lines().all(|l| l.chars().count() <= 44), "{page}");
            }
            assert_eq!(pages.join(" ").replace('\n', " "), line.text());
        }
    }
}
