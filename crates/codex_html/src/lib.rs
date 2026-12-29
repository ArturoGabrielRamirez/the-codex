//! Parser del subconjunto de HTML que el jugador puede escribir en el
//! Hacker Mode.
//!
//! Se parsea HTML real con `html5ever` (D-009: lo que se escribe funciona igual
//! en un navegador) como fragmento con contexto `<body>`, y después se valida el
//! subconjunto habilitado en esta pieza: las etiquetas `button` y `div` con los
//! atributos `id`, `class`, `type` y `data-*`. Lo válido pero no habilitado es
//! [`CodeError::Unsupported`]; el HTML roto es [`CodeError::SyntaxError`].

mod highlight;
mod layout;

pub use highlight::{Token, TokenKind, highlight};
pub use layout::layout;

use std::cell::Cell;

use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::tokenizer::{
    BufferQueue, TagKind, Token as HtmlToken, TokenSink, TokenSinkResult, Tokenizer,
};
use html5ever::tree_builder::TreeBuilderOpts;
use html5ever::{ParseOpts, QualName, local_name, ns, parse_fragment};
use markup5ever_rcdom::{Handle, NodeData, RcDom};

/// Etiquetas habilitadas en esta pieza.
const ALLOWED_TAGS: &[&str] = &["button", "div"];

/// Atributos habilitados, además de los `data-*`.
const ALLOWED_ATTRS: &[&str] = &["id", "class", "type"];

/// Mensaje de `SyntaxError` para cualquier error de análisis. No se muestra el
/// detalle de html5ever: está en inglés y con jerga interna del parser.
const SYNTAX_ERROR_MESSAGE: &str =
    "el HTML está mal formado: revisá que cada etiqueta y cada comilla se cierren";

/// Pista para el error más probable: cerrar un botón con `/>`.
const SELF_CLOSING_HINT: &str = "los botones se cierran con </button>, no con />";

/// Lo mismo para un `div`.
const SELF_CLOSING_DIV_HINT: &str = "los div se cierran con </div>, no con />";

/// Un elemento de primer nivel ya validado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    /// Nombre de la etiqueta, en minúsculas.
    pub tag: String,
    /// Atributos en el orden en que se escribieron; nombres en minúsculas.
    pub attrs: Vec<(String, String)>,
    /// Texto del elemento, sin los espacios de los bordes (como lo muestra el
    /// navegador dentro de un botón).
    pub text: String,
}

impl Element {
    /// El elemento como HTML: `<tag a="v">texto</tag>`, con los atributos en el orden en que se
    /// escribieron y el texto y los valores escapados.
    pub fn to_html(&self) -> String {
        let mut html = format!("<{}", self.tag);
        for (name, value) in &self.attrs {
            let value = value.replace('&', "&amp;").replace('"', "&quot;");
            html.push_str(&format!(" {name}=\"{value}\""));
        }
        let text = self
            .text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        html.push_str(&format!(">{text}</{}>", self.tag));
        html
    }

    /// Valor del atributo `name`, si está.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(attr_name, _)| attr_name == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Por qué el código no se puede aplicar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeError {
    /// HTML roto: el navegador lo repararía, pero no es lo que se escribió.
    SyntaxError(String),
    /// HTML válido que todavía no está habilitado.
    Unsupported(String),
}

