//! Vida del jugador (H1): aplica el daño y la curación, da un período sin daño tras cada golpe
//! y dibuja los corazones arriba a la izquierda. Ver [health-plan](../../../docs/06-production/health-plan.md).
//!
//! La vida vive en `codex_core` ([`Health`]); acá solo se aplica y se muestra. Morir ([`Died`]) se
//! anuncia, pero la reaparición llega en H2.

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use codex_core::{
    DAMAGE_GRACE_SECS, Damage, Died, Grace, Heal, Health, Player, QUARTERS_PER_HEART, Simulation,
};
use std::collections::HashSet;

/// Cuartos de vida que quita la tecla de prueba `F5` (medio corazón) y que devuelve `F6` (un corazón).
const TEST_DAMAGE: u8 = 2;
const TEST_HEAL: u8 = QUARTERS_PER_HEART;

/// Veces por segundo que parpadea el jugador durante el período sin daño.
const BLINK_HZ: f32 = 8.;

const HEART_W: usize = 11;
const HEART_H: usize = 10;
/// Cuánto se agranda el corazón en la pantalla (la escena es el lienzo nativo ×3).
const HEART_SCALE: f32 = 3.;
/// Silueta del corazón: `o` contorno, `f` relleno que se va llenando por cuartos.
const HEART: [&str; HEART_H] = [
    "..ooo.ooo..",
    ".offfoofffo",
    "offfffffffo",
    "offfffffffo",
    "offfffffffo",
    ".offfffffo.",
    "..offfffo..",
    "...offfo...",
    "....ofo....",
    ".....o.....",
];
const OUTLINE: [u8; 4] = [0x6c, 0x71, 0x89, 0xff];
const FILLED: [u8; 4] = [0xd9, 0x4f, 0x5b, 0xff];
const EMPTY: [u8; 4] = [0x2a, 0x2d, 0x40, 0xff];

pub struct HealthPlugin;

impl Plugin for HealthPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Damage>()
            .add_message::<Heal>()
            .add_message::<Died>()
            .add_systems(Startup, spawn_hud)
            .add_systems(
                Update,
                (
                    test_keys,
                    (apply_damage, apply_heal, tick_grace, blink)
                        .chain()
                        .run_if(resource_equals(Simulation::Running)),
                    sync_hearts,
                )
                    .chain(),
            );
    }
}

/// Las cinco imágenes de un corazón: de vacío (0 cuartos) a lleno (4).
#[derive(Resource)]
struct HeartImages([Handle<Image>; 5]);

/// El contenedor de los corazones en pantalla.
#[derive(Component)]
struct HeartsRow;

/// Un corazón de la fila; `slot` es su posición, de izquierda a derecha.
#[derive(Component)]
struct HeartIcon {
    slot: u8,
}

/// Dibuja el corazón con `quarters` cuartos llenos, rellenando de izquierda a derecha.
fn heart_pixels(quarters: u8) -> Vec<u8> {
    let filled_cols = (HEART_W - 2) * quarters as usize / QUARTERS_PER_HEART as usize;
    let mut data = Vec::with_capacity(HEART_W * HEART_H * 4);
    for row in HEART {
        for (x, c) in row.bytes().enumerate() {
            data.extend_from_slice(&match c {
                b'o' => OUTLINE,
                b'f' if x >= 1 && x - 1 < filled_cols => FILLED,
                b'f' => EMPTY,
                _ => [0, 0, 0, 0],
            });
        }
    }
    data
}

fn spawn_hud(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let handles = std::array::from_fn(|quarters| {
        let mut image = Image::new(
            Extent3d {
                width: HEART_W as u32,
                height: HEART_H as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            heart_pixels(quarters as u8),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::nearest();
        images.add(image)
    });
    commands.insert_resource(HeartImages(handles));
    commands.spawn((
        HeartsRow,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(12.),
            top: Val::Px(12.),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.),
            ..default()
        },
    ));
}

