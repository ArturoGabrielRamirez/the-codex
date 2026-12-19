use bevy::prelude::*;
use codex_core::Discovered;

use crate::catalog::Catalog;

/// Lo que el jugador ya descubrió. Solo crece: no tiene operación de borrado, así que morir o
/// reiniciar la sala no lo toca (D-026).
#[derive(Resource, Default, Debug)]
pub struct Codex {
    unlocked: Vec<String>,
    unread: Vec<String>,
}

impl Codex {
    /// Desbloquea las entradas `initial`, ya leídas.
    pub fn new(catalog: &Catalog) -> Codex {
        Codex {
            unlocked: catalog
                .entries
                .iter()
                .filter(|e| e.initial)
                .map(|e| e.id.clone())
                .collect(),
            unread: Vec::new(),
        }
    }

    /// `true` solo si la entrada existe y no estaba desbloqueada.
    pub fn unlock(&mut self, catalog: &Catalog, id: &str) -> bool {
        if catalog.get(id).is_none() || self.is_unlocked(id) {
            return false;
        }
        self.unlocked.push(id.to_string());
        self.unread.push(id.to_string());
        true
    }

    pub fn is_unlocked(&self, id: &str) -> bool {
        self.unlocked.iter().any(|u| u == id)
    }

    pub fn unlocked(&self) -> &[String] {
        &self.unlocked
    }

    pub fn is_unread(&self, id: &str) -> bool {
        self.unread.iter().any(|u| u == id)
    }

    pub fn mark_read(&mut self, id: &str) {
        self.unread.retain(|u| u != id);
    }
}

/// Se emite una vez por cada entrada que se desbloquea de verdad.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unlocked {
    #[allow(dead_code)]
    pub id: String,
}

pub(crate) fn record_discoveries(
    mut discovered: MessageReader<Discovered>,
    catalog: Res<Catalog>,
    mut codex: ResMut<Codex>,
    mut unlocked: MessageWriter<Unlocked>,
) {
    for found in discovered.read() {
        if codex.unlock(&catalog, &found.id) {
            unlocked.write(Unlocked {
                id: found.id.to_string(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Catalog;

    fn entry(id: &str, initial: bool) -> String {
        format!(
            "id: {id}\nkind: finding\nlang: world\ntitle: T\ninitial: {initial}\n\n## Qué es\nx\n"
        )
    }

    fn catalog() -> Catalog {
        let (a, b, c) = (entry("a", true), entry("b", false), entry("c", false));
        Catalog::from_sources(&[("a", &a), ("b", &b), ("c", &c)]).unwrap()
    }

    #[test]
    fn initial_entries_start_unlocked_and_read() {
        let codex = Codex::new(&catalog());
        assert!(codex.is_unlocked("a") && !codex.is_unread("a"));
        assert!(!codex.is_unlocked("b"));
    }

    #[test]
    fn unlock_adds_once_and_marks_unread() {
        let cat = catalog();
        let mut codex = Codex::new(&cat);
        assert!(codex.unlock(&cat, "b"));
        assert!(codex.is_unlocked("b") && codex.is_unread("b"));
    }

    #[test]
    fn unlock_twice_returns_false_and_keeps_one_copy() {
        let cat = catalog();
        let mut codex = Codex::new(&cat);
        assert!(codex.unlock(&cat, "b"));
        assert!(!codex.unlock(&cat, "b"));
        assert_eq!(codex.unlocked().iter().filter(|i| *i == "b").count(), 1);
    }

    #[test]
    fn an_unknown_id_is_ignored() {
        let cat = catalog();
        let mut codex = Codex::new(&cat);
        assert!(!codex.unlock(&cat, "nope"));
        assert_eq!(codex.unlocked().len(), 1);
    }

    #[test]
    fn order_is_the_order_of_unlocking() {
        let cat = catalog();
        let mut codex = Codex::new(&cat);
        codex.unlock(&cat, "c");
        codex.unlock(&cat, "b");
        assert_eq!(codex.unlocked(), ["a", "c", "b"]);
    }

    #[test]
    fn mark_read_clears_unread() {
        let cat = catalog();
        let mut codex = Codex::new(&cat);
        codex.unlock(&cat, "b");
        codex.mark_read("b");
        assert!(!codex.is_unread("b") && codex.is_unlocked("b"));
    }

    #[test]
    fn a_discovered_message_unlocks_and_emits_unlocked_once() {
        let cat = catalog();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<Discovered>()
            .add_message::<Unlocked>()
            .insert_resource(Codex::new(&cat))
            .insert_resource(cat)
            .add_systems(Update, record_discoveries);
        app.world_mut().write_message(Discovered::new("b"));
        app.world_mut().write_message(Discovered::new("b"));
        app.update();
        let n = app.world().resource::<Messages<Unlocked>>().len();
        assert_eq!(n, 1);
        assert!(app.world().resource::<Codex>().is_unlocked("b"));
    }
}
