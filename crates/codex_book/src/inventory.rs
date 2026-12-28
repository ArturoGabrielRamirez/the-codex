//! La pestaña *Inventario* del Codex ([D-184]): los ítems del jugador, Equipar con `Enter` y
//! Tirar con `G`. Tirar deja algo en el mundo; no es el «soltar» de `E`, que suelta lo agarrado.
//!
//! [D-184]: ../../../docs/07-audit/decision-log.md

use bevy::prelude::*;
use codex_core::{
    Container, ContainerKind, DropInWorld, Dropped, Hand, Inventory, Material, Player, PourMaterial,
};

use crate::menu::{BookMode, BookTab};

/// Índice del ítem elegido en la pestaña *Inventario*.
#[derive(Resource, Default, Debug)]
pub struct InventorySelection(pub usize);

/// Una fila de la pestaña *Inventario*.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    /// El recipiente equipado: `Enter` lo guarda.
    Held(Container),
    Units {
        material: Material,
        count: u16,
    },
    /// Un recipiente guardado; `index` es su lugar en `Inventory::containers`.
    Stored {
        index: usize,
        container: Container,
    },
}

/// Las filas, en orden: lo que está en la mano, las unidades y los recipientes guardados.
pub fn inventory_items(inventory: &Inventory, hand: &Hand) -> Vec<Item> {
    let mut items = Vec::new();
    if let Hand::Equipped(container) = hand {
        items.push(Item::Held(*container));
    }
    items.extend(
        inventory
            .units
            .iter()
            .map(|&(material, count)| Item::Units { material, count }),
    );
    items.extend(
        inventory
            .containers
            .iter()
            .enumerate()
            .map(|(index, &container)| Item::Stored { index, container }),
    );
    items
}

fn container_name(kind: ContainerKind) -> &'static str {
    match kind {
        ContainerKind::Jar => "Frasco",
        ContainerKind::Bag => "Bolsa",
    }
}

fn pour_name(material: PourMaterial) -> &'static str {
    match material {
        PourMaterial::Water => "agua",
        PourMaterial::Sand => "arena",
        PourMaterial::Ash => "ceniza",
    }
}

fn contents(container: &Container) -> String {
    match container.fill {
        Some(fill) => format!("{} {} %", pour_name(fill.material), container.percent()),
        None => "vacío".to_string(),
    }
}

pub fn item_label(item: &Item) -> String {
    match item {
        Item::Held(c) => format!("{} (en la mano): {}", container_name(c.kind), contents(c)),
        Item::Units { material, count } => format!("{} ×{count}", material.props().name),
        Item::Stored { container, .. } => {
            format!(
                "{}: {}",
                container_name(container.kind),
                contents(container)
            )
        }
    }
}

/// `Enter`: equipa un recipiente guardado (el de la mano vuelve al inventario) o guarda el de la
/// mano. Con algo agarrado no hace nada: primero hay que soltarlo con `E`. Devuelve si cambió algo.
pub fn equip(inventory: &mut Inventory, hand: &mut Hand, item: Item) -> bool {
    match (item, *hand) {
        (_, Hand::Grabbed(_)) | (Item::Units { .. }, _) => false,
        (Item::Held(container), _) => {
            inventory.store_container(container);
            *hand = Hand::Empty;
            true
        }
        (Item::Stored { index, .. }, held) => {
            let Some(container) = inventory.take_container(index) else {
                return false;
            };
            if let Hand::Equipped(previous) = held {
                inventory.store_container(previous);
            }
            *hand = Hand::Equipped(container);
            true
        }
    }
}

/// `G` (Tirar): saca del inventario una unidad o el recipiente entero, para dejarlo en el mundo.
pub fn throw_item(inventory: &mut Inventory, hand: &mut Hand, item: Item) -> Option<Dropped> {
    match item {
        Item::Held(container) => {
            *hand = Hand::Empty;
            Some(Dropped::Container(container))
        }
        Item::Units { material, .. } => inventory
            .take_unit(material)
            .then_some(Dropped::Unit(material)),
        Item::Stored { index, .. } => inventory.take_container(index).map(Dropped::Container),
    }
}

/// Texto del panel de detalle: el ítem y las teclas que sirven con él.
pub fn item_detail(item: &Item) -> String {
    let keys = match item {
        Item::Held(_) => "Enter: guardar\nG: tirar",
        Item::Stored { .. } => "Enter: equipar\nG: tirar",
        Item::Units { .. } => "G: tirar una",
    };
    format!("{}\n\n{keys}", item_label(item))
}