/// Mantiene la fila de corazones igual a la vida del jugador: uno por cada corazón máximo y cada
/// uno con sus cuartos llenos.
fn sync_hearts(
    mut commands: Commands,
    images: Option<Res<HeartImages>>,
    player: Query<&Health, With<Player>>,
    row: Query<Entity, With<HeartsRow>>,
    mut icons: Query<(Entity, &HeartIcon, &mut ImageNode)>,
) {
    let (Some(images), Ok(health), Ok(row)) = (images, player.single(), row.single()) else {
        return;
    };
    let slots = health.heart_slots();
    let have = icons.iter().count() as u8;
    if have != slots {
        for (entity, _, _) in &icons {
            commands.entity(entity).despawn();
        }
        commands.entity(row).with_children(|row| {
            for slot in 0..slots {
                row.spawn((
                    HeartIcon { slot },
                    ImageNode::new(images.0[health.quarters_in_slot(slot) as usize].clone()),
                    Node {
                        width: Val::Px(HEART_W as f32 * HEART_SCALE),
                        height: Val::Px(HEART_H as f32 * HEART_SCALE),
                        ..default()
                    },
                ));
            }
        });
        return;
    }
    for (_, icon, mut node) in &mut icons {
        let handle = &images.0[health.quarters_in_slot(icon.slot) as usize];
        if node.image != *handle {
            node.image = handle.clone();
        }
    }
}

/// Aplica el daño pedido, salvo a quien está en su período sin daño. Dos golpes en el mismo cuadro
/// cuentan como uno solo.
fn apply_damage(
    mut commands: Commands,
    mut hits: MessageReader<Damage>,
    mut died: MessageWriter<Died>,
    mut creatures: Query<(&mut Health, Option<&Grace>)>,
) {
    let mut hit_now = HashSet::new();
    for hit in hits.read() {
        let Ok((mut health, grace)) = creatures.get_mut(hit.target) else {
            continue;
        };
        if grace.is_some() || health.is_dead() || !hit_now.insert(hit.target) {
            continue;
        }
        if health.damage(hit.quarters) {
            died.write(Died { entity: hit.target });
        } else {
            commands.entity(hit.target).insert(Grace(DAMAGE_GRACE_SECS));
        }
    }
}

fn apply_heal(mut heals: MessageReader<Heal>, mut creatures: Query<&mut Health>) {
    for heal in heals.read() {
        if let Ok(mut health) = creatures.get_mut(heal.target)
            && !health.is_dead()
        {
            health.heal(heal.quarters);
        }
    }
}

/// Descuenta el período sin daño y lo quita al terminar. Solo corre con el mundo en marcha: si se
/// abre el Hacker Mode, el tiempo sin daño también se pausa.
fn tick_grace(mut commands: Commands, time: Res<Time>, mut graced: Query<(Entity, &mut Grace)>) {
    for (entity, mut grace) in &mut graced {
        grace.0 -= time.delta_secs();
        if grace.0 <= 0. {
            commands.entity(entity).remove::<Grace>();
        }
    }
}

/// El jugador parpadea mientras no puede recibir daño.
fn blink(mut creatures: Query<(&mut Sprite, Option<&Grace>), With<Health>>) {
    for (mut sprite, grace) in &mut creatures {
        let alpha = match grace {
            Some(grace) if ((grace.0 * BLINK_HZ * 2.) as u32).is_multiple_of(2) => 0.35,
            _ => 1.,
        };
        if sprite.color.alpha() != alpha {
            sprite.color.set_alpha(alpha);
        }
    }
}

