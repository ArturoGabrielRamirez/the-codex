//! Romper objetos (A-DROP, [D-181], [D-200]): la patada del jugador rompe lo que es frágil y lo
//! que se rompe **suelta sus unidades** al suelo (`DropInWorld`), listas para recoger.
//!
//! Reglas provisorias de [D-200] (constantes, se ajustan al probar):
//! - Un `div` de madera aguanta **2 patadas cargadas** y suelta **1 madera**: lo fabricado vuelve,
//!   como máximo, lo que costó ([D-181]).
//! - La caja grande de la sala de pruebas aguanta **3 cargadas** y suelta **4 madera**.
//! - El bloque débil aguanta **3 patadas simples** y suelta **1 unidad de su material** ([D-183]).
//! - La piedra y el metal no se rompen ([D-183]); el árbol pide una herramienta, después de la slice.
//! - El daño **se acumula y no se repara solo**: el dibujo se oscurece como una grieta provisoria
//!   (el arte de las grietas es de Arturo, [art-pending]).
//!
//! [D-181]: ../../../docs/07-audit/decision-log.md#d-181
//! [D-183]: ../../../docs/07-audit/decision-log.md#d-183
//! [D-200]: ../../../docs/07-audit/decision-log.md#d-200
//! [art-pending]: ../../../docs/00-overview/art-pending.md

use crate::{
    grab::Held,
    kick::{PlayerKick, kick_box, overlap},
};
use bevy::{color::Mix, prelude::*};
use codex_core::{Collider, DropInWorld, Dropped, Material, Player};

/// Cuánto se oscurece el dibujo cuando solo falta un golpe (de 0 a 1). Provisorio.
const CRACK_DARKEN: f32 = 0.5;
/// Separación entre las unidades que suelta, en píxeles, para que no caigan encimadas.
const UNIT_SPREAD: f32 = 14.;

/// Un objeto que la patada puede romper.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub(crate) struct Breakable {
    /// Cuántos golpes que cuentan lo rompen.
    pub hits: u8,
    /// Cuántos recibió ya. No se repara solo.
    pub taken: u8,
    /// Si solo cuentan las patadas cargadas.
    pub charged_only: bool,
    /// Qué suelta al romperse y cuántas unidades.
    pub yields: Material,
    pub units: u8,
    /// Color del dibujo antes del primer golpe, para oscurecerlo de a poco.
    base: Option<Color>,
}

impl Breakable {
    fn new(hits: u8, charged_only: bool, yields: Material, units: u8) -> Self {
        Self {
            hits,
            taken: 0,
            charged_only,
            yields,
            units,
            base: None,
        }
    }

    /// Un `div` de madera: 2 patadas cargadas, 1 madera ([D-200]).
    ///
    /// [D-200]: ../../../docs/07-audit/decision-log.md#d-200
    pub(crate) fn wooden_div() -> Self {
        Self::new(2, true, Material::Wood, 1)
    }

    /// La caja grande de la sala de pruebas: 3 patadas cargadas, 4 madera ([D-200]).
    ///
    /// [D-200]: ../../../docs/07-audit/decision-log.md#d-200
    pub(crate) fn big_crate() -> Self {
        Self::new(3, true, Material::Wood, 4)
    }

    /// Un bloque débil de `material`: 3 patadas simples, 1 unidad de ese material ([D-183], [D-200]).
    ///
    /// [D-183]: ../../../docs/07-audit/decision-log.md#d-183
    /// [D-200]: ../../../docs/07-audit/decision-log.md#d-200
    pub(crate) fn weak_block(material: Material) -> Self {
        Self::new(3, false, material, 1)
    }

    /// Cuenta una patada; `true` si con ella se rompe.
    fn take(&mut self, charged: bool) -> bool {
        if self.charged_only && !charged {
            return false;
        }
        self.taken = self.taken.saturating_add(1);
        self.taken >= self.hits
    }
}

/// Los objetos de madera que se crean (el `div` del editor) nacen rompibles. La piedra y el metal
/// no: no se rompen a patadas ([D-183]).
///
/// [D-183]: ../../../docs/07-audit/decision-log.md#d-183
#[allow(clippy::type_complexity)]
fn arm_wooden_objects(
    mut commands: Commands,
    new: Query<(Entity, &Material), (Added<Material>, Without<Breakable>)>,
) {
    for (entity, material) in &new {
        if *material == Material::Wood {
            commands.entity(entity).insert(Breakable::wooden_div());
        }
    }
}

