//! Cortar texto en renglones, para la consola y la caja de NAVI.

/// Renglones de hasta `cols` caracteres, cortando entre palabras. Una palabra más larga que
/// `cols` queda sola en su renglón.
pub fn wrap_words(text: &str, cols: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= cols => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// El mensaje de un error en dos renglones de hasta `cols`: entre palabras y, si así no entra,
/// en cualquier carácter.
pub(crate) fn wrap_message(text: &str, cols: usize) -> Vec<String> {
    let lines = wrap_words(text, cols);
    if lines.len() <= 2 && lines.iter().all(|line| line.chars().count() <= cols) {
        return lines;
    }
    let chars: Vec<char> = text.chars().collect();
    chars.chunks(cols).map(|c| c.iter().collect()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_kept_whole() {
        assert_eq!(wrap_words("uno dos tres", 7), ["uno dos", "tres"]);
        assert_eq!(wrap_words("año ñandú", 4), ["año", "ñandú"]);
    }
}