/// Herramienta de prueba de H1: `F5` quita medio corazón al jugador y `F6` le devuelve uno.
fn test_keys(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    simulation: Res<Simulation>,
    player: Query<Entity, With<Player>>,
    mut damage: MessageWriter<Damage>,
    mut heal: MessageWriter<Heal>,
) {
    let (Some(keys), Ok(player)) = (keys, player.single()) else {
        return;
    };
    if *simulation != Simulation::Running {
        return;
    }
    if keys.just_pressed(KeyCode::F5) {
        damage.write(Damage {
            target: player,
            quarters: TEST_DAMAGE,
        });
    }
    if keys.just_pressed(KeyCode::F6) {
        heal.write(Heal {
            target: player,
            quarters: TEST_HEAL,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Simulation>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .add_plugins(HealthPlugin);
        let player = app
            .world_mut()
            .spawn((Player, Health::hearts(3), Sprite::default()))
            .id();
        app.update();
        (app, player)
    }

    fn quarters(app: &App, e: Entity) -> u8 {
        app.world().get::<Health>(e).unwrap().quarters
    }

    fn hit(app: &mut App, target: Entity, quarters: u8) {
        app.world_mut().write_message(Damage { target, quarters });
        app.update();
    }

    #[test]
    fn a_hit_takes_the_quarters_and_starts_the_grace_period() {
        let (mut app, player) = app();
        hit(&mut app, player, 2);
        assert_eq!(quarters(&app, player), 10);
        assert!(app.world().get::<Grace>(player).is_some());
    }

    #[test]
    fn hits_during_the_grace_period_are_ignored_until_it_ends() {
        let (mut app, player) = app();
        hit(&mut app, player, 2);
        hit(&mut app, player, 2);
        assert_eq!(
            quarters(&app, player),
            10,
            "ignorado en el período sin daño"
        );
        for _ in 0..11 {
            app.update();
        }
        assert!(app.world().get::<Grace>(player).is_none(), "ya terminó");
        hit(&mut app, player, 2);
        assert_eq!(quarters(&app, player), 8);
    }

    #[test]
    fn two_hits_in_the_same_frame_count_once() {
        let (mut app, player) = app();
        app.world_mut().write_message(Damage {
            target: player,
            quarters: 2,
        });
        app.world_mut().write_message(Damage {
            target: player,
            quarters: 3,
        });
        app.update();
        assert_eq!(quarters(&app, player), 10);
    }

    #[derive(Resource, Default)]
    struct Deaths(usize);

    #[test]
    fn running_out_of_life_announces_the_death_once() {
        let (mut app, player) = app();
        app.init_resource::<Deaths>().add_systems(
            Update,
            |mut died: MessageReader<Died>, mut n: ResMut<Deaths>| {
                n.0 += died.read().count();
            },
        );
        for _ in 0..5 {
            hit(&mut app, player, 4);
            for _ in 0..11 {
                app.update();
            }
        }
        assert_eq!(quarters(&app, player), 0);
        assert_eq!(app.world().resource::<Deaths>().0, 1);
    }

    #[test]
    fn healing_is_capped_at_the_maximum() {
        let (mut app, player) = app();
        hit(&mut app, player, 2);
        app.world_mut().write_message(Heal {
            target: player,
            quarters: 40,
        });
        app.update();
        assert_eq!(quarters(&app, player), 12);
    }

    #[test]
    fn a_paused_world_does_not_run_down_the_grace_period() {
        let (mut app, player) = app();
        hit(&mut app, player, 2);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        for _ in 0..30 {
            app.update();
        }
        assert!(app.world().get::<Grace>(player).is_some());
    }

    #[test]
    fn the_player_blinks_during_the_grace_period_and_is_solid_again_after() {
        let (mut app, player) = app();
        hit(&mut app, player, 2);
        let mut alphas = HashSet::new();
        for _ in 0..8 {
            app.update();
            alphas.insert((app.world().get::<Sprite>(player).unwrap().color.alpha() * 100.) as u32);
        }
        assert!(
            alphas.contains(&35) && alphas.contains(&100),
            "parpadea: {alphas:?}"
        );
        for _ in 0..8 {
            app.update();
        }
        assert_eq!(app.world().get::<Sprite>(player).unwrap().color.alpha(), 1.);
    }

    #[test]
    fn the_hud_shows_one_heart_per_full_heart_with_its_quarters() {
        let (mut app, player) = app();
        app.update();
        let count = |app: &mut App| {
            app.world_mut()
                .query::<&HeartIcon>()
                .iter(app.world())
                .count()
        };
        assert_eq!(count(&mut app), 3);
        hit(&mut app, player, 5);
        app.update();
        let images = app.world().resource::<HeartImages>().0.clone();
        let mut shown: Vec<(u8, Handle<Image>)> = app
            .world_mut()
            .query::<(&HeartIcon, &ImageNode)>()
            .iter(app.world())
            .map(|(i, n)| (i.slot, n.image.clone()))
            .collect();
        shown.sort_by_key(|s| s.0);
        // Quedan 7 cuartos: un corazón lleno, tres cuartos y uno vacío.
        let expected = [&images[4], &images[3], &images[0]];
        for ((_, got), want) in shown.iter().zip(expected) {
            assert_eq!(got, want);
        }
    }

    #[test]
    fn hearts_fill_from_the_left_by_quarters() {
        let count_filled = |q: u8| {
            heart_pixels(q)
                .chunks(4)
                .filter(|px| *px == FILLED.as_slice())
                .count()
        };
        assert_eq!(count_filled(0), 0);
        assert!(count_filled(1) < count_filled(2) && count_filled(2) < count_filled(3));
        assert!(count_filled(3) < count_filled(4));
    }
}
