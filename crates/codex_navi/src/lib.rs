//! NAVI: la voz que comenta lo que el jugador hace. Escucha mensajes de `codex_core` y no
//! depende del mundo. Los textos están en `lines.rs` y las reglas de cuándo hablar en `script.rs`.

mod lines;
mod script;

pub use lines::LineId;
pub use script::{Script, Trigger};
