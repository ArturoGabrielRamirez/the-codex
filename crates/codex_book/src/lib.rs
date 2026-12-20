//! El Codex: la memoria de lo que el jugador aprendió. Un menú con dos pestañas: *Entradas*
//! (`C`), que se desbloquean con `Discovered`, e *Inventario* (`I`), con Equipar y Tirar ([D-184]).
//!
//! [D-184]: ../../../docs/07-audit/decision-log.md

mod catalog;
mod content;
mod inventory;
mod menu;
mod notice;
mod registry;

pub use catalog::{Catalog, Entry, EntryKind, Lang, ParseError, parse_entry};
pub use inventory::{
    InventorySelection, Item, equip, inventory_items, item_detail, item_label, throw_item,
};
pub use menu::{
    BookKeys, BookMode, BookTab, Row, Selection, detail_text, next_book_state, step_selection,
    visible_rows,
};
pub use registry::Codex;

use bevy::prelude::*;
use codex_core::{Discovered, DropInWorld, Hand, Inventory, Player};

pub struct BookPlugin;

impl Plugin for BookPlugin {
    fn build(&self, app: &mut App) {
        let catalog = content::catalog();
        app.add_message::<Discovered>()
            .add_message::<registry::Unlocked>()
            .add_message::<DropInWorld>()
            .init_resource::<inventory::InventorySelection>()
            .insert_resource(Codex::new(&catalog))
            .insert_resource(catalog)
            .init_resource::<BookMode>()
            .init_resource::<BookTab>()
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
                    inventory::inventory_actions,
                    menu::show_menu,
                    notice::tick_notice,
                    menu::refresh_menu.run_if(
                        resource_changed::<BookMode>
                            .or(resource_changed::<BookTab>)
                            .or(resource_changed::<Selection>)
                            .or(resource_changed::<inventory::InventorySelection>)
                            .or(resource_changed::<Codex>)
                            .or(player_items_changed),
                    ),
                )
                    .chain(),
            );
    }
}

/// El jugador cuyo inventario o mano cambió en este frame.
type ItemsChanged = (With<Player>, Or<(Changed<Inventory>, Changed<Hand>)>);

/// Cambió lo que el jugador tiene encima: la pestaña *Inventario* se vuelve a dibujar.
fn player_items_changed(player: Query<(), ItemsChanged>) -> bool {
    !player.is_empty()
}
