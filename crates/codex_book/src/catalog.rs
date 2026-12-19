use std::fmt;

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Concept,
    Finding,
    Skill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Lang {
    Skills,
    Html,
    Css,
    Js,
    World,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: String,
    pub kind: EntryKind,
    pub lang: Lang,
    pub title: String,
    pub initial: bool,
    pub teaser: bool,
    pub sections: Vec<(String, String)>,
}

impl Entry {
    pub fn section(&self, name: &str) -> Option<&str> {
        self.sections
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, t)| t.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub file: String,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.message)
    }
}

/// Formato: líneas `clave: valor` hasta la primera línea en blanco, y después secciones
/// `## Nombre` con su texto hasta la siguiente.
pub fn parse_entry(file: &str, source: &str) -> Result<Entry, ParseError> {
    let err = |message: String| ParseError {
        file: file.to_string(),
        message,
    };
    let source = source.replace("\r\n", "\n");
    let (head, body) = match source.split_once("\n\n") {
        Some(parts) => parts,
        None => (source.as_str(), ""),
    };

    let (mut id, mut kind, mut lang, mut title) = (None, None, None, None);
    let (mut initial, mut teaser) = (false, false);
    for line in head.lines().filter(|l| !l.trim().is_empty()) {
        let Some((key, value)) = line.split_once(':') else {
            return Err(err(format!("línea de cabecera sin `clave: valor`: {line}")));
        };
        let value = value.trim();
        match key.trim() {
            "id" => id = Some(value.to_string()),
            "title" => title = Some(value.to_string()),
            "kind" => {
                kind = Some(match value {
                    "concept" => EntryKind::Concept,
                    "finding" => EntryKind::Finding,
                    "skill" => EntryKind::Skill,
                    other => return Err(err(format!("kind desconocido: {other}"))),
                })
            }
            "lang" => {
                lang = Some(match value {
                    "skills" => Lang::Skills,
                    "html" => Lang::Html,
                    "css" => Lang::Css,
                    "js" => Lang::Js,
                    "world" => Lang::World,
                    other => return Err(err(format!("lang desconocido: {other}"))),
                })
            }
            "initial" => initial = value == "true",
            "teaser" => teaser = value == "true",
            other => return Err(err(format!("clave desconocida: {other}"))),
        }
    }
    let id = id
        .filter(|v| !v.is_empty())
        .ok_or_else(|| err("falta `id`".into()))?;
    let kind = kind.ok_or_else(|| err("falta `kind`".into()))?;
    let lang = lang.ok_or_else(|| err("falta `lang`".into()))?;
    let title = title
        .filter(|v| !v.is_empty())
        .ok_or_else(|| err("falta `title`".into()))?;

    let mut sections: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            sections.push((name.trim().to_string(), String::new()));
        } else if let Some((_, text)) = sections.last_mut() {
            text.push_str(line);
            text.push('\n');
        }
    }
    for (_, text) in &mut sections {
        *text = text.trim().to_string();
    }
    let entry = Entry {
        id,
        kind,
        lang,
        title,
        initial,
        teaser,
        sections,
    };
    let required = match kind {
        EntryKind::Concept => "En el juego",
        EntryKind::Finding => "Qué es",
        EntryKind::Skill => "Cómo se usa",
    };
    if entry.section(required).is_none() {
        return Err(err(format!("falta la sección `## {required}`")));
    }
    Ok(entry)
}

#[derive(Resource, Debug, Default)]
pub struct Catalog {
    pub entries: Vec<Entry>,
}

