//! Muerte y reaparición (H2): al llegar a 0 de vida la pantalla se funde a negro ([D-149]), la sala se
//! reinicia ([D-151]) y el jugador vuelve al inicio con la vida llena. Ver [health-plan].
//!
//! [D-149]: ../../../docs/07-audit/decision-log.md
//! [D-151]: ../../../docs/07-audit/decision-log.md
//! [health-plan]: ../../../docs/06-production/health-plan.md
//!
//! Lo que se reinicia: el jugador (posición, velocidad, vida), la grilla de materiales y la caja de
//! madera. El panel de luz no se toca (queda como estaba: ver Q-134). Lo que depende del frente de
//! código (los elementos creados, la Energy) se reinicia al leer [`RoomReset`].

use crate::{Air, Burning, Heat, Wet};
use crate::{
    Footing, Grounded, RoomObject, Velocity,
    sim_view::{SimGrid, reset_grid},
    spawn_crate,
};
use bevy::prelude::*;
use codex_core::{Container, Died, Grace, Hand, Health, Inspected, Inventory, Player, RoomReset};

/// Segundos que tarda la pantalla en irse a negro.
const FADE_OUT_SECS: f32 = 0.7;
/// Segundos que tarda en volver.
const FADE_IN_SECS: f32 = 0.5;

/// El jugador murió y todavía no reapareció: no se mueve ni recibe daño.
#[derive(Component)]
pub(crate) struct Dead;

#[derive(Resource, Default, PartialEq, Debug)]
enum Fade {
    #[default]
    Idle,
    Out(f32),
    In(f32),
}

/// El velo negro que cubre la pantalla durante el fundido.
#[derive(Component)]
struct FadeVeil;

pub struct RespawnPlugin;

impl Plugin for RespawnPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RoomReset>()
            .init_resource::<Fade>()
            .add_systems(Startup, spawn_veil)
            .add_systems(
                Update,
                (start_dying, advance_fade, reset_when_black, show_veil).chain(),
            );
    }
}

fn spawn_veil(mut commands: Commands) {
    commands.spawn((
        FadeVeil,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
        BackgroundColor(Color::srgba(0., 0., 0., 0.)),
        // Por encima de todo: de la interfaz y del Hacker Mode.
        GlobalZIndex(1000),
    ));
}

/// El jugador que se reinicia al morir: su lugar, su movimiento y su vida.
type PlayerReset = (
    Entity,
    &'static mut Transform,
    &'static mut Velocity,
    &'static mut Health,
    &'static mut Footing,
    &'static mut Grounded,
);

/// Empieza el fundido cuando el jugador se queda sin vida.
fn start_dying(
    mut commands: Commands,
    mut died: MessageReader<Died>,
    player: Query<Entity, With<Player>>,
    mut fade: ResMut<Fade>,
) {
    for death in died.read() {
        if player.get(death.entity).is_ok() && *fade == Fade::Idle {
            commands.entity(death.entity).insert(Dead);
            *fade = Fade::Out(0.);
        }
    }
}

fn advance_fade(time: Res<Time>, mut fade: ResMut<Fade>) {
    let dt = time.delta_secs();
    *fade = match *fade {
        Fade::Out(t) => Fade::Out(t + dt),
        Fade::In(t) if t + dt >= FADE_IN_SECS => Fade::Idle,
        Fade::In(t) => Fade::In(t + dt),
        Fade::Idle => Fade::Idle,
    };
}

/// Lo que la muerte le saca al jugador de lo que lleva ([D-187]): el contenido de los recipientes se
/// pierde (de la mano y del inventario) y lo agarrado del mundo se suelta. Los recipientes se conservan,
/// vacíos, porque son herramientas.
///
/// [D-187]: ../../../docs/07-audit/decision-log.md
fn lose_contents(hand: &mut Hand, inventory: &mut Inventory) {
    match hand {
        Hand::Equipped(container) => container.fill = None,
        // Lo agarrado es de la sala y se va con ella.
        Hand::Grabbed(_) => *hand = Hand::Empty,
        Hand::Empty => {}
    }
    for container in &mut inventory.containers {
        container.fill = None;
    }
}

