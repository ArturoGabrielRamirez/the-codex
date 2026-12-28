//! HUD del mundo (B-REC, [vertical-slice-spec]): la barra de Energy debajo de los corazones, con la
//! marca del valor base, y a su derecha el recipiente en la mano con su nivel ([D-184]).
//!
//! [vertical-slice-spec]: ../../../docs/06-production/vertical-slice-spec.md
//! [D-184]: ../../../docs/07-audit/decision-log.md

use crate::editor::Energy;
use crate::hand::held_color;
use bevy::prelude::*;
use codex_core::{Container, Hand, Player, PourMaterial};

/// Arriba del HUD: debajo de la fila de corazones (12 px de margen, corazones de 10 px × 3 y un
/// respiro).
const HUD_TOP: f32 = 12. + 30. + 6.;
const HUD_LEFT: f32 = 12.;
const SEGMENT: Vec2 = Vec2::new(6., 12.);
const SEGMENT_GAP: f32 = 2.;
const MARK: Vec2 = Vec2::new(2., 16.);
const ICON: Vec2 = Vec2::new(12., 18.);
const ICON_GAP: f32 = 8.;
/// El ámbar de la Energy, el mismo que en el panel.
const LIT: Color = Color::srgb_u8(255, 200, 90);
/// Un punto que falta hasta la base: el mismo ámbar, apagado.
const UNLIT: Color = Color::srgba_u8(255, 200, 90, 50);
const MARK_COLOR: Color = Color::srgb_u8(235, 255, 245);
const WATER: Color = Color::srgb_u8(70, 130, 220);
const SAND: Color = Color::srgb_u8(220, 190, 120);
const ASH: Color = Color::srgb_u8(138, 134, 132);

/// La fila de segmentos de la Energy.
#[derive(Component)]
pub(crate) struct EnergyBar;

/// Un punto de Energy. `lit: false` es un punto que falta hasta la base.
#[derive(Component, Debug, PartialEq, Eq)]
pub(crate) struct EnergySegment {
    pub lit: bool,
}

/// La marca del valor base, después del último punto de la base.
#[derive(Component)]
pub(crate) struct BaseMark;

/// El recipiente en la mano: se ve solo si hay uno.
#[derive(Component)]
pub(crate) struct ContainerIcon;

/// El relleno del ícono, de 0 a 100 % de alto.
#[derive(Component)]
pub(crate) struct ContainerLevel;

pub(crate) struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_hud).add_systems(
            Update,
            (
                sync_energy_bar.run_if(resource_changed::<Energy>),
                sync_container_icon,
            ),
        );
    }
}