impl Catalog {
    pub fn from_sources(sources: &[(&str, &str)]) -> Result<Catalog, ParseError> {
        let mut entries: Vec<Entry> = Vec::new();
        for (file, source) in sources {
            let entry = parse_entry(file, source)?;
            if entries.iter().any(|e| e.id == entry.id) {
                return Err(ParseError {
                    file: file.to_string(),
                    message: format!("id repetido: {}", entry.id),
                });
            }
            entries.push(entry);
        }
        Ok(Catalog { entries })
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONCEPT: &str = "id: html.x\nkind: concept\nlang: html\ntitle: Equis\n\n## Qué es\nUna cosa.\n\n## En el juego\nSe usa así.\n";
    const FINDING: &str =
        "id: finding.y\nkind: finding\nlang: world\ntitle: Ye\n\n## Qué es\nAlgo hallado.\n";

    #[test]
    fn parses_a_concept_with_all_its_sections() {
        let e = parse_entry("x.txt", CONCEPT).unwrap();
        assert_eq!(e.id, "html.x");
        assert_eq!(e.kind, EntryKind::Concept);
        assert_eq!(e.lang, Lang::Html);
        assert_eq!(e.title, "Equis");
        assert_eq!(e.section("Qué es"), Some("Una cosa."));
        assert_eq!(e.section("En el juego"), Some("Se usa así."));
    }

    #[test]
    fn a_skill_needs_how_it_is_used() {
        let ok = "id: skill.x\nkind: skill\nlang: skills\ntitle: X\n\n## Qué es\na\n\n## Cómo se usa\nb\n";
        assert_eq!(parse_entry("s", ok).unwrap().kind, EntryKind::Skill);
        let bad = ok.replace("## Cómo se usa", "## Otra");
        assert!(
            parse_entry("s", &bad)
                .unwrap_err()
                .message
                .contains("Cómo se usa")
        );
    }

    #[test]
    fn parses_a_finding_with_only_what_it_is() {
        let e = parse_entry("y.txt", FINDING).unwrap();
        assert_eq!(e.kind, EntryKind::Finding);
        assert_eq!(e.section("Qué es"), Some("Algo hallado."));
    }

    #[test]
    fn initial_and_teaser_default_to_false_and_can_be_set() {
        let e = parse_entry("x.txt", CONCEPT).unwrap();
        assert!(!e.initial && !e.teaser);
        let src = CONCEPT.replace("title: Equis", "title: Equis\ninitial: true\nteaser: true");
        let e = parse_entry("x.txt", &src).unwrap();
        assert!(e.initial && e.teaser);
    }

    #[test]
    fn a_concept_without_in_the_game_is_an_error() {
        let src = "id: a\nkind: concept\nlang: html\ntitle: A\n\n## Qué es\nHola.\n";
        assert!(
            parse_entry("a.txt", src)
                .unwrap_err()
                .message
                .contains("En el juego")
        );
    }

    #[test]
    fn a_finding_without_what_it_is_is_an_error() {
        let src = "id: a\nkind: finding\nlang: world\ntitle: A\n\n## Otra\nHola.\n";
        assert!(
            parse_entry("a.txt", src)
                .unwrap_err()
                .message
                .contains("Qué es")
        );
    }

    #[test]
    fn an_unknown_key_a_bad_kind_or_a_missing_id_is_an_error() {
        let bad_key = CONCEPT.replace("title: Equis", "title: Equis\nfoo: 1");
        assert!(
            parse_entry("a", &bad_key)
                .unwrap_err()
                .message
                .contains("foo")
        );
        let bad_kind = CONCEPT.replace("concept", "idea");
        assert!(
            parse_entry("a", &bad_kind)
                .unwrap_err()
                .message
                .contains("kind")
        );
        let bad_lang = CONCEPT.replace("lang: html", "lang: rust");
        assert!(
            parse_entry("a", &bad_lang)
                .unwrap_err()
                .message
                .contains("lang")
        );
        let no_id = CONCEPT.replace("id: html.x\n", "");
        assert!(parse_entry("a", &no_id).unwrap_err().message.contains("id"));
    }

    #[test]
    fn the_error_names_the_file() {
        let e = parse_entry("mal.txt", "").unwrap_err();
        assert_eq!(e.file, "mal.txt");
        assert!(e.to_string().starts_with("mal.txt:"));
    }

    #[test]
    fn duplicate_ids_are_an_error_in_from_sources() {
        let e = Catalog::from_sources(&[("a.txt", CONCEPT), ("b.txt", CONCEPT)]).unwrap_err();
        assert_eq!(e.file, "b.txt");
        assert!(e.message.contains("repetido"));
    }

    #[test]
    fn parsing_never_panics_on_odd_input() {
        for src in [
            "",
            "id: a",
            "##",
            "\n\n",
            "id: a\r\nkind: finding\r\nlang: world\r\ntitle: T\r\n\r\n## \r\n## Qué es\r\nok\r\n",
        ] {
            let _ = parse_entry("odd.txt", src);
        }
        let ok = "id: a\r\nkind: finding\r\nlang: world\r\ntitle: T\r\n\r\n## Qué es\r\nok\r\n";
        assert_eq!(parse_entry("o", ok).unwrap().section("Qué es"), Some("ok"));
    }
}
