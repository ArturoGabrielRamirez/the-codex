//! La mano del jugador, los recipientes y el inventario mínimo: el contrato que comparten el frente
//! de código (recoger y equipar, B-REC) y el del mundo (agarrar, romper, inventario).
//! Ver [hand-contract](../../../docs/05-technical/hand-contract.md) y
//! [D-184](../../../docs/07-audit/decision-log.md).

use bevy::prelude::*;

use crate::{Material, PourMaterial};

/// Gotas que lleva un recipiente lleno: tres `div` de 256 ([D-181]).
///
/// [D-181]: ../../../docs/07-audit/decision-log.md
pub const CONTAINER_DROPS: u16 = 768;

/// Gotas por segundo que junta un recipiente en la mano ([D-184], provisorio).
///
/// [D-184]: ../../../docs/07-audit/decision-log.md
pub const COLLECT_DROPS_PER_SEC: f32 = 150.;

/// Gotas que derrama un `div` con material: 16×16 celdas, un tercio de recipiente ([D-181]).
///
/// [D-181]: ../../../docs/07-audit/decision-log.md
pub const DIV_DROPS: u16 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerKind {
    /// Frasco: solo líquidos.
    Jar,
    /// Bolsa: solo granulares.
    Bag,
}

impl ContainerKind {
    /// Si este recipiente puede llevar `material` ([D-181]): el frasco, líquidos; la bolsa, granulares.
    ///
    /// [D-181]: ../../../docs/07-audit/decision-log.md
    pub fn accepts(self, material: PourMaterial) -> bool {
        matches!(
            (self, material),
            (ContainerKind::Jar, PourMaterial::Water)
                | (ContainerKind::Bag, PourMaterial::Sand | PourMaterial::Ash)
        )
    }
}

/// Lo que hay adentro de un recipiente: un material por vez.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fill {
    pub material: PourMaterial,
    pub drops: u16,
}

/// Un frasco o una bolsa. Es dato en el inventario y en la mano, y componente cuando está en el mundo.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Container {
    pub kind: ContainerKind,
    pub fill: Option<Fill>,
}

impl Container {
    /// Cuántas gotas más le entran.
    pub fn room(&self) -> u16 {
        CONTAINER_DROPS.saturating_sub(self.fill.map_or(0, |f| f.drops))
    }

    /// Suma `drops` gotas de `material` sin pasar de lleno. No entra si no lo acepta o si ya lleva
    /// otro material. Devuelve cuántas entraron.
    pub fn add(&mut self, material: PourMaterial, drops: u16) -> u16 {
        if !self.kind.accepts(material) || self.fill.is_some_and(|f| f.material != material) {
            return 0;
        }
        let added = drops.min(self.room());
        if added > 0 {
            let current = self.fill.map_or(0, |f| f.drops);
            self.fill = Some(Fill {
                material,
                drops: current + added,
            });
        }
        added
    }

    /// Saca hasta `drops` gotas y devuelve cuántas sacó. Si queda en 0, el recipiente queda vacío
    /// y puede juntar otro material.
    pub fn remove(&mut self, drops: u16) -> u16 {
        let Some(fill) = self.fill.as_mut() else {
            return 0;
        };
        let removed = drops.min(fill.drops);
        fill.drops -= removed;
        if fill.drops == 0 {
            self.fill = None;
        }
        removed
    }

    /// Nivel de 0 a 100, que es como lo ve el jugador.
    pub fn percent(&self) -> u8 {
        let drops = self.fill.map_or(0, |f| f.drops.min(CONTAINER_DROPS));
        (u32::from(drops) * 100 / u32::from(CONTAINER_DROPS)) as u8
    }
}

/// Qué tiene el jugador en la mano.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hand {
    #[default]
    Empty,
    /// Recipiente equipado desde el inventario (B-REC).
    Equipped(Container),
    /// Objeto del mundo agarrado con `E` (A-PUSH).
    Grabbed(Entity),
}

/// Unidad suelta en el mundo: se recoge con `G`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LooseUnit(pub Material);

/// Pide sacar gotas de la grilla para el recipiente en la mano. `center` y `size` son la caja del
/// recipiente en píxeles de mundo, como en `SpawnMaterial`. `kind` dice qué acepta; `material`, el
/// que ya lleva, si lleva. Lo emite el frente de código; lo atiende el mundo.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct CollectMaterial {
    pub center: Vec2,
    pub size: Vec2,
    pub kind: ContainerKind,
    pub material: Option<PourMaterial>,
    pub max_drops: u16,
}

/// La respuesta del mundo a un `SpawnMaterial`, una por pedido aunque sea 0. Sin velocidad (el
/// `div`), `drops` son las celdas que de verdad llenó, y el frente de código descuenta solo eso del
/// recipiente en la mano ([D-181]). Con velocidad (volcar), son las gotas lanzadas, antes de que
/// caigan: ya se descontaron al enviar el pedido.
///
/// [D-181]: ../../../docs/07-audit/decision-log.md
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialPoured {
    pub material: PourMaterial,
    pub drops: u16,
    /// El mismo `origin` del pedido.
    pub origin: PourOrigin,
}

/// Quién pidió un derrame: el `div` con material o volcar el recipiente de la mano. El `div` se
/// descuenta al llegar la respuesta; volcar descuenta al enviar, y la respuesta solo libera su pedido.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PourOrigin {
    Div,
    Hand,
}

/// Lo que el mundo sacó para un `CollectMaterial`: el frente de código lo suma al recipiente.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialCollected {
    pub material: PourMaterial,
    pub drops: u16,
}

