//! El Codex: la memoria de lo que el jugador aprendió. Esta versión mínima tiene un menú `C`
//! con entradas de dos clases (Concepto y Hallazgo) que se desbloquean con `Discovered`.

mod catalog;

pub use catalog::{Catalog, Entry, EntryKind, Lang, ParseError, parse_entry};