/// En el momento en que la pantalla queda negra, rehace la sala y devuelve al jugador al inicio.
#[allow(clippy::too_many_arguments)]
fn reset_when_black(
    mut commands: Commands,
    mut fade: ResMut<Fade>,
    mut images: ResMut<Assets<Image>>,
    grid: Option<ResMut<SimGrid>>,
    sanctuary: Res<crate::ActiveSanctuary>,
    room: Query<Entity, With<RoomObject>>,
    inspected: Query<Entity, With<Inspected>>,
    mut player: Query<PlayerReset, With<Player>>,
    mut carried: Query<(&mut Hand, &mut Inventory), With<Player>>,
    thrown: Query<(Entity, &Container), Without<RoomObject>>,
    mut reset: MessageWriter<RoomReset>,
) {
    let Fade::Out(t) = *fade else { return };
    if t < FADE_OUT_SECS {
        return;
    }
    if let Ok((entity, mut transform, mut velocity, mut health, mut footing, mut grounded)) =
        player.single_mut()
    {
        transform.translation = sanctuary.respawn_at().extend(transform.translation.z);
        velocity.0 = Vec2::ZERO;
        health.restore();
        *footing = Footing::default();
        grounded.0 = false;
        commands
            .entity(entity)
            .remove::<(Dead, Grace, Burning, crate::Knockback)>()
            .insert((
                Heat::default(),
                Wet::default(),
                Air::default(),
                codex_core::Stamina::default(),
            ));
    }
    if let Ok((mut hand, mut inventory)) = carried.single_mut() {
        lose_contents(&mut hand, &mut inventory);
        // Los recipientes que quedaron tirados en el mundo vuelven, vacíos, al inventario.
        for (entity, container) in &thrown {
            inventory.store_container(Container {
                fill: None,
                ..*container
            });
            commands.entity(entity).despawn();
        }
    }
    if let Some(mut grid) = grid {
        reset_grid(&mut grid);
    }
    for entity in &room {
        commands.entity(entity).despawn();
    }
    // Una sola caja marcada para inspeccionar, como al empezar.
    for entity in &inspected {
        commands.entity(entity).remove::<Inspected>();
    }
    spawn_crate(&mut commands, &mut images);
    crate::enemies::spawn_enemies(commands.reborrow());
    crate::sanctuary::spawn_sanctuary(commands.reborrow());
    reset.write(RoomReset);
    *fade = Fade::In(0.);
}