fn spawn_hud(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(HUD_LEFT),
            top: Val::Px(HUD_TOP),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(ICON_GAP),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                EnergyBar,
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(SEGMENT_GAP),
                    ..default()
                },
            ));
            row.spawn((
                ContainerIcon,
                Visibility::Hidden,
                Node {
                    width: Val::Px(ICON.x),
                    height: Val::Px(ICON.y),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_child((
                ContainerLevel,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.),
                    bottom: Val::Px(0.),
                    width: Val::Percent(100.),
                    height: Val::Percent(0.),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
        });
}

/// Rehace la barra: un segmento por punto (encendido) y, si falta para la base, los que faltan
/// apagados; la marca va siempre después del punto número `base`.
fn sync_energy_bar(
    mut commands: Commands,
    energy: Res<Energy>,
    bar: Query<Entity, With<EnergyBar>>,
) {
    let Ok(bar) = bar.single() else {
        return;
    };
    let base = Energy::default().0;
    let slots = energy.0.max(base);
    commands
        .entity(bar)
        .despawn_related::<Children>()
        .with_children(|bar| {
            for point in 0..slots {
                if point == base {
                    spawn_mark(bar);
                }
                let lit = point < energy.0;
                bar.spawn((
                    EnergySegment { lit },
                    Node {
                        width: Val::Px(SEGMENT.x),
                        height: Val::Px(SEGMENT.y),
                        ..default()
                    },
                    BackgroundColor(if lit { LIT } else { UNLIT }),
                ));
            }
            if slots == base {
                spawn_mark(bar);
            }
        });
}

fn spawn_mark(bar: &mut ChildSpawnerCommands) {
    bar.spawn((
        BaseMark,
        Node {
            width: Val::Px(MARK.x),
            height: Val::Px(MARK.y),
            ..default()
        },
        BackgroundColor(MARK_COLOR),
    ));
}

/// El relleno del ícono: su alto y su color.
type LevelView = (&'static mut Node, &'static mut BackgroundColor);

fn material_color(material: PourMaterial) -> Color {
    match material {
        PourMaterial::Water => WATER,
        PourMaterial::Sand => SAND,
        PourMaterial::Ash => ASH,
    }
}

/// Muestra el recipiente de la mano: el equipado o, si lo agarrado es un recipiente, ese (junta
/// igual). Con la mano vacía o algo que no es recipiente, el ícono no se ve.
fn sync_container_icon(
    player: Query<&Hand, With<Player>>,
    containers: Query<&Container>,
    mut icon: Query<(&mut Visibility, &mut BackgroundColor), With<ContainerIcon>>,
    mut level: Query<LevelView, (With<ContainerLevel>, Without<ContainerIcon>)>,
) {
    let (Ok((mut visibility, mut frame)), Ok((mut node, mut fill))) =
        (icon.single_mut(), level.single_mut())
    else {
        return;
    };
    let held = match player.single() {
        Ok(Hand::Equipped(container)) => Some(*container),
        Ok(Hand::Grabbed(entity)) => containers.get(*entity).ok().copied(),
        _ => None,
    };
    let Some(container) = held else {
        visibility.set_if_neq(Visibility::Hidden);
        return;
    };
    visibility.set_if_neq(Visibility::Inherited);
    frame.set_if_neq(BackgroundColor(held_color(container.kind)));
    let height = Val::Percent(f32::from(container.percent()));
    if node.height != height {
        node.height = height;
    }
    if let Some(f) = container.fill {
        fill.set_if_neq(BackgroundColor(material_color(f.material)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HackPlugin;
    use crate::editor::Energy;
    use codex_core::{Container, ContainerKind, Fill, Hand, Player, PourMaterial, Simulation};

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .add_plugins(HackPlugin);
        app.update();
        app
    }

    fn player(app: &mut App, hand: Hand) -> Entity {
        let p = app
            .world_mut()
            .spawn((Player, hand, Transform::default()))
            .id();
        app.update();
        p
    }

    fn set_energy(app: &mut App, value: u32) {
        app.world_mut().resource_mut::<Energy>().0 = value;
        app.update();
    }

    /// Los hijos de la barra, en orden: `Some(lit)` por segmento, `None` por la marca de la base.
    fn bar(app: &mut App) -> Vec<Option<bool>> {
        let world = app.world_mut();
        let children = world
            .query_filtered::<&Children, With<EnergyBar>>()
            .single(world)
            .unwrap()
            .to_vec();
        children
            .iter()
            .map(|child| {
                if world.get::<BaseMark>(*child).is_some() {
                    None
                } else {
                    Some(world.get::<EnergySegment>(*child).unwrap().lit)
                }
            })
            .collect()
    }

    fn container(kind: ContainerKind, material: PourMaterial, drops: u16) -> Container {
        Container {
            kind,
            fill: Some(Fill { material, drops }),
        }
    }

    /// Si el ícono se ve y qué alto tiene su nivel.
    fn icon(app: &mut App) -> (Visibility, Val) {
        let world = app.world_mut();
        let visibility = *world
            .query_filtered::<&Visibility, With<ContainerIcon>>()
            .single(world)
            .unwrap();
        let level = world
            .query_filtered::<&Node, With<ContainerLevel>>()
            .single(world)
            .unwrap()
            .height;
        (visibility, level)
    }

    #[test]
    fn the_bar_has_one_segment_per_energy_point_and_the_mark_after_the_base() {
        let mut app = app();
        let lit = |n: usize| std::iter::repeat_n(Some(true), n);
        let full: Vec<_> = lit(10).chain([None]).collect();
        assert_eq!(bar(&mut app), full);
        set_energy(&mut app, 7);
        let low: Vec<_> = lit(7)
            .chain(std::iter::repeat_n(Some(false), 3))
            .chain([None])
            .collect();
        assert_eq!(bar(&mut app), low);
    }

    #[test]
    fn energy_above_the_base_grows_to_the_right() {
        let mut app = app();
        set_energy(&mut app, 13);
        let over: Vec<_> = std::iter::repeat_n(Some(true), 10)
            .chain([None])
            .chain(std::iter::repeat_n(Some(true), 3))
            .collect();
        assert_eq!(bar(&mut app), over);
    }

    #[test]
    fn the_icon_follows_the_equipped_container() {
        let mut app = app();
        let p = player(&mut app, Hand::Empty);
        assert_eq!(icon(&mut app).0, Visibility::Hidden);
        *app.world_mut().get_mut::<Hand>(p).unwrap() =
            Hand::Equipped(container(ContainerKind::Jar, PourMaterial::Water, 384));
        app.update();
        assert_eq!(icon(&mut app), (Visibility::Inherited, Val::Percent(50.)));
        *app.world_mut().get_mut::<Hand>(p).unwrap() = Hand::Equipped(Container {
            kind: ContainerKind::Jar,
            fill: None,
        });
        app.update();
        assert_eq!(icon(&mut app), (Visibility::Inherited, Val::Percent(0.)));
    }

    #[test]
    fn a_grabbed_container_also_shows() {
        let mut app = app();
        let bag = app
            .world_mut()
            .spawn(container(ContainerKind::Bag, PourMaterial::Sand, 768))
            .id();
        let crate_box = app.world_mut().spawn(Transform::default()).id();
        let p = player(&mut app, Hand::Grabbed(bag));
        assert_eq!(icon(&mut app), (Visibility::Inherited, Val::Percent(100.)));
        *app.world_mut().get_mut::<Hand>(p).unwrap() = Hand::Grabbed(crate_box);
        app.update();
        assert_eq!(icon(&mut app).0, Visibility::Hidden);
    }
}