/// Cada patada del jugador cuenta contra lo rompible que alcanza: si llega al límite, el objeto se
/// rompe y suelta sus unidades; si no, se oscurece un poco.
#[allow(clippy::type_complexity)]
fn hit_breakables(
    mut commands: Commands,
    mut kicks: MessageReader<PlayerKick>,
    mut objects: Query<
        (Entity, &Transform, &Collider, &mut Breakable, &mut Sprite),
        (Without<Player>, Without<Held>),
    >,
    mut drops: MessageWriter<DropInWorld>,
) {
    for kick in kicks.read() {
        let (center, half) = kick_box(kick.from, kick.dir);
        for (entity, t, collider, mut breakable, mut sprite) in &mut objects {
            let at = t.translation.truncate();
            if !overlap(center, half, at, collider.half) {
                continue;
            }
            if breakable.base.is_none() {
                breakable.base = Some(sprite.color);
            }
            if breakable.take(kick.charged) {
                commands.entity(entity).despawn();
                let n = breakable.units as f32;
                for i in 0..breakable.units {
                    let dx = (i as f32 - (n - 1.) / 2.) * UNIT_SPREAD;
                    drops.write(DropInWorld {
                        item: Dropped::Unit(breakable.yields),
                        at: at + Vec2::new(dx, 0.),
                    });
                }
            } else if let Some(base) = breakable.base {
                // La grieta provisoria: más oscuro cuanto más cerca de romperse.
                let left = breakable.taken as f32 / breakable.hits as f32;
                sprite.color = base.mix(&Color::BLACK, CRACK_DARKEN * left);
            }
        }
    }
}

pub struct BreakablePlugin;

