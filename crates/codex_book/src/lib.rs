//! El Codex: la memoria de lo que el jugador aprendió. Esta versión mínima tiene un menú `C`
//! con entradas de dos clases (Concepto y Hallazgo) que se desbloquean con `Discovered`.

mod catalog;
mod content;
mod registry;

pub use catalog::{Catalog, Entry, EntryKind, Lang, ParseError, parse_entry};
pub use registry::Codex;

use bevy::prelude::*;
use codex_core::Discovered;

pub struct BookPlugin;

impl Plugin for BookPlugin {
    fn build(&self, app: &mut App) {
        let catalog = content::catalog();
        app.add_message::<Discovered>()
            .add_message::<registry::Unlocked>()
            .insert_resource(Codex::new(&catalog))
            .insert_resource(catalog)
            .add_systems(Update, registry::record_discoveries);
    }
}
