//! Lo que se deja en el mundo con `DropInWorld` ([D-185]): unidades sueltas y recipientes, con
//! cuerpo físico para que caigan, se apoyen y floten como cualquier objeto. Es la versión mínima
//! del cambio común; A-DROP la extiende. Al morir, las unidades se van con la sala y los recipientes
//! vuelven vacíos al inventario ([D-187]).
//!
//! [D-185]: ../../../docs/07-audit/decision-log.md
//! [D-187]: ../../../docs/07-audit/decision-log.md

use bevy::prelude::*;
use codex_core::{
    Collider, ContainerKind, DropInWorld, Dropped, LooseUnit, Material, PhysicalBody,
};

/// Media caja de una unidad suelta: 12 px de lado, cuatro celdas de la grilla. Provisorio.
const UNIT_HALF: Vec2 = Vec2::splat(6.);
/// Media caja de un frasco o una bolsa: 12 × 18 px. Provisorio.
const CONTAINER_HALF: Vec2 = Vec2::new(6., 9.);
/// Densidad de un recipiente: flota. Provisoria.
const CONTAINER_DENSITY: f32 = 0.8;
/// Densidad de una unidad que no tiene la suya en la matriz: se hunde. Provisoria.
const SINKS: f32 = 2.;

/// Color de relleno mientras no haya arte (placeholders hasta la fase 3).
fn unit_color(material: Material) -> Color {
    match material {
        Material::Wood => Color::srgb_u8(150, 100, 55),
        Material::Stone => Color::srgb_u8(130, 130, 140),
        _ => Color::srgb_u8(200, 200, 200),
    }
}

fn container_color(kind: ContainerKind) -> Color {
    match kind {
        ContainerKind::Jar => Color::srgb_u8(150, 210, 230),
        ContainerKind::Bag => Color::srgb_u8(200, 170, 110),
    }
}

/// Pone en el mundo lo que pide cada `DropInWorld`, en `at`.
pub(crate) fn spawn_drops(mut commands: Commands, mut drops: MessageReader<DropInWorld>) {
    for drop in drops.read() {
        let at = Transform::from_translation(drop.at.extend(1.));
        match drop.item {
            Dropped::Unit(material) => {
                let density = material.props().hollow_density.unwrap_or(SINKS);
                // Los materiales se pierden al morir: la unidad tirada se va con la sala (D-187).
                commands.spawn((
                    crate::RoomObject,
                    LooseUnit(material),
                    Sprite::from_color(unit_color(material), UNIT_HALF * 2.),
                    at,
                    Collider { half: UNIT_HALF },
                    PhysicalBody { density },
                ));
            }
            // El recipiente es una herramienta: no se va con la sala; `respawn` lo devuelve vacío al
            // inventario (D-187).
            Dropped::Container(container) => {
                commands.spawn((
                    container,
                    Sprite::from_color(container_color(container.kind), CONTAINER_HALF * 2.),
                    at,
                    Collider {
                        half: CONTAINER_HALF,
                    },
                    PhysicalBody {
                        density: CONTAINER_DENSITY,
                    },
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use codex_core::Container;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<DropInWorld>()
            .add_systems(Update, spawn_drops);
        app
    }

    fn drop(app: &mut App, item: Dropped) {
        app.world_mut().write_message(DropInWorld {
            item,
            at: Vec2::new(30., 40.),
        });
        app.update();
    }

    #[test]
    fn a_dropped_unit_appears_as_a_loose_unit_with_a_body() {
        let mut app = app();
        drop(&mut app, Dropped::Unit(Material::Wood));
        let w = app.world_mut();
        let (unit, transform) = w
            .query_filtered::<(&LooseUnit, &Transform), (With<Collider>, With<PhysicalBody>)>()
            .single(w)
            .unwrap();
        assert_eq!(*unit, LooseUnit(Material::Wood));
        assert_eq!(transform.translation.truncate(), Vec2::new(30., 40.));
    }

    #[test]
    fn a_dropped_unit_goes_away_with_the_room_but_a_container_does_not() {
        let mut app = app();
        drop(&mut app, Dropped::Unit(Material::Wood));
        drop(
            &mut app,
            Dropped::Container(Container {
                kind: ContainerKind::Jar,
                fill: None,
            }),
        );
        let w = app.world_mut();
        assert_eq!(
            w.query_filtered::<(), (With<LooseUnit>, With<crate::RoomObject>)>()
                .iter(w)
                .count(),
            1
        );
        assert_eq!(
            w.query_filtered::<(), (With<Container>, With<crate::RoomObject>)>()
                .iter(w)
                .count(),
            0
        );
    }

    #[test]
    fn a_dropped_container_keeps_what_it_carries() {
        let mut app = app();
        let jar = Container {
            kind: ContainerKind::Jar,
            fill: None,
        };
        drop(&mut app, Dropped::Container(jar));
        let w = app.world_mut();
        let container = w
            .query_filtered::<&Container, (With<Collider>, With<PhysicalBody>)>()
            .single(w)
            .unwrap();
        assert_eq!(*container, jar);
    }
}
