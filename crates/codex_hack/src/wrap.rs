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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_kept_whole() {
        assert_eq!(wrap_words("uno dos tres", 7), ["uno dos", "tres"]);
        assert_eq!(wrap_words("año ñandú", 4), ["año", "ñandú"]);
    }
}
