//! La patada del jugador ([D-189], A-KICK): `F` patea, mantener `F` la carga y soltarla da una patada
//! cargada que empuja y daña más.
//!
//! [D-189]: ../../../docs/07-audit/decision-log.md
//!
//! - **Simple:** un toque a `F`. Un cuarto de corazón de daño y un empujón corto. Es gratis.
//! - **Cargada:** mantener `F` [`CHARGE_SECS`] y soltar. Dos cuartos y un empujón mucho más fuerte.
//!   Cuando exista el aguante la gastará ([D-192], [Q-191]); mientras tanto no cuesta nada y la
//!   limitan el tiempo de carga y la espera.
//! - **Qué alcanza:** una caja baja delante de los pies del jugador. A los enemigos con vida los daña
//!   y los empuja; a los objetos con [`Weight`](crate::push::Weight) les da velocidad lateral (lo
//!   liviano va lejos, lo pesado casi no se mueve).
//! - **Esqueleto:** lo desarma sin dañarlo ([`Disarmable`], [D-189]).
//! - **Naranjoso rodando:** la patada lo daña y le **cambia el rumbo**: sigue rodando, ahora lejos de
//!   quien lo pateó, y un rato después de la patada lo que se lleve por delante, otro enemigo, lo
//!   lastima ([`Ricochet`], `PROPUESTA` de [D-189]).
//!
//! **Romper:** la patada cuenta contra lo frágil que alcanza y, al llegar al límite, lo rompe y suelta
//! sus unidades ([`breakable`](crate::breakable), A-DROP, [D-200]).
//!
//! [D-192]: ../../../docs/07-audit/decision-log.md
//! [D-200]: ../../../docs/07-audit/decision-log.md#d-200
//! [Q-191]: ../../../docs/07-audit/open-questions.md

use crate::{
    enemies::{Body, Mood, Naranjoso},
    grab::{Held, facing_of},
    locomotion::{Facing, Shoved},
    movement::{Knockback, PLAYER_HALF},
    push::{PUSH_LIMIT, Weight},
    respawn::Dead,
};
use bevy::prelude::*;
use codex_core::{Collider, Damage, Health, PhysicalBody, Player, Simulation, Stamina};

/// Tecla de la patada.
const KICK_KEY: KeyCode = KeyCode::KeyF;
/// Cuánto hay que mantener la tecla para que la patada salga cargada (`PROPUESTA`, a ajustar).
pub(crate) const CHARGE_SECS: f32 = 0.6;
/// Espera entre una patada y la siguiente.
const COOLDOWN_SECS: f32 = 0.35;
/// Cuánto sale la patada del cuerpo del jugador, en píxeles.
const REACH: f32 = 36.;
/// Mitad del alto de la caja de la patada: una caja baja, a la altura de las piernas.
const BOX_HALF_Y: f32 = 26.;
/// Cuánto dura el destello provisorio de la patada.
const FLASH_SECS: f32 = 0.12;
/// Cuánto dura el empujón de un enemigo pateado.
const SHOVE_SECS: f32 = 0.25;
/// Cuánto rueda como mínimo un Naranjoso al que patearon rodando.
const ROLL_AFTER_KICK: f32 = 0.8;
/// Cuánto dura el «rebote» de Naranjoso pateado, en el que lastima a otros enemigos.
const RICOCHET_SECS: f32 = 1.5;
/// Daño del rebote de Naranjoso a otro enemigo, en cuartos.
const RICOCHET_QUARTERS: u8 = 1;
/// Empujón del rebote.
const RICOCHET_SHOVE: f32 = 320.;

/// Lo que da cada tipo de patada.
#[derive(Clone, Copy, Debug)]
struct Power {
    /// Daño a los enemigos, en cuartos de corazón.
    quarters: u8,
    /// Velocidad con la que sale despedido un enemigo, en px/s.
    shove: f32,
    /// Velocidad que le da a un objeto de peso 1, en px/s.
    object: f32,
}