/// Parsea `source` y devuelve sus elementos de primer nivel, en orden.
///
/// Sin nada más que espacios devuelve `Ok(vec![])`. Los comentarios se ignoran,
/// igual que en el navegador.
///
/// # Regla de `SyntaxError`
///
/// Todo error de análisis que reporta `html5ever` es `SyntaxError`, con una sola
/// excepción tolerable. La especificación ya distingue lo correcto de lo roto:
/// `<p>x` sin cierre no da error (el cierre de `p` es opcional) y queda como
/// `Unsupported`; `<button>x` sin cierre, una comilla sin cerrar, una etiqueta
/// cortada al final, un atributo repetido, `<button/>` o botones anidados sí dan
/// error y son `SyntaxError`. El mensaje es siempre en español y genérico
/// ([`SYNTAX_ERROR_MESSAGE`]), salvo `<button/>`, que trae su propia pista
/// ([`SELF_CLOSING_HINT`]).
///
/// La excepción: un documento completo (`<!DOCTYPE>`, `<html>`, `<head>`,
/// `<body>`) es HTML válido, pero dentro de un fragmento de `<body>` el parser
/// lo reporta como error. Si los errores vienen solo de eso, es decir, si el
/// tokenizador no encontró errores propios (léxicos) y sí alguna de esas
/// etiquetas, el resultado es `Unsupported`.
pub fn parse(source: &str) -> Result<Vec<Element>, CodeError> {
    let dom = parse_fragment(
        RcDom::default(),
        ParseOpts {
            tree_builder: TreeBuilderOpts {
                exact_errors: true,
                ..Default::default()
            },
            ..Default::default()
        },
        QualName::new(None, ns!(html), local_name!("body")),
        vec![],
        false,
    )
    .one(source);

    if !dom.errors.borrow().is_empty() {
        let scan = scan_tokens(source);
        if !scan.lexical_error && scan.document_tag {
            return Err(CodeError::Unsupported(
                "un documento completo no está habilitado: escribí solo el elemento".into(),
            ));
        }
        let message = match scan.self_closing {
            Some("button") => SELF_CLOSING_HINT,
            Some(_) => SELF_CLOSING_DIV_HINT,
            None => SYNTAX_ERROR_MESSAGE,
        };
        return Err(CodeError::SyntaxError(message.into()));
    }

    // El fragmento queda dentro de un `<html>` raíz que crea el parser.
    let root = dom
        .document
        .children
        .borrow()
        .first()
        .cloned()
        .expect("parse_fragment siempre crea un elemento raíz");
    let children = root.children.borrow();
    let mut elements = Vec::new();
    for node in children.iter() {
        match &node.data {
            NodeData::Text { contents } => {
                if !contents.borrow().trim().is_empty() {
                    return Err(CodeError::Unsupported(
                        "el texto suelto, fuera de una etiqueta, no está habilitado".into(),
                    ));
                }
            }
            NodeData::Element { .. } => elements.push(element(node)?),
            _ => {}
        }
    }
    Ok(elements)
}

/// Valida un elemento habilitado y extrae su etiqueta, atributos y texto.
/// Dentro de un elemento solo se admite texto (y comentarios).
fn element(node: &Handle) -> Result<Element, CodeError> {
    let NodeData::Element { name, attrs, .. } = &node.data else {
        unreachable!("solo se llama con elementos");
    };
    let tag = name.local.to_string();
    if name.ns != ns!(html) || !ALLOWED_TAGS.contains(&tag.as_str()) {
        return Err(CodeError::Unsupported(format!(
            "la etiqueta <{tag}> no está habilitada"
        )));
    }

    let mut pairs = Vec::new();
    for attr in attrs.borrow().iter() {
        let attr_name = attr.name.local.to_string();
        let is_data = attr_name.len() > "data-".len() && attr_name.starts_with("data-");
        if !is_data && !ALLOWED_ATTRS.contains(&attr_name.as_str()) {
            return Err(CodeError::Unsupported(format!(
                "el atributo {attr_name} no está habilitado en <{tag}>"
            )));
        }
        pairs.push((attr_name, attr.value.to_string()));
    }

    let mut text = String::new();
    for child in node.children.borrow().iter() {
        match &child.data {
            NodeData::Text { contents } => text.push_str(&contents.borrow()),
            NodeData::Element { name, .. } => {
                return Err(CodeError::Unsupported(format!(
                    "la etiqueta <{}> no está habilitada dentro de <{tag}>",
                    name.local
                )));
            }
            _ => {}
        }
    }

    Ok(Element {
        tag,
        attrs: pairs,
        text: text.trim().to_string(),
    })
}

/// Lo que el tokenizador vio por sí solo, sin el árbol.
#[derive(Default)]
struct TokenScan {
    /// Error léxico: comilla sin cerrar, etiqueta cortada, referencia inválida…
    lexical_error: Cell<bool>,
    /// Alguna marca de documento completo: DOCTYPE, `html`, `head` o `body`.
    document_tag: Cell<bool>,
    /// Un `<button ... />` o `<div ... />`: el navegador lo deja abierto, así que es error.
    /// Guarda la primera etiqueta que se cerró así.
    self_closing: Cell<Option<&'static str>>,
}

struct ScanResult {
    lexical_error: bool,
    document_tag: bool,
    self_closing: Option<&'static str>,
}

impl TokenSink for TokenScan {
    type Handle = ();

