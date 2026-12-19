//! El Codex: la memoria de lo que el jugador aprendió. Esta versión mínima tiene un menú `C`
//! con entradas de dos clases (Concepto y Hallazgo) que se desbloquean con `Discovered`.

mod catalog;
mod content;
mod menu;
mod notice;
mod registry;

pub use catalog::{Catalog, Entry, EntryKind, Lang, ParseError, parse_entry};
pub use menu::{
    BookMode, Row, Selection, detail_text, next_book_mode, step_selection, visible_rows,
};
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
            .init_resource::<BookMode>()
            .init_resource::<Selection>()
            .init_resource::<notice::Notice>()
            .add_systems(PostStartup, (menu::spawn_menu, notice::spawn_notice))
            .add_systems(
                Update,
                (
                    registry::record_discoveries,
                    menu::update_book_mode,
                    menu::sync_book_pause,
                    menu::navigate,
                    menu::show_menu,
                    notice::tick_notice,
                    menu::refresh_menu.run_if(
                        resource_changed::<BookMode>
                            .or(resource_changed::<Selection>)
                            .or(resource_changed::<Codex>),
                    ),
                )
                    .chain(),
            );
    }
}