const SIMPLE: Power = Power {
    quarters: 1,
    shove: 220.,
    object: 220.,
};
const CHARGED: Power = Power {
    quarters: 2,
    shove: 480.,
    object: 520.,
};

fn power(charged: bool) -> Power {
    if charged { CHARGED } else { SIMPLE }
}

/// Estado de la patada del jugador.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct Kicker {
    /// Cuánto lleva cargando, en segundos.
    pub held: f32,
    /// Cuánto falta para poder patear de nuevo.
    pub cooldown: f32,
}

/// El jugador patea: desde dónde, hacia qué lado y si va cargada.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct PlayerKick {
    pub from: Vec2,
    pub dir: f32,
    pub charged: bool,
}

/// Una patada alcanzó a una criatura.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Kicked {
    pub target: Entity,
    pub dir: f32,
    pub charged: bool,
}

/// Una criatura a la que la patada **desarma** en vez de dañar (el Esqueleto).
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Disarmable;

/// Naranjoso pateado: durante un rato, lo que se lleve por delante rodando lo lastima.
#[derive(Component, Debug, Clone, Copy)]
pub(crate) struct Ricochet(f32);

/// Destello provisorio de la patada ([art-pending](../../../docs/00-overview/art-pending.md)).
#[derive(Component)]
struct KickFlash(f32);

/// Barra provisoria de la carga.
#[derive(Component)]
struct ChargeBar;

pub struct KickPlugin;

impl Plugin for KickPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerKick>()
            .add_message::<Kicked>()
            .add_systems(
                Update,
                (
                    (
                        kick_input,
                        resolve_kick,
                        react_to_kick,
                        crate::skeleton::disarm_on_kick,
                        ricochet,
                    )
                        .chain()
                        .run_if(resource_equals(Simulation::Running)),
                    show_effects,
                ),
            );
    }
}

/// Lee `F`: mantenerla carga, soltarla patea (cargada si llegó a [`CHARGE_SECS`]).
#[allow(clippy::type_complexity)]
fn kick_input(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut player: Query<
        (
            &Transform,
            &Sprite,
            &mut Kicker,
            &mut Stamina,
            Has<Dead>,
            Has<Knockback>,
        ),
        With<Player>,
    >,
    mut kicks: MessageWriter<PlayerKick>,
) {
    let Ok((at, sprite, mut kicker, mut stamina, dead, knocked)) = player.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    kicker.cooldown = (kicker.cooldown - dt).max(0.);
    if dead || knocked {
        kicker.held = 0.;
        return;
    }
    // Un toque más corto que un cuadro entra y sale entre dos lecturas: `pressed` ya no está, pero
    // `just_pressed` sí.
    if (keys.pressed(KICK_KEY) || keys.just_pressed(KICK_KEY)) && kicker.cooldown <= 0. {
        kicker.held += dt;
    }
    if keys.just_released(KICK_KEY) {
        if kicker.cooldown <= 0. && kicker.held > 0. {
            // Sin aguante la cargada no sale: queda como simple y no quita vida (D-200).
            let charged =
                kicker.held >= CHARGE_SECS && stamina.try_spend(codex_core::CHARGED_KICK_COST);
            kicks.write(PlayerKick {
                from: at.translation.truncate(),
                dir: facing_of(sprite),
                charged,
            });
            kicker.cooldown = COOLDOWN_SECS;
        }
        kicker.held = 0.;
    }
}

/// La caja de la patada: delante de los pies del jugador.
pub(crate) fn kick_box(from: Vec2, dir: f32) -> (Vec2, Vec2) {
    let center = Vec2::new(
        from.x + dir * (PLAYER_HALF.x + REACH / 2.),
        from.y - PLAYER_HALF.y + BOX_HALF_Y,
    );
    (center, Vec2::new(REACH / 2., BOX_HALF_Y))
}

pub(crate) fn overlap(a: Vec2, a_half: Vec2, b: Vec2, b_half: Vec2) -> bool {
    (a.x - b.x).abs() < a_half.x + b_half.x && (a.y - b.y).abs() < a_half.y + b_half.y
}