    fn process_token(&self, token: HtmlToken, _line_number: u64) -> TokenSinkResult<()> {
        match token {
            HtmlToken::ParseError(_) => self.lexical_error.set(true),
            HtmlToken::DoctypeToken(_) => self.document_tag.set(true),
            HtmlToken::TagToken(tag)
                if tag.kind == TagKind::StartTag
                    && tag.self_closing
                    && matches!(tag.name, local_name!("button") | local_name!("div")) =>
            {
                if self.self_closing.get().is_none() {
                    let name = if tag.name == local_name!("button") {
                        "button"
                    } else {
                        "div"
                    };
                    self.self_closing.set(Some(name));
                }
            }
            HtmlToken::TagToken(tag)
                if matches!(
                    tag.name,
                    local_name!("html") | local_name!("head") | local_name!("body")
                ) =>
            {
                self.document_tag.set(true);
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

/// Pasa `source` solo por el tokenizador, para separar los errores léxicos de
/// los del árbol. Solo se usa cuando el fragmento ya tuvo errores.
fn scan_tokens(source: &str) -> ScanResult {
    let input = BufferQueue::default();
    input.push_back(StrTendril::from_slice(source));
    let tokenizer = Tokenizer::new(TokenScan::default(), Default::default());
    let _ = tokenizer.feed(&input);
    tokenizer.end();
    ScanResult {
        lexical_error: tokenizer.sink.lexical_error.get(),
        document_tag: tokenizer.sink.document_tag.get(),
        self_closing: tokenizer.sink.self_closing.get(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(source: &str) -> Element {
        let mut elements = parse(source).expect("debería parsear");
        assert_eq!(elements.len(), 1, "se esperaba un elemento: {elements:?}");
        elements.remove(0)
    }

    fn is_unsupported(source: &str) -> bool {
        matches!(parse(source), Err(CodeError::Unsupported(_)))
    }

    fn is_syntax_error(source: &str) -> bool {
        matches!(parse(source), Err(CodeError::SyntaxError(_)))
    }

    #[test]
    fn parses_the_spec_example() {
        let element = one(r#"<button id="light-btn">Luz</button>"#);
        assert_eq!(element.tag, "button");
        assert_eq!(element.attr("id"), Some("light-btn"));
        assert_eq!(element.text, "Luz");
    }

    #[test]
    fn is_case_and_quote_insensitive() {
        let element = one("<BUTTON ID='x'>a</BUTTON>");
        assert_eq!(element.tag, "button");
        assert_eq!(element.attr("id"), Some("x"));
    }

    #[test]
    fn empty_or_blank_is_ok_and_empty() {
        assert_eq!(parse(""), Ok(vec![]));
        assert_eq!(parse("   "), Ok(vec![]));
    }

    #[test]
    fn unknown_tag_is_unsupported() {
        assert!(is_unsupported("<p></p>"));
        assert!(is_unsupported("<button><b>x</b></button>"));
    }

    #[test]
    fn forbidden_attributes_are_unsupported() {
        assert!(is_unsupported(r#"<button style="color: red">x</button>"#));
        assert!(is_unsupported(r#"<button onclick="alert(1)">x</button>"#));
        assert!(is_unsupported(r#"<button href="/x">x</button>"#));

        let element = one(r#"<button class="c" type="button" data-x="1">x</button>"#);
        assert_eq!(element.attr("class"), Some("c"));
        assert_eq!(element.attr("type"), Some("button"));
        assert_eq!(element.attr("data-x"), Some("1"));
    }

    #[test]
    fn loose_text_is_unsupported() {
        assert!(is_unsupported("hola"));
        assert!(is_unsupported(r#"<button id="a">x</button> hola"#));
    }

    #[test]
    fn broken_html_is_a_syntax_error() {
        assert!(is_syntax_error(r#"<button id="a""#));
        assert!(is_syntax_error(r#"<button id="a>x</button>"#));
    }

    #[test]
    fn two_elements_are_returned_in_order() {
        let elements = parse(r#"<button id="a">uno</button><button id="b">dos</button>"#).unwrap();
        assert_eq!(elements.len(), 2);
        assert_eq!(elements[0].attr("id"), Some("a"));
        assert_eq!(elements[0].text, "uno");
        assert_eq!(elements[1].attr("id"), Some("b"));
        assert_eq!(elements[1].text, "dos");
    }

    // Pruebas extra: fijan la regla de `SyntaxError` documentada en `parse`.

    #[test]
    fn unclosed_or_misnested_buttons_are_syntax_errors() {
        assert!(is_syntax_error("<button>x"));
        assert!(is_syntax_error("<button>x</button"));
        assert!(is_syntax_error("<button/>"));
        assert!(is_syntax_error("<button><button>x</button></button>"));
        assert!(is_syntax_error("<button id=a id=b>x</button>"));
        assert!(is_syntax_error("<button>x</button><"));
    }

    #[test]
    fn valid_html_with_optional_end_tag_is_unsupported() {
        assert!(is_unsupported("<p>x"));
        assert!(is_unsupported("<br>"));
        assert!(is_unsupported("<svg></svg>"));
        assert!(is_unsupported(r#"<button data-="1">x</button>"#));
    }

    #[test]
    fn a_full_document_is_unsupported_not_a_syntax_error() {
        assert!(is_unsupported(
            "<!DOCTYPE html><html><head></head><body><button>x</button></body></html>"
        ));
        assert!(is_syntax_error(r#"<html><button id="a"#));
    }

    #[test]
    fn comments_are_ignored_and_text_is_trimmed() {
        let element = one("<!-- luz --><button id=\"a\">\n  Luz <!-- x --> \n</button>");
        assert_eq!(element.text, "Luz");
    }

    // Variantes correctas que un jugador escribe de verdad: no deben dar error.

    #[test]
    fn benign_variants_are_not_errors() {
        assert_eq!(one("<button  id=a  >x</button>").attr("id"), Some("a"));
        assert_eq!(one("<button id=\"a\">x</BUTTON>").text, "x");
        assert_eq!(one("<button id=\"a\">Luz\n</button>").text, "Luz");
        assert_eq!(
            one("<button DATA-X=\"1\">x</button>").attr("data-x"),
            Some("1")
        );
        assert!(is_unsupported("<button disabled>x</button>"));
    }

    #[test]
    fn to_html_writes_the_element_back() {
        assert_eq!(
            one(r#"<button id="light-btn">Luz</button>"#).to_html(),
            r#"<button id="light-btn">Luz</button>"#
        );
        assert_eq!(one("<div></div>").to_html(), "<div></div>");
        assert_eq!(
            one(r#"<div  id=a   class='b' data-x="1">hola</div>"#).to_html(),
            r#"<div id="a" class="b" data-x="1">hola</div>"#
        );
    }

    #[test]
    fn to_html_escapes_values_and_text() {
        let element = one(r#"<button id="a&amp;b" class="x&quot;y">1 &lt; 2 &amp; 3</button>"#);
        assert_eq!(
            element.to_html(),
            r#"<button id="a&amp;b" class="x&quot;y">1 &lt; 2 &amp; 3</button>"#
        );
        // Lo que sale se vuelve a leer igual.
        assert_eq!(one(&element.to_html()), element);
    }

    #[test]
    fn div_is_accepted() {
        let element = one(r#"<div id="a"></div>"#);
        assert_eq!(element.tag, "div");
        assert_eq!(element.attr("id"), Some("a"));
        assert_eq!(element.text, "");
    }

    #[test]
    fn div_with_text_and_data_attrs() {
        let element = one(r#"<div data-x="1" class="c">hola</div>"#);
        assert_eq!(element.attr("data-x"), Some("1"));
        assert_eq!(element.attr("class"), Some("c"));
        assert_eq!(element.text, "hola");
    }

    #[test]
    fn div_nested_elements_are_unsupported() {
        assert!(is_unsupported("<div><b>x</b></div>"));
        assert!(is_unsupported("<div><div></div></div>"));
    }

    #[test]
    fn unclosed_div_is_a_syntax_error() {
        assert!(is_syntax_error("<div>x"));
    }

    #[test]
    fn self_closing_div_has_its_own_hint() {
        assert_eq!(
            parse("<div/>"),
            Err(CodeError::SyntaxError(SELF_CLOSING_DIV_HINT.into()))
        );
        assert!(SELF_CLOSING_DIV_HINT.contains("</div>"));
    }

    #[test]
    fn button_hint_unchanged() {
        assert!(SELF_CLOSING_HINT.contains("</button>"));
        assert_eq!(
            parse("<button/>"),
            Err(CodeError::SyntaxError(SELF_CLOSING_HINT.into()))
        );
    }

    #[test]
    fn syntax_errors_are_explained_in_spanish() {
        assert_eq!(
            parse(r#"<button id="light-btn"/>"#),
            Err(CodeError::SyntaxError(SELF_CLOSING_HINT.into()))
        );
        assert_eq!(
            parse(r#"<button id="a""#),
            Err(CodeError::SyntaxError(SYNTAX_ERROR_MESSAGE.into()))
        );
    }
}