impl Plugin for BreakablePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DropInWorld>()
            .add_systems(Update, (arm_wooden_objects, hit_breakables).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FLOOR_TOP, SimViewPlugin, WorldPlugin, movement::PLAYER_HALF};
    use bevy::time::TimeUpdateStrategy;
    use codex_core::Simulation;
    use codex_sim::Cell;
    use std::time::Duration;

    /// Desde dónde patea el jugador en los tests: lejos de la caja de la sala, que está en el origen.
    const FROM_X: f32 = -300.;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .add_plugins((
                WorldPlugin,
                SimViewPlugin {
                    width: 320,
                    height: 180,
                    redraw_every_frame: false,
                },
            ));
        app.update();
        let (w, h) = {
            let g = &app.world().resource::<crate::SimGrid>().0;
            (g.width(), g.height())
        };
        app.world_mut()
            .resource_mut::<crate::SimGrid>()
            .0
            .fill_rect(0, 0, w, h * 366 / 540, Cell::Empty);
        // Sin criaturas: la patada cargada mataría a la que quede cerca y sus drops se mezclarían.
        let enemies: Vec<Entity> = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<crate::enemies::Body>>()
                .iter(world)
                .collect()
        };
        for e in enemies {
            app.world_mut().entity_mut(e).despawn();
        }
        app
    }

    /// Un objeto de prueba a 30 px del jugador, que mira a la derecha. Se lo pone lejos del origen,
    /// donde está la caja grande de la sala.
    fn object(app: &mut App, extra: impl Bundle) -> Entity {
        let half = Vec2::new(12., 12.);
        app.world_mut()
            .spawn((
                crate::RoomObject,
                Collider { half },
                Sprite::from_color(Color::srgb_u8(150, 100, 55), half * 2.),
                Transform::from_xyz(FROM_X + 30., FLOOR_TOP + half.y, 1.),
                extra,
            ))
            .id()
    }

    fn kick(app: &mut App, charged: bool) {
        app.world_mut().write_message(PlayerKick {
            from: Vec2::new(FROM_X, FLOOR_TOP + PLAYER_HALF.y),
            dir: 1.,
            charged,
        });
        app.update();
    }

    fn dropped(app: &mut App) -> Vec<DropInWorld> {
        let mut messages = app.world_mut().resource_mut::<Messages<DropInWorld>>();
        messages.drain().collect()
    }

    fn alive(app: &App, e: Entity) -> bool {
        app.world().get_entity(e).is_ok()
    }

    #[test]
    fn a_wooden_div_breaks_with_two_charged_kicks_and_drops_one_wood() {
        let mut app = app();
        let e = object(&mut app, Material::Wood);
        app.update();
        kick(&mut app, true);
        assert!(alive(&app, e), "una cargada sola no la rompe");
        assert!(dropped(&mut app).is_empty());
        kick(&mut app, true);
        assert!(!alive(&app, e), "la segunda la rompe");
        let drops = dropped(&mut app);
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].item, Dropped::Unit(Material::Wood));
    }

    #[test]
    fn simple_kicks_do_not_break_a_wooden_div() {
        let mut app = app();
        let e = object(&mut app, Material::Wood);
        app.update();
        for _ in 0..6 {
            kick(&mut app, false);
        }
        assert!(alive(&app, e));
        assert!(dropped(&mut app).is_empty());
    }

    #[test]
    fn the_damage_accumulates_and_darkens_the_drawing() {
        let mut app = app();
        let e = object(&mut app, Material::Wood);
        app.update();
        let before = app.world().get::<Sprite>(e).unwrap().color.to_srgba();
        kick(&mut app, true);
        let after = app.world().get::<Sprite>(e).unwrap().color.to_srgba();
        assert!(after.red < before.red, "la grieta lo oscurece");
        assert_eq!(app.world().get::<Breakable>(e).unwrap().taken, 1);
        // Pasa el tiempo y no se repara solo.
        for _ in 0..200 {
            app.update();
        }
        assert_eq!(app.world().get::<Breakable>(e).unwrap().taken, 1);
    }

    #[test]
    fn stone_and_metal_do_not_break() {
        for material in [Material::Stone, Material::Metal] {
            let mut app = app();
            let e = object(&mut app, material);
            app.update();
            for _ in 0..5 {
                kick(&mut app, true);
            }
            assert!(alive(&app, e), "{material:?} no se rompe a patadas");
            assert!(dropped(&mut app).is_empty());
        }
    }

    /// La caja `WOOD_BOX_001` de la sala, con el jugador a su lado.
    fn room_crate(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<(Entity, &crate::Inspectable), With<crate::RoomObject>>()
            .iter(world)
            .find(|(_, i)| i.id == "WOOD_BOX_001")
            .map(|(e, _)| e)
            .expect("la sala trae la caja grande")
    }

    fn kick_the_crate(app: &mut App, charged: bool) {
        app.world_mut().write_message(PlayerKick {
            from: Vec2::new(-60., FLOOR_TOP + PLAYER_HALF.y),
            dir: 1.,
            charged,
        });
        app.update();
    }

    #[test]
    fn the_room_crate_needs_three_charged_kicks_and_drops_four_wood() {
        let mut app = app();
        let e = room_crate(&mut app);
        assert_eq!(
            app.world()
                .get::<Breakable>(e)
                .copied()
                .map(|b| (b.hits, b.units)),
            Some((3, 4)),
            "nace con la regla de la caja grande, no con la del `div`"
        );
        kick_the_crate(&mut app, true);
        kick_the_crate(&mut app, true);
        assert!(alive(&app, e));
        assert!(dropped(&mut app).is_empty());
        kick_the_crate(&mut app, true);
        assert!(!alive(&app, e));
        let drops = dropped(&mut app);
        assert_eq!(drops.len(), 4);
        assert!(
            drops
                .iter()
                .all(|d| d.item == Dropped::Unit(Material::Wood))
        );
        let xs: Vec<f32> = drops.iter().map(|d| d.at.x).collect();
        assert!(
            xs.windows(2).all(|w| w[0] < w[1]),
            "no caen encimadas: {xs:?}"
        );
    }

    #[test]
    fn simple_kicks_do_not_break_the_room_crate() {
        let mut app = app();
        let e = room_crate(&mut app);
        for _ in 0..8 {
            kick_the_crate(&mut app, false);
        }
        assert!(alive(&app, e));
    }

    #[test]
    fn a_weak_block_breaks_with_three_simple_kicks_and_drops_its_material() {
        let mut app = app();
        let e = object(&mut app, Breakable::weak_block(Material::Stone));
        kick(&mut app, false);
        kick(&mut app, false);
        assert!(alive(&app, e));
        kick(&mut app, false);
        assert!(!alive(&app, e));
        let drops = dropped(&mut app);
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].item, Dropped::Unit(Material::Stone));
    }

    #[test]
    fn a_kick_that_misses_does_nothing() {
        let mut app = app();
        let e = object(&mut app, Material::Wood);
        app.update();
        app.world_mut().write_message(PlayerKick {
            from: Vec2::new(FROM_X, FLOOR_TOP + PLAYER_HALF.y),
            dir: -1.,
            charged: true,
        });
        app.update();
        assert_eq!(app.world().get::<Breakable>(e).unwrap().taken, 0);
    }

    #[test]
    fn a_held_object_is_not_kicked() {
        let mut app = app();
        let e = object(&mut app, (Breakable::big_crate(), Held));
        kick(&mut app, true);
        assert_eq!(app.world().get::<Breakable>(e).unwrap().taken, 0);
    }
}