/// Lo que se deja en el mundo: una unidad suelta o un recipiente con lo que tiene adentro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dropped {
    Unit(Material),
    Container(Container),
}

/// Pide poner algo en el mundo en `at` (píxeles de mundo). No supone que lo emita el jugador:
/// lo usan Tirar desde el inventario, romper (A-DROP) y, más adelante, los enemigos. Lo atiende el
/// mundo.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct DropInWorld {
    pub item: Dropped,
    pub at: Vec2,
}

/// Inventario mínimo. A-INV lo extiende con los slots por categoría sin cambiar estos métodos.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    /// Unidades por material, en el orden en que llegaron.
    pub units: Vec<(Material, u16)>,
    pub containers: Vec<Container>,
}

impl Inventory {
    pub fn add_unit(&mut self, material: Material) {
        match self.units.iter_mut().find(|(m, _)| *m == material) {
            Some((_, count)) => *count += 1,
            None => self.units.push((material, 1)),
        }
    }

    /// Saca una unidad. `false` si no había.
    pub fn take_unit(&mut self, material: Material) -> bool {
        let Some(i) = self.units.iter().position(|(m, _)| *m == material) else {
            return false;
        };
        self.units[i].1 -= 1;
        if self.units[i].1 == 0 {
            self.units.remove(i);
        }
        true
    }

    pub fn store_container(&mut self, container: Container) {
        self.containers.push(container);
    }

    pub fn take_container(&mut self, index: usize) -> Option<Container> {
        (index < self.containers.len()).then(|| self.containers.remove(index))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jar() -> Container {
        Container {
            kind: ContainerKind::Jar,
            fill: None,
        }
    }

    #[test]
    fn units_of_the_same_material_stack() {
        let mut inventory = Inventory::default();
        inventory.add_unit(Material::Wood);
        inventory.add_unit(Material::Wood);
        inventory.add_unit(Material::Stone);
        assert_eq!(
            inventory.units,
            vec![(Material::Wood, 2), (Material::Stone, 1)]
        );
    }

    #[test]
    fn taking_the_last_unit_removes_the_stack() {
        let mut inventory = Inventory::default();
        inventory.add_unit(Material::Wood);
        assert!(inventory.take_unit(Material::Wood));
        assert!(inventory.units.is_empty());
        assert!(!inventory.take_unit(Material::Wood));
    }

    #[test]
    fn a_container_keeps_its_fill_in_and_out_of_the_inventory() {
        let mut inventory = Inventory::default();
        let full = Container {
            kind: ContainerKind::Jar,
            fill: Some(Fill {
                material: PourMaterial::Water,
                drops: 300,
            }),
        };
        inventory.store_container(jar());
        inventory.store_container(full);
        assert_eq!(inventory.take_container(1), Some(full));
        assert_eq!(inventory.containers, vec![jar()]);
        assert_eq!(inventory.take_container(5), None);
    }

    #[test]
    fn the_level_is_a_percentage_of_a_full_container() {
        let mut container = jar();
        assert_eq!(container.percent(), 0);
        container.fill = Some(Fill {
            material: PourMaterial::Water,
            drops: CONTAINER_DROPS / 2,
        });
        assert_eq!(container.percent(), 50);
    }

    #[test]
    fn filling_keeps_one_material_and_stops_at_full() {
        let mut container = jar();
        assert_eq!(container.add(PourMaterial::Water, 500), 500);
        assert_eq!(
            container.add(PourMaterial::Water, 500),
            CONTAINER_DROPS - 500
        );
        assert_eq!(container.percent(), 100);
        assert_eq!(container.room(), 0);
        // Otro material, o uno que no acepta, no entra.
        let mut other = jar();
        other.add(PourMaterial::Water, 1);
        assert_eq!(other.add(PourMaterial::Sand, 10), 0);
        assert_eq!(jar().add(PourMaterial::Sand, 10), 0);
    }

    #[test]
    fn remove_takes_up_to_what_there_is_and_empties_at_zero() {
        let mut container = Container {
            kind: ContainerKind::Jar,
            fill: Some(Fill {
                material: PourMaterial::Water,
                drops: 300,
            }),
        };
        assert_eq!(container.remove(256), 256);
        assert_eq!(
            container.fill,
            Some(Fill {
                material: PourMaterial::Water,
                drops: 44
            })
        );
        assert_eq!(container.remove(256), 44);
        assert_eq!(container.fill, None);
        assert_eq!(container.remove(10), 0);
        // Vacío, vuelve a juntar cualquier material que acepte.
        assert_eq!(container.add(PourMaterial::Water, 10), 10);
    }

    #[test]
    fn the_jar_takes_liquids_and_the_bag_granulars() {
        assert!(ContainerKind::Jar.accepts(PourMaterial::Water));
        assert!(!ContainerKind::Jar.accepts(PourMaterial::Sand));
        assert!(ContainerKind::Bag.accepts(PourMaterial::Sand));
        assert!(!ContainerKind::Bag.accepts(PourMaterial::Water));
        assert!(ContainerKind::Bag.accepts(PourMaterial::Ash));
        assert!(!ContainerKind::Jar.accepts(PourMaterial::Ash));
    }

    #[test]
    fn the_player_starts_with_an_empty_hand_and_inventory() {
        let mut world = World::new();
        let player = world.spawn(crate::Player).id();
        assert_eq!(world.get::<Hand>(player), Some(&Hand::Empty));
        assert_eq!(world.get::<Inventory>(player), Some(&Inventory::default()));
    }
}