/// Pone el velo según el momento del fundido.
fn show_veil(fade: Res<Fade>, mut veil: Query<&mut BackgroundColor, With<FadeVeil>>) {
    let alpha = match *fade {
        Fade::Idle => 0.,
        Fade::Out(t) => (t / FADE_OUT_SECS).min(1.),
        Fade::In(t) => 1. - (t / FADE_IN_SECS).min(1.),
    };
    for mut color in &mut veil {
        if color.0.alpha() != alpha {
            color.0.set_alpha(alpha);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PLAYER_START, SimViewPlugin, WorldPlugin};
    use bevy::time::TimeUpdateStrategy;
    use codex_core::{Damage, Inspectable, Simulation};
    use codex_sim::Cell;
    use std::time::Duration;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                50,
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
        app
    }

    fn player(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<Player>>()
            .single(world)
            .unwrap()
    }

    fn kill(app: &mut App) {
        let target = player(app);
        app.world_mut().write_message(Damage {
            target,
            quarters: 12,
        });
        // Un cuadro para aplicar el daño y otro para que `start_dying` lea la muerte.
        app.update();
        app.update();
    }

    fn run(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
        }
    }

    #[test]
    fn dying_fades_out_and_blocks_the_player_until_the_screen_is_black() {
        let mut app = app();
        kill(&mut app);
        let e = player(&mut app);
        assert!(app.world().get::<Dead>(e).is_some());
        assert_eq!(app.world().get::<Health>(e).unwrap().quarters, 0);
        run(&mut app, 4);
        assert!(
            app.world().get::<Dead>(e).is_some(),
            "todavía se está yendo a negro"
        );
        let veil = {
            let world = app.world_mut();
            world
                .query_filtered::<&BackgroundColor, With<FadeVeil>>()
                .single(world)
                .unwrap()
                .0
                .alpha()
        };
        assert!(veil > 0.1 && veil < 1., "velo a medias: {veil}");
    }

    #[test]
    fn after_the_fade_the_player_is_back_at_the_start_with_full_life() {
        let mut app = app();
        let e = player(&mut app);
        app.world_mut().get_mut::<Transform>(e).unwrap().translation = Vec3::new(300., 50., 1.);
        kill(&mut app);
        run(&mut app, 40);
        assert!(app.world().get::<Dead>(e).is_none());
        let health = app.world().get::<Health>(e).unwrap();
        assert_eq!(health.quarters, health.max);
        let at = app
            .world()
            .get::<Transform>(e)
            .unwrap()
            .translation
            .truncate();
        assert!((at.x - PLAYER_START.x).abs() < 1., "volvió al inicio: {at}");
        assert_eq!(*app.world().resource::<Fade>(), Fade::Idle);
    }

    #[test]
    fn the_room_comes_back_as_it_started() {
        let mut app = app();
        // Se ensucia la sala: se come la caja, y se llena de agua y de fuego la grilla.
        let crates: Vec<Entity> = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<Inspectable>>()
                .iter(world)
                .collect()
        };
        for c in crates {
            app.world_mut().despawn(c);
        }
        {
            let mut grid = app.world_mut().resource_mut::<SimGrid>();
            grid.0.fill_rect(0, 0, 320, 20, Cell::Water);
            grid.0.set(5, 100, Cell::Fire);
        }
        kill(&mut app);
        run(&mut app, 40);
        let world = app.world_mut();
        let ids: Vec<String> = world
            .query::<&Inspectable>()
            .iter(world)
            .map(|i| i.id.to_string())
            .collect();
        assert!(
            ids.contains(&"WOOD_BOX_001".to_string()),
            "la caja vuelve: {ids:?}"
        );
        let inspected = world
            .query_filtered::<Entity, With<Inspected>>()
            .iter(world)
            .count();
        assert_eq!(inspected, 1, "una sola caja marcada para inspeccionar");
        let grid = &world.resource::<SimGrid>().0;
        assert_eq!(
            grid.count_in(0, 0, 320, 20, Cell::Water),
            0,
            "sin el agua de arriba"
        );
        assert_eq!(grid.count_in(0, 0, 320, 180, Cell::Fire), 0, "sin fuego");
        assert!(
            grid.count_in(0, 0, 320, 180, Cell::Sand) > 0,
            "el montículo de la demo vuelve"
        );
    }

    #[test]
    fn the_reset_is_announced_once_for_the_code_side() {
        let mut app = app();
        app.init_resource::<Resets>().add_systems(
            Update,
            |mut r: MessageReader<RoomReset>, mut n: ResMut<Resets>| n.0 += r.read().count(),
        );
        kill(&mut app);
        run(&mut app, 60);
        assert_eq!(app.world().resource::<Resets>().0, 1);
    }

    #[derive(Resource, Default)]
    struct Resets(usize);

    #[test]
    fn a_dead_player_ignores_the_keyboard() {
        let mut app = app();
        let e = player(&mut app);
        kill(&mut app);
        let x = app.world().get::<Transform>(e).unwrap().translation.x;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        run(&mut app, 4);
        assert_eq!(app.world().get::<Transform>(e).unwrap().translation.x, x);
    }

    fn jar(drops: u16) -> Container {
        Container {
            kind: codex_core::ContainerKind::Jar,
            fill: (drops > 0).then_some(codex_core::Fill {
                material: codex_core::PourMaterial::Water,
                drops,
            }),
        }
    }

    fn carry(app: &mut App, hand: Hand, inventory: Inventory) {
        let p = player(app);
        app.world_mut().entity_mut(p).insert((hand, inventory));
    }

    fn die_and_come_back(app: &mut App) {
        kill(app);
        run(app, 40);
    }

    /// D-187: al morir se pierde el contenido del recipiente de la mano y de los del inventario, pero
    /// los recipientes se conservan.
    #[test]
    fn dying_empties_the_containers_the_player_carries() {
        let mut app = app();
        let inventory = Inventory {
            containers: vec![jar(300), jar(0)],
            ..Default::default()
        };
        carry(&mut app, Hand::Equipped(jar(500)), inventory);
        die_and_come_back(&mut app);
        let p = player(&mut app);
        assert_eq!(*app.world().get::<Hand>(p).unwrap(), Hand::Equipped(jar(0)));
        let inventory = app.world().get::<Inventory>(p).unwrap();
        assert_eq!(inventory.containers, vec![jar(0), jar(0)]);
    }

    /// D-187: un frasco tirado en el mundo vuelve vacío al inventario, y no queda en la sala.
    #[test]
    fn a_thrown_container_comes_back_empty_to_the_inventory() {
        let mut app = app();
        carry(&mut app, Hand::Empty, Inventory::default());
        let thrown = app.world_mut().spawn(jar(400)).id();
        die_and_come_back(&mut app);
        let p = player(&mut app);
        assert_eq!(
            app.world().get::<Inventory>(p).unwrap().containers,
            vec![jar(0)]
        );
        assert!(app.world().get_entity(thrown).is_err(), "sigue tirado");
    }

    /// Lo que lleva el jugador de otra clase no se toca: las unidades del inventario se quedan.
    #[test]
    fn dying_keeps_the_units_and_lets_go_of_what_was_grabbed() {
        let mut app = app();
        let grabbed = app.world_mut().spawn_empty().id();
        let inventory = Inventory {
            units: vec![(codex_core::Material::Wood, 2)],
            ..Default::default()
        };
        carry(&mut app, Hand::Grabbed(grabbed), inventory);
        die_and_come_back(&mut app);
        let p = player(&mut app);
        assert_eq!(*app.world().get::<Hand>(p).unwrap(), Hand::Empty);
        assert_eq!(
            app.world().get::<Inventory>(p).unwrap().units,
            vec![(codex_core::Material::Wood, 2)]
        );
    }

    #[test]
    fn respawning_refills_the_stamina() {
        let mut app = app();
        let e = player(&mut app);
        app.world_mut()
            .get_mut::<codex_core::Stamina>(e)
            .unwrap()
            .try_spend(100.);
        kill(&mut app);
        // Hasta que reaparece: antes de eso la recuperación no alcanza a llenarla sola.
        for _ in 0..200 {
            if app.world().get::<Dead>(e).is_none() {
                break;
            }
            app.update();
        }
        assert!(app.world().get::<Dead>(e).is_none(), "reapareció");
        assert!(app.world().get::<codex_core::Stamina>(e).unwrap().is_full());
    }
}