/// Aplica la patada a lo que alcanza: daña a las criaturas y mueve los objetos.
#[allow(clippy::type_complexity)]
fn resolve_kick(
    mut commands: Commands,
    mut kicks: MessageReader<PlayerKick>,
    creatures: Query<(Entity, &Transform, &Body, &Health, Has<Disarmable>), Without<Player>>,
    mut objects: Query<
        (&Transform, &Collider, &Weight, &mut crate::Velocity),
        (With<PhysicalBody>, Without<Player>, Without<Held>),
    >,
    mut damage: MessageWriter<Damage>,
    mut kicked: MessageWriter<Kicked>,
) {
    for kick in kicks.read() {
        let (center, half) = kick_box(kick.from, kick.dir);
        let power = power(kick.charged);
        // Destello provisorio.
        let flash = if kick.charged { 1.5 } else { 1. };
        commands.spawn((
            KickFlash(FLASH_SECS),
            Sprite::from_color(
                if kick.charged {
                    Color::srgb_u8(255, 205, 128)
                } else {
                    Color::srgb_u8(240, 240, 240)
                },
                half * 2. * flash,
            ),
            Transform::from_translation(center.extend(3.)),
        ));
        for (entity, t, body, health, disarmable) in &creatures {
            if health.quarters == 0 || !overlap(center, half, t.translation.truncate(), body.half) {
                continue;
            }
            kicked.write(Kicked {
                target: entity,
                dir: kick.dir,
                charged: kick.charged,
            });
            if !disarmable {
                damage.write(Damage {
                    target: entity,
                    quarters: power.quarters,
                });
            }
        }
        for (t, c, weight, mut velocity) in &mut objects {
            if weight.0 >= PUSH_LIMIT || !overlap(center, half, t.translation.truncate(), c.half) {
                continue;
            }
            // Lo liviano sale lejos; lo pesado casi no se mueve.
            velocity.0.x = kick.dir * power.object / weight.0.max(1.);
        }
    }
}

/// Qué le pasa a cada criatura pateada: empujón, o el cambio de rumbo de Naranjoso rodando.
#[allow(clippy::type_complexity)]
fn react_to_kick(
    mut commands: Commands,
    mut kicks: MessageReader<Kicked>,
    mut naranjosos: Query<(&mut Naranjoso, &mut Facing)>,
    disarmable: Query<(), With<Disarmable>>,
) {
    for kick in kicks.read() {
        if let Ok((mut n, mut facing)) = naranjosos.get_mut(kick.target)
            && let Mood::Roll(left) = n.mood
        {
            // Rodando no se lo empuja: se le cambia el rumbo y sigue.
            facing.0 = kick.dir;
            n.mood = Mood::Roll(left.max(ROLL_AFTER_KICK));
            commands.entity(kick.target).insert(Ricochet(RICOCHET_SECS));
            continue;
        }
        if disarmable.contains(kick.target) {
            continue;
        }
        commands.entity(kick.target).insert(Shoved {
            vx: kick.dir * power(kick.charged).shove,
            left: SHOVE_SECS,
        });
    }
}

/// Naranjoso pateado mientras rueda lastima a otro enemigo que se lleve por delante, durante un rato.
#[allow(clippy::type_complexity)]
fn ricochet(
    time: Res<Time>,
    mut commands: Commands,
    mut rolling: Query<(Entity, &Transform, &Body, &mut Ricochet, &Naranjoso)>,
    others: Query<(Entity, &Transform, &Body, &Health), (Without<Ricochet>, Without<Player>)>,
    mut damage: MessageWriter<Damage>,
) {
    let dt = time.delta_secs();
    for (entity, t, body, mut r, n) in &mut rolling {
        r.0 -= dt;
        if r.0 <= 0. || !matches!(n.mood, Mood::Roll(_)) {
            commands.entity(entity).remove::<Ricochet>();
            continue;
        }
        for (other, ot, ob, health) in &others {
            if health.quarters == 0
                || !overlap(
                    t.translation.truncate(),
                    body.half,
                    ot.translation.truncate(),
                    ob.half,
                )
            {
                continue;
            }
            damage.write(Damage {
                target: other,
                quarters: RICOCHET_QUARTERS,
            });
            let away = (ot.translation.x - t.translation.x).signum();
            commands.entity(other).insert(Shoved {
                vx: away * RICOCHET_SHOVE,
                left: SHOVE_SECS,
            });
        }
    }
}