/// `Enter` y `G` sobre el ítem elegido, solo con la pestaña *Inventario* abierta. Lo tirado
/// aparece donde está el jugador.
pub(crate) fn inventory_actions(
    keys: Res<ButtonInput<KeyCode>>,
    mode: Res<BookMode>,
    tab: Res<BookTab>,
    selection: Res<InventorySelection>,
    mut player: Query<(&mut Inventory, &mut Hand, &Transform), With<Player>>,
    mut drops: MessageWriter<DropInWorld>,
) {
    if *mode != BookMode::Open || *tab != BookTab::Inventory {
        return;
    }
    let (enter, g) = (
        keys.just_pressed(KeyCode::Enter),
        keys.just_pressed(KeyCode::KeyG),
    );
    if !enter && !g {
        return;
    }
    let Ok((mut inventory, mut hand, transform)) = player.single_mut() else {
        return;
    };
    let Some(&item) = inventory_items(&inventory, &hand).get(selection.0) else {
        return;
    };
    if enter {
        equip(&mut inventory, &mut hand, item);
    } else if let Some(dropped) = throw_item(&mut inventory, &mut hand, item) {
        drops.write(DropInWorld {
            item: dropped,
            at: transform.translation.truncate(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_core::Fill;

    fn jar(drops: Option<u16>) -> Container {
        Container {
            kind: ContainerKind::Jar,
            fill: drops.map(|drops| Fill {
                material: PourMaterial::Water,
                drops,
            }),
        }
    }

    fn stocked() -> Inventory {
        let mut inventory = Inventory::default();
        inventory.add_unit(Material::Wood);
        inventory.add_unit(Material::Wood);
        inventory.store_container(jar(Some(384)));
        inventory
    }

    #[test]
    fn the_list_shows_the_hand_first_then_units_then_containers() {
        let bag = Container {
            kind: ContainerKind::Bag,
            fill: None,
        };
        let items = inventory_items(&stocked(), &Hand::Equipped(bag));
        assert_eq!(
            items,
            vec![
                Item::Held(bag),
                Item::Units {
                    material: Material::Wood,
                    count: 2
                },
                Item::Stored {
                    index: 0,
                    container: jar(Some(384))
                },
            ]
        );
    }

    #[test]
    fn labels_name_the_item_and_its_amount() {
        let items = inventory_items(&stocked(), &Hand::Empty);
        assert_eq!(item_label(&items[0]), "Madera ×2");
        assert_eq!(item_label(&items[1]), "Frasco: agua 50 %");
        assert_eq!(
            item_label(&Item::Held(jar(None))),
            "Frasco (en la mano): vacío"
        );
    }

    #[test]
    fn enter_equips_a_stored_container_and_puts_the_held_one_back() {
        let mut inventory = stocked();
        let bag = Container {
            kind: ContainerKind::Bag,
            fill: None,
        };
        let mut hand = Hand::Equipped(bag);
        let jar_item = inventory_items(&inventory, &hand)[2];
        assert!(equip(&mut inventory, &mut hand, jar_item));
        assert_eq!(hand, Hand::Equipped(jar(Some(384))));
        assert_eq!(inventory.containers, vec![bag]);
    }

    #[test]
    fn enter_on_the_held_container_stores_it() {
        let mut inventory = Inventory::default();
        let mut hand = Hand::Equipped(jar(None));
        assert!(equip(&mut inventory, &mut hand, Item::Held(jar(None))));
        assert_eq!(hand, Hand::Empty);
        assert_eq!(inventory.containers, vec![jar(None)]);
    }

    #[test]
    fn enter_does_nothing_on_units_or_with_something_grabbed() {
        let mut inventory = stocked();
        let mut hand = Hand::Empty;
        let wood = inventory_items(&inventory, &hand)[0];
        assert!(!equip(&mut inventory, &mut hand, wood));
        let mut world = World::new();
        let mut grabbing = Hand::Grabbed(world.spawn_empty().id());
        let jar_item = inventory_items(&inventory, &grabbing)[1];
        assert!(!equip(&mut inventory, &mut grabbing, jar_item));
        assert_eq!(inventory, stocked());
    }

    #[test]
    fn g_throws_one_unit_or_the_whole_container() {
        let mut inventory = stocked();
        let mut hand = Hand::Equipped(jar(None));
        let items = inventory_items(&inventory, &hand);
        assert_eq!(
            throw_item(&mut inventory, &mut hand, items[1]),
            Some(Dropped::Unit(Material::Wood))
        );
        assert_eq!(inventory.units, vec![(Material::Wood, 1)]);
        assert_eq!(
            throw_item(&mut inventory, &mut hand, items[2]),
            Some(Dropped::Container(jar(Some(384))))
        );
        assert!(inventory.containers.is_empty());
        assert_eq!(
            throw_item(&mut inventory, &mut hand, items[0]),
            Some(Dropped::Container(jar(None)))
        );
        assert_eq!(hand, Hand::Empty);
    }
}