/// Efectos provisorios: el destello se apaga solo y una barra sobre el jugador muestra la carga.
#[allow(clippy::type_complexity)]
fn show_effects(
    time: Res<Time>,
    mut commands: Commands,
    mut flashes: Query<(Entity, &mut KickFlash)>,
    player: Query<(&Transform, &Kicker), With<Player>>,
    mut bar: Query<(Entity, &mut Transform, &mut Sprite), (With<ChargeBar>, Without<Player>)>,
) {
    for (entity, mut flash) in &mut flashes {
        flash.0 -= time.delta_secs();
        if flash.0 <= 0. {
            commands.entity(entity).despawn();
        }
    }
    let Ok((at, kicker)) = player.single() else {
        return;
    };
    // Una carga corta (un toque) no muestra barra.
    let charging = kicker.held > 0.12;
    let full = kicker.held >= CHARGE_SECS;
    let width = 40. * (kicker.held / CHARGE_SECS).min(1.);
    let color = if full {
        Color::srgb_u8(255, 205, 128)
    } else {
        Color::srgb_u8(200, 200, 210)
    };
    let pos = Vec3::new(at.translation.x, at.translation.y + PLAYER_HALF.y + 12., 3.);
    match (charging, bar.single_mut()) {
        (true, Ok((_, mut t, mut sprite))) => {
            t.translation = pos;
            sprite.custom_size = Some(Vec2::new(width, 5.));
            sprite.color = color;
        }
        (true, Err(_)) => {
            commands.spawn((
                ChargeBar,
                Sprite::from_color(color, Vec2::new(width, 5.)),
                Transform::from_translation(pos),
            ));
        }
        (false, Ok((entity, ..))) => commands.entity(entity).despawn(),
        (false, Err(_)) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FLOOR_TOP, SimViewPlugin, WorldPlugin};
    use bevy::time::TimeUpdateStrategy;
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
        let enemies: Vec<Entity> = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<Body>>()
                .iter(world)
                .collect()
        };
        for e in enemies {
            app.world_mut().entity_mut(e).despawn();
        }
        app
    }

    fn player(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<Player>>()
            .single(world)
            .unwrap()
    }

    fn put_player(app: &mut App, x: f32) -> Entity {
        let p = player(app);
        let mut e = app.world_mut().entity_mut(p);
        e.get_mut::<Transform>().unwrap().translation = Vec3::new(x, FLOOR_TOP + PLAYER_HALF.y, 1.);
        e.get_mut::<Sprite>().unwrap().flip_x = false;
        p
    }

    /// Un enemigo de prueba (una caja con vida), parado delante del jugador.
    fn dummy(app: &mut App, x: f32, disarmable: bool) -> Entity {
        let half = Vec2::new(14., 22.);
        let mut e = app.world_mut().spawn((
            Body { half },
            Health::hearts(2),
            crate::Velocity::default(),
            Transform::from_xyz(x, FLOOR_TOP + half.y, 1.),
        ));
        if disarmable {
            e.insert(Disarmable);
        }
        e.id()
    }

    /// Pone a Naranjoso en `x`.
    fn add_naranjoso(app: &mut App, x: f32) {
        {
            let world = app.world_mut();
            let mut commands = world.commands();
            crate::enemies::spawn_naranjoso(&mut commands);
            world.flush();
        }
        let world = app.world_mut();
        let mut q = world.query_filtered::<&mut Transform, With<Naranjoso>>();
        q.single_mut(world).unwrap().translation.x = x;
    }

    fn quarters(app: &App, e: Entity) -> u8 {
        app.world().get::<Health>(e).unwrap().quarters
    }

    /// Mantiene `F` `frames` cuadros y la suelta.
    fn kick(app: &mut App, frames: usize) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KICK_KEY);
        for _ in 0..frames {
            app.update();
        }
        release_kick(app);
    }

    /// Suelta `F`: el cuadro en que se suelta el sistema la ve, y después se limpia la entrada.
    fn release_kick(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KICK_KEY);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
    }

    #[test]
    fn a_tap_is_a_simple_kick_that_hurts_a_quarter() {
        let mut app = app();
        put_player(&mut app, -300.);
        let d = dummy(&mut app, -300. + 18. + 20., false);
        app.update();
        kick(&mut app, 2);
        assert_eq!(quarters(&app, d), 8 - SIMPLE.quarters);
    }

    #[test]
    fn holding_it_makes_a_charged_kick_that_hurts_and_pushes_more() {
        let hit = |frames: usize| {
            let mut app = app();
            put_player(&mut app, -300.);
            let d = dummy(&mut app, -300. + 18. + 20., false);
            app.update();
            kick(&mut app, frames);
            // El empujón lo aplica la locomoción de los enemigos: acá se mira que lo reciba.
            let shove = app.world().get::<Shoved>(d).map_or(0., |s| s.vx);
            (8 - quarters(&app, d), shove)
        };
        let (simple, simple_shove) = hit(2);
        let (charged, charged_shove) = hit(40);
        assert_eq!(simple, SIMPLE.quarters);
        assert_eq!(charged, CHARGED.quarters);
        assert!(charged_shove > simple_shove && simple_shove > 0.);
    }

    /// Fuera de alcance o detrás, no pega.
    #[test]
    fn it_does_not_reach_what_is_far_or_behind() {
        let mut app = app();
        put_player(&mut app, -300.);
        let far = dummy(&mut app, -300. + 18. + REACH + 60., false);
        let behind = dummy(&mut app, -300. - 18. - 20., false);
        app.update();
        kick(&mut app, 2);
        assert_eq!(quarters(&app, far), 8);
        assert_eq!(quarters(&app, behind), 8);
    }

    /// Un toque corto no carga, y la espera entre patadas evita pegar dos veces seguidas.
    #[test]
    fn there_is_a_cooldown_between_kicks() {
        let mut app = app();
        put_player(&mut app, -300.);
        // Con 20 cuadros de vida entre patadas no hay espera que valga: se comprueba la espera misma.
        let p = player(&mut app);
        let d = dummy(&mut app, -300. + 18. + 20., false);
        app.update();
        kick(&mut app, 2);
        assert!(app.world().get::<Kicker>(p).unwrap().cooldown > 0.);
        let after_first = quarters(&app, d);
        // Otra patada pegada a la primera: dentro de la espera, no sale.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KICK_KEY);
        app.update();
        release_kick(&mut app);
        assert_eq!(quarters(&app, d), after_first, "pegó dentro de la espera");
    }

    /// Patear un objeto liviano lo manda lejos; uno pesado casi no se mueve; el que no se mueve, nada.
    #[test]
    fn a_kick_sends_light_things_far_and_heavy_things_not_much() {
        let travel = |weight: f32| {
            let mut app = app();
            put_player(&mut app, -300.);
            let half = Vec2::new(16., 16.);
            let b = app
                .world_mut()
                .spawn((
                    PhysicalBody { density: 1.5 },
                    Collider { half },
                    codex_core::Solid,
                    Weight(weight),
                    Transform::from_xyz(-300. + 18. + 18., FLOOR_TOP + half.y, 1.),
                ))
                .id();
            app.update();
            let x0 = app.world().get::<Transform>(b).unwrap().translation.x;
            kick(&mut app, 40);
            for _ in 0..60 {
                app.update();
            }
            app.world().get::<Transform>(b).unwrap().translation.x - x0
        };
        let (light, heavy, fixed) = (travel(1.), travel(4.), travel(f32::INFINITY));
        assert!(light > 60., "la liviana casi no se movió: {light}");
        assert!(
            heavy > 0. && heavy < light * 0.5,
            "liviana {light}, pesada {heavy}"
        );
        assert_eq!(fixed, 0., "lo inmóvil se movió");
    }

    /// La patada cargada lo manda más lejos que la simple.
    #[test]
    fn a_charged_kick_sends_an_object_farther() {
        let travel = |frames: usize| {
            let mut app = app();
            put_player(&mut app, -300.);
            let half = Vec2::new(16., 16.);
            let b = app
                .world_mut()
                .spawn((
                    PhysicalBody { density: 1.5 },
                    Collider { half },
                    codex_core::Solid,
                    Weight(1.),
                    Transform::from_xyz(-300. + 18. + 18., FLOOR_TOP + half.y, 1.),
                ))
                .id();
            app.update();
            let x0 = app.world().get::<Transform>(b).unwrap().translation.x;
            kick(&mut app, frames);
            for _ in 0..80 {
                app.update();
            }
            app.world().get::<Transform>(b).unwrap().translation.x - x0
        };
        assert!(travel(40) > travel(2) * 1.5);
    }

    /// La patada desarma a quien se puede desarmar, sin quitarle vida.
    #[test]
    fn a_disarmable_creature_is_kicked_but_not_hurt() {
        let mut app = app();
        put_player(&mut app, -300.);
        let d = dummy(&mut app, -300. + 18. + 20., true);
        let seen = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = seen.clone();
        app.add_systems(Update, move |mut kicked: MessageReader<Kicked>| {
            counter.fetch_add(kicked.read().count(), std::sync::atomic::Ordering::SeqCst);
        });
        app.update();
        kick(&mut app, 2);
        assert_eq!(quarters(&app, d), 8, "le quitó vida");
        assert!(
            seen.load(std::sync::atomic::Ordering::SeqCst) > 0,
            "no avisó la patada"
        );
    }

    /// Patear a Naranjoso mientras rueda le cambia el rumbo, lo lastima y sigue rodando.
    #[test]
    fn kicking_a_rolling_naranjoso_deviates_and_hurts_it_and_it_keeps_rolling() {
        let mut app = app();
        put_player(&mut app, -300.);
        add_naranjoso(&mut app, -300. + 18. + 20.);
        let n = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<Naranjoso>>()
                .single(world)
                .unwrap()
        };
        {
            let world = app.world_mut();
            let mut q = world.query::<(&mut Naranjoso, &mut Facing)>();
            let (mut naranjoso, mut facing) = q.single_mut(world).unwrap();
            naranjoso.mood = Mood::Roll(0.3);
            facing.0 = -1.;
        }
        app.world_mut().write_message(PlayerKick {
            from: Vec2::new(-300., FLOOR_TOP + PLAYER_HALF.y),
            dir: 1.,
            charged: false,
        });
        app.update();
        app.update();
        assert!(matches!(
            app.world().get::<Naranjoso>(n).unwrap().mood,
            Mood::Roll(_)
        ));
        assert_eq!(
            app.world().get::<Facing>(n).unwrap().0,
            1.,
            "no cambió de rumbo"
        );
        assert!(app.world().get::<Ricochet>(n).is_some());
        assert!(quarters(&app, n) < 8, "no lo lastimó");
    }

    /// El rebote de Naranjoso pateado lastima a otro enemigo, pero no si nadie lo pateó.
    #[test]
    fn a_kicked_rolling_naranjoso_hurts_another_enemy_it_runs_into() {
        let run = |kicked: bool| {
            let mut app = app();
            put_player(&mut app, -400.);
            add_naranjoso(&mut app, 0.);
            let victim = dummy(&mut app, 20., false);
            let n = {
                let world = app.world_mut();
                world
                    .query_filtered::<Entity, With<Naranjoso>>()
                    .single(world)
                    .unwrap()
            };
            {
                let world = app.world_mut();
                let mut q = world.query::<(&mut Naranjoso, &mut Facing)>();
                let (mut naranjoso, mut facing) = q.single_mut(world).unwrap();
                naranjoso.mood = Mood::Roll(1.);
                facing.0 = 1.;
            }
            if kicked {
                app.world_mut()
                    .entity_mut(n)
                    .insert(Ricochet(RICOCHET_SECS));
            }
            app.update();
            app.update();
            quarters(&app, victim)
        };
        assert!(run(true) < 8, "el rebote no lastimó");
        assert_eq!(run(false), 8, "lastimó sin que lo patearan");
    }

    /// Un toque tan corto que entra y sale en el mismo cuadro también patea.
    #[test]
    fn a_tap_shorter_than_a_frame_still_kicks() {
        let mut app = app();
        put_player(&mut app, -300.);
        let d = dummy(&mut app, -300. + 18. + 20., false);
        app.update();
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KICK_KEY);
            keys.release(KICK_KEY);
        }
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
        assert_eq!(quarters(&app, d), 8 - SIMPLE.quarters);
    }

    /// Con muchas patadas Naranjoso llega a 0 de vida y se elimina (no queda caminando sin poder
    /// ser pateado): D-189.
    #[test]
    fn enough_kicks_eliminate_naranjoso() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        add_naranjoso(&mut app, -300. + 18. + 24.);
        let n = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<Naranjoso>>()
                .single(world)
                .unwrap()
        };
        app.update();
        for _ in 0..10 {
            if app.world().get_entity(n).is_err() {
                break;
            }
            {
                let world = app.world_mut();
                world.get_mut::<Transform>(n).unwrap().translation.x = -300. + 18. + 24.;
                world.get_mut::<Transform>(p).unwrap().translation.x = -300.;
            }
            app.update();
            kick(&mut app, 2);
            for _ in 0..60 {
                app.update();
            }
        }
        assert!(app.world().get_entity(n).is_err(), "sigue en pie");
        let world = app.world_mut();
        let corpses = world.query::<&crate::enemies::Corpse>().iter(world).count();
        assert!(corpses <= 1, "queda más de un cuerpo");
    }

    fn stamina_of(app: &App, e: Entity) -> f32 {
        app.world().get::<Stamina>(e).unwrap().current()
    }

    #[test]
    fn a_charged_kick_spends_thirty_five_stamina_and_a_simple_one_nothing() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        app.update();
        kick(&mut app, 2);
        assert_eq!(
            stamina_of(&app, p),
            codex_core::STAMINA_MAX,
            "la simple es gratis"
        );
        // Se espera el enfriamiento y se carga.
        for _ in 0..30 {
            app.update();
        }
        kick(&mut app, 40);
        let left = stamina_of(&app, p);
        assert!(
            (left - (codex_core::STAMINA_MAX - codex_core::CHARGED_KICK_COST)).abs() < 2.,
            "{left}"
        );
    }

    #[test]
    fn without_stamina_the_charged_kick_comes_out_simple_and_never_hurts_the_player() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        let d = dummy(&mut app, -300. + 18. + 20., false);
        app.update();
        app.world_mut()
            .get_mut::<Stamina>(p)
            .unwrap()
            .try_spend(100.);
        let hearts = app.world().get::<Health>(p).unwrap().quarters;
        kick(&mut app, 40);
        assert_eq!(quarters(&app, d), 8 - SIMPLE.quarters, "salió simple");
        assert_eq!(app.world().get::<Health>(p).unwrap().quarters, hearts);
        assert!(
            stamina_of(&app, p) < codex_core::CHARGED_KICK_COST,
            "no gastó lo que no tenía"
        );
    }

    #[test]
    fn with_exactly_enough_stamina_the_charged_kick_comes_out() {
        let mut app = app();
        let p = put_player(&mut app, -300.);
        let d = dummy(&mut app, -300. + 18. + 20., false);
        app.update();
        *app.world_mut().get_mut::<Stamina>(p).unwrap() =
            Stamina::with_max(codex_core::CHARGED_KICK_COST);
        kick(&mut app, 40);
        assert_eq!(quarters(&app, d), 8 - CHARGED.quarters);
    }
}
