//! Naranjoso y el Mímico, con vida propia (paso H4 del [health-plan]).
//!
//! [health-plan]: ../../../docs/06-production/health-plan.md
//!
//! Primera versión con dibujos provisorios y números provisorios (`PROPUESTA`, ver [Q-132]):
//!
//! - **Naranjoso** está quieta y tierna hasta que **te ve**: un cono de visión con alcance, que
//!   no atraviesa sólidos ni el humo (la vista lee presentación, [D-011]). Al verte se detiene e
//!   inclina la cabeza, y te persigue. Si te pierde, va hasta donde te vio por última vez y, al
//!   rato, vuelve a su lugar. Te patea si te alcanza: medio corazón.
//! - **El Mímico** es un cofre que muerde cuando lo tocás: 3 cuartos, más que Naranjoso porque no
//!   se ve venir. Enseña a inspeccionar antes de tocar.
//!
//! Los dos tienen `Health` (2 y 3 corazones), pero todavía nada les hace daño: la patada y el
//! empuje llegan después ([D-015], [D-132]). Sin retroceso al golpear todavía ([I-24]).
//!
//! [Q-132]: ../../../docs/07-audit/open-questions.md
//! [D-011]: ../../../docs/07-audit/decision-log.md
//! [D-015]: ../../../docs/07-audit/decision-log.md
//! [D-132]: ../../../docs/07-audit/decision-log.md
//! [I-24]: ../../../docs/07-audit/ideas.md

use crate::attacks::{Attacks, Charge, Strike, hit};
use crate::locomotion::{Facing, Intent, Locomotion, Motion, Walk, feel_motion, locomote};
use crate::movement::{self, Footing, Grounded, JUMP_SPEED, MAX_STEP, Velocity, step_in_world};
use crate::perception::{Perceived, Senses, Vision, perceive};
use crate::profile::BodyProfile;
use crate::{Air, FLOOR_TOP, Knock, RoomObject, respawn::Dead, sim_view::SimGrid};
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    sprite::Anchor,
};
use codex_core::{
    Collider, Damage, Grace, Happened, Health, HtmlSource, Inspectable, Player, Simulation, Solid,
};

/// Lo que percibe Naranjoso: un cono de 300 px y 40° de media apertura (la vista lee presentación,
/// [D-011](../../../docs/07-audit/decision-log.md#d-011)) y, cerca, a quien tiene pegado.
const NARANJOSO_SENSES: Senses = Senses {
    eye: Vec2::new(0., 6.),
    vision: Some(Vision {
        range: 300.,
        half_angle_deg: 40.,
    }),
    notice_range: Some(NOTICE_RANGE),
};
/// Sus ataques: una patada de cerca, con aviso, y una rodada a media distancia que empuja.
const NARANJOSO_ATTACKS: Attacks = Attacks {
    strike: Some(Strike {
        reach: KICK_REACH,
        windup: KICK_WINDUP,
        cooldown: MELEE_COOLDOWN,
        quarters: NARANJOSO_KICK,
    }),
    charge: Some(Charge {
        min_distance: ROLL_MIN_DISTANCE,
        max_distance: ROLL_MAX_DISTANCE,
        windup: ROLL_TELEGRAPH,
        secs: ROLL_SECS,
        speed: ROLL_SPEED,
        cooldown: ROLL_COOLDOWN,
        quarters: ROLL_DAMAGE,
        knock: ROLL_KNOCK,
    }),
    throw: None,
};
/// La mordida del Mímico: sin aviso (no se ve venir), más fuerte que la patada de Naranjoso.
const MIMIC_ATTACKS: Attacks = Attacks {
    strike: Some(Strike {
        reach: MIMIC_TOUCH,
        windup: 0.,
        cooldown: MELEE_COOLDOWN,
        quarters: MIMIC_BITE,
    }),
    charge: None,
    throw: None,
};
const NARANJOSO_HALF: Vec2 = Vec2::new(24., 24.);
const NARANJOSO_HEARTS: u8 = 2;
const NARANJOSO_COLOR: Color = Color::srgb(0.96, 0.55, 0.12);
/// Dónde está Naranjoso al armar la sala (a la derecha del pedestal).
pub const NARANJOSO_HOME: f32 = 300.;
/// Segundos quieta, con la cabeza inclinada, antes de perseguir.
const ALERT_SECS: f32 = 0.6;
/// Segundos sin ver al jugador, ya en el último punto visto, antes de volver a su lugar.
const GIVE_UP_SECS: f32 = 3.;
const CHASE_SPEED: f32 = 130.;
const RETURN_SPEED: f32 = 60.;
/// Cuartos de corazón de la patada de Naranjoso (medio corazón).
const NARANJOSO_KICK: u8 = 2;
/// Segundos entre golpes de cerca (la patada de Naranjoso y la mordida del Mímico).
const MELEE_COOLDOWN: f32 = 1.5;
/// Segundos que se agranda y tiembla antes de patear: lo que da tiempo a esquivar.
const KICK_WINDUP: f32 = 0.35;
/// Rodar: se usa a media distancia, con aviso, y empuja.
const ROLL_MIN_DISTANCE: f32 = 110.;
const ROLL_MAX_DISTANCE: f32 = 280.;
const ROLL_TELEGRAPH: f32 = 0.6;
const ROLL_SECS: f32 = 1.0;
const ROLL_SPEED: f32 = 340.;
const ROLL_COOLDOWN: f32 = 3.;
/// Cuartos de corazón que quita el golpe de la rodada.
const ROLL_DAMAGE: u8 = 1;
/// Empujón de la rodada: hacia adelante y un poco hacia arriba.
const ROLL_KNOCK: Vec2 = Vec2::new(420., 260.);
/// Margen de la patada más allá de los cuerpos, en píxeles.
const KICK_REACH: f32 = 10.;
/// Cuánto más empuja el agua a Naranjoso que al jugador: es liviana y flota ([D-177]). Con 2 se
/// queda con poco más de la mitad del cuerpo sumergido: los ojos sobre el agua, como si nadara.
///
/// [D-177]: ../../../docs/07-audit/decision-log.md#d-177
const NARANJOSO_WATER_LIFT: f32 = 2.;
/// Segundos de aire de Naranjoso con la cabeza tapada: un poco menos que el jugador (8). `PROPUESTA`.
const NARANJOSO_AIR_SECS: f32 = 6.;
/// Quieta, cambia de lado o mira alrededor cada tanto: entre estos dos tiempos, al azar.
const IDLE_LOOK_SECS: (f32, f32) = (1.5, 4.5);
/// El primer cambio de lado, para que no empiece quieta mirando a un lado ([D-176]).
///
/// [D-176]: ../../../docs/07-audit/decision-log.md#d-176
const IDLE_FIRST_SECS: f32 = 1.;
/// Lo que dura el dibujo de frenar al terminar una rodada (3 cuadros). Solo se ve: no cambia lo que
/// hace.
const ROLL_STOP_SECS: f32 = 0.25;
/// Cada cuántos segundos parpadea quieto y sin ver a nadie, y lo que dura el parpadeo (2 cuadros).
const BLINK_PERIOD_SECS: f32 = 3.2;
const BLINK_SECS: f32 = 0.3;
/// Salto corto con el que sale de un charco o salva un escalón cuando algo la frena.
const HOP_FACTOR: f32 = 0.75;
/// Cuánto frenada contra algo antes de rendirse y perder el interés, en segundos.
const STUCK_GIVE_UP: f32 = 1.2;
/// Cuántos saltos seguidos contra el mismo obstáculo, sin avanzar, antes de decidir que no llega.
const MAX_HOPS: u8 = 3;
/// A esta distancia nota a quien tiene al lado aunque esté detrás o fuera del cono de visión
/// (por ejemplo, si el jugador le salta por encima y queda a su espalda). `PROPUESTA`.
const NOTICE_RANGE: f32 = 100.;
/// En el rato en que busca, cada cuántos segundos mira para el otro lado.
const LOOK_AROUND_SECS: f32 = 0.7;

const MIMIC_HALF: Vec2 = Vec2::new(36., 24.);
const MIMIC_HEARTS: u8 = 3;
pub const MIMIC_HOME: f32 = 160.;
/// Cuartos de corazón de la mordida del Mímico.
const MIMIC_BITE: u8 = 3;
/// Margen para tocar a un Mímico ya despierto.
const MIMIC_TOUCH: f32 = 8.;
/// Distancia desde la que se puede intentar abrirlo con `E`.
const MIMIC_OPEN_REACH: f32 = 24.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mood {
    /// Quieta y tierna.
    Idle,
    /// Te vio: se detiene e inclina la cabeza.
    Alert(f32),
    /// Te persigue hasta donde te vio por última vez.
    Chase,
    /// Te perdió: espera en el último punto y vuelve.
    Lost(f32),
    /// Vuelve a su lugar.
    Return,
    /// Se agranda y tiembla antes de patear.
    Kick(f32),
    /// Se encoge y tiembla antes de rodar.
    Telegraph(f32),
    /// Rueda hacia donde miraba y empuja a quien toque.
    Roll(f32),
}

#[derive(Component, Debug)]
pub struct Naranjoso {
    pub mood: Mood,
    home: f32,
    last_seen: f32,
    kick_cooldown: f32,
    roll_cooldown: f32,
    /// Cuánto le queda al dibujo de frenar, tras una rodada.
    braking: f32,
    /// Cuánto falta para que cambie de lado o mire alrededor, quieta.
    idle_left: f32,
    /// Semilla del azar de su idle: cada una tiene la suya y es la misma en cada partida.
    seed: u32,
}

/// Lo que queda un instante de un enemigo eliminado, hasta que tenga su dibujo de muerte:
/// Naranjoso, su dibujo «Squished»; los demás, el suyo aplastado
/// ([D-189](../../../docs/07-audit/decision-log.md#d-189)). El humo violeta oscuro es del Esqueleto
/// embrujado ([D-190](../../../docs/07-audit/decision-log.md#d-190)). Lleva los segundos que le quedan
/// y cuántos cuadros alternar (1 si es fijo).
#[derive(Component, Debug)]
pub(crate) struct Corpse(f32, u32);

/// Cuánto dura.
const CORPSE_SECS: f32 = 0.5;
/// Cuántos cuadros por segundo alterna el dibujo de Naranjoso aplastado.
const CORPSE_FPS: f32 = 6.;

/// Un enemigo que se queda sin vida se elimina y la sala lo trae de vuelta al reiniciarse
/// ([D-189](../../../docs/07-audit/decision-log.md#d-189)). Antes no morían: quedaban en pie con 0 de
/// vida.
#[allow(clippy::type_complexity)]
fn enemies_die(
    mut commands: Commands,
    sheets: Option<Res<NaranjosoSheets>>,
    mut died: MessageReader<codex_core::Died>,
    enemies: Query<(&Transform, &Body, &Sprite, Option<&Anchor>, Has<Naranjoso>)>,
) {
    for d in died.read() {
        let Ok((transform, body, sprite, anchor, is_naranjoso)) = enemies.get(d.entity) else {
            continue;
        };
        commands.entity(d.entity).despawn();
        if let (true, Some(sheets)) = (is_naranjoso, sheets.as_ref()) {
            // Su propio dibujo de aplastado, con los pies donde estaban.
            let mut corpse = commands.spawn((
                Corpse(CORPSE_SECS, sheets.squished.frames),
                Sprite {
                    image: sheets.squished.image.clone(),
                    texture_atlas: Some(TextureAtlas {
                        layout: sheets.squished.layout.clone(),
                        index: 0,
                    }),
                    flip_x: sprite.flip_x,
                    custom_size: sprite.custom_size,
                    ..default()
                },
                Transform::from_translation(transform.translation.truncate().extend(3.)),
            ));
            if let Some(anchor) = anchor {
                corpse.insert(*anchor);
            }
        } else {
            // Su dibujo, aplastado contra el piso.
            commands.spawn((
                Corpse(CORPSE_SECS, 1),
                sprite.clone(),
                Transform {
                    translation: Vec3::new(
                        transform.translation.x,
                        transform.translation.y - body.half.y * 0.6,
                        3.,
                    ),
                    scale: Vec3::new(1.15, 0.4, 1.),
                    ..default()
                },
            ));
        }
    }
}

/// Lo que queda se apaga solo, alternando sus cuadros.
fn fade_corpses(
    time: Res<Time>,
    mut commands: Commands,
    mut corpses: Query<(Entity, &mut Corpse, &mut Sprite)>,
) {
    for (entity, mut corpse, mut sprite) in &mut corpses {
        corpse.0 -= time.delta_secs();
        if corpse.0 <= 0. {
            commands.entity(entity).despawn();
        } else if corpse.1 > 1
            && let Some(atlas) = sprite.texture_atlas.as_mut()
        {
            atlas.index = ((CORPSE_SECS - corpse.0) * CORPSE_FPS) as usize % corpse.1 as usize;
        }
    }
}

/// Caja de Naranjoso. No es un `Collider` a propósito: ese marca un cuerpo que la simulación toma
/// por pared y desplaza el agua y la arena. Naranjoso camina por el material, no lo aparta.
#[derive(Component, Debug, Clone, Copy)]
pub struct Body {
    pub half: Vec2,
}

#[derive(Component, Debug, Default)]
pub struct Mimic {
    /// Ya mordió: dejó de parecer un cofre.
    pub revealed: bool,
    bite_cooldown: f32,
}

/// Una tira de cuadros de Naranjoso.
#[derive(Clone)]
pub(crate) struct Clip {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub frames: u32,
}

/// Arma una tira de `frames` cuadros de `frame` × `frame` px a partir de un PNG.
pub(crate) fn make_clip(
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
    bytes: &[u8],
    frame: u32,
    frames: u32,
) -> Clip {
    Clip {
        image: images.add(
            Image::from_buffer(
                bytes,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::nearest(),
                RenderAssetUsages::default(),
            )
            .expect("PNG inválido"),
        ),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(frame),
            frames,
            1,
            None,
            None,
        )),
        frames,
    }
}

/// Las tiras de cuadros de Naranjoso: "Sprite Pack 6" de GrafxKid, CC0 (`assets/naranjoso/`). Cada
/// cuadro mide 32 × 32 px, ampliado ×3 como el resto de la escena.
#[derive(Resource)]
struct NaranjosoSheets {
    idle: Clip,
    walking: Clip,
    rolling: Clip,
    roll_start: Clip,
    /// Frenar al terminar la rodada (3 cuadros).
    roll_stop: Clip,
    /// Parpadeo, quieto y sin ver a nadie (2 cuadros).
    blink: Clip,
    kick: Clip,
    standing: Clip,
    jumping: Clip,
    falling: Clip,
    /// Aplastado, al eliminarlo (2 cuadros).
    squished: Clip,
    /// De costado, al recibir una patada (1 cuadro).
    smacked: Clip,
}

/// Tamaño de un cuadro del dibujo en píxeles del mundo (32 × 32 nativos, ×3).
const NARANJOSO_ART: f32 = 96.;
const NARANJOSO_WALK_FPS: f32 = 10.;
const NARANJOSO_IDLE_FPS: f32 = 5.;
const NARANJOSO_ROLL_FPS: f32 = 16.;

fn load_naranjoso_sheets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut clip = |bytes: &[u8], frames: u32| Clip {
        image: images.add(
            Image::from_buffer(
                bytes,
                ImageType::Extension("png"),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::nearest(),
                RenderAssetUsages::default(),
            )
            .expect("PNG de Naranjoso inválido"),
        ),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(32),
            frames,
            1,
            None,
            None,
        )),
        frames,
    };
    commands.insert_resource(NaranjosoSheets {
        idle: clip(include_bytes!("../assets/naranjoso/idle.png"), 4),
        walking: clip(include_bytes!("../assets/naranjoso/walking.png"), 6),
        rolling: clip(include_bytes!("../assets/naranjoso/rolling.png"), 6),
        roll_start: clip(include_bytes!("../assets/naranjoso/roll_start.png"), 3),
        roll_stop: clip(include_bytes!("../assets/naranjoso/roll_stop.png"), 3),
        blink: clip(include_bytes!("../assets/naranjoso/blink.png"), 2),
        kick: clip(include_bytes!("../assets/naranjoso/kick_attack.png"), 4),
        standing: clip(include_bytes!("../assets/naranjoso/standing.png"), 1),
        jumping: clip(include_bytes!("../assets/naranjoso/jumping.png"), 1),
        falling: clip(include_bytes!("../assets/naranjoso/falling.png"), 2),
        squished: clip(include_bytes!("../assets/naranjoso/squished.png"), 2),
        smacked: clip(include_bytes!("../assets/naranjoso/smacked.png"), 1),
    });
}

/// Le pone el dibujo a Naranjoso con los pies a la altura de su caja de colisión: la caja no
/// cambia (48 × 48), el dibujo puede sobresalir un poco por arriba, como el del jugador.
fn dress_naranjoso(
    mut commands: Commands,
    sheets: Res<NaranjosoSheets>,
    mut enemies: Query<(Entity, &mut Sprite), Added<Naranjoso>>,
) {
    for (entity, mut sprite) in &mut enemies {
        *sprite = Sprite {
            image: sheets.idle.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: sheets.idle.layout.clone(),
                index: 0,
            }),
            custom_size: Some(Vec2::splat(NARANJOSO_ART)),
            ..default()
        };
        commands.entity(entity).insert(Anchor(Vec2::new(
            0.,
            -0.5 + NARANJOSO_HALF.y / NARANJOSO_ART,
        )));
    }
}

pub struct EnemiesPlugin;

impl Plugin for EnemiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Happened>()
            .add_systems(Startup, (load_naranjoso_sheets, spawn_enemies))
            .add_systems(
                Update,
                (
                    dress_naranjoso,
                    (feel_motion, perceive).run_if(resource_equals(Simulation::Running)),
                    (
                        naranjoso_ai,
                        crate::skeleton::skeleton_ai,
                        locomote,
                        // Un empujón (una patada) pisa lo que la locomoción acaba de decidir.
                        crate::locomotion::apply_shove,
                    )
                        .chain()
                        .run_if(resource_equals(Simulation::Running)),
                    enemy_physics.run_if(resource_equals(Simulation::Running)),
                    mimic_bite.run_if(resource_equals(Simulation::Running)),
                    (enemies_die, fade_corpses),
                    show_enemies,
                )
                    .chain(),
            );
    }
}

/// Arma a Naranjoso y al Mímico. Se usa al armar la sala y al reiniciarla.
pub(crate) fn spawn_enemies(mut commands: Commands) {
    spawn_naranjoso(&mut commands);
    spawn_mimic(&mut commands);
}

pub(crate) fn spawn_naranjoso(commands: &mut Commands) {
    commands.spawn((
        RoomObject,
        Naranjoso {
            mood: Mood::Idle,
            home: NARANJOSO_HOME,
            last_seen: NARANJOSO_HOME,
            kick_cooldown: 0.,
            roll_cooldown: 0.,
            braking: 0.,
            idle_left: IDLE_FIRST_SECS,
            seed: 0x9E37_79B9,
        },
        // Cómo percibe, qué quiere hacer y qué puede hacer (D-179).
        (
            Facing(-1.),
            NARANJOSO_SENSES,
            NARANJOSO_ATTACKS,
            // Flota con los ojos sobre el agua y respira: sin aire, se asfixia como el jugador.
            BodyProfile {
                water_lift: NARANJOSO_WATER_LIFT,
            },
            Air::with_secs(NARANJOSO_AIR_SECS),
            Perceived::default(),
            Intent::default(),
            Motion::default(),
            // Salta, no trepa: no tiene manos ([D-175](../../../docs/07-audit/decision-log.md#d-175)).
            Locomotion {
                hop_speed: Some(JUMP_SPEED * HOP_FACTOR),
                max_hops: MAX_HOPS,
                dig: Some(crate::locomotion::ENEMY_DIG),
            },
        ),
        Velocity::default(),
        Grounded::default(),
        Footing::default(),
        Health::hearts(NARANJOSO_HEARTS),
        Inspectable {
            id: "NARANJOSO_01".into(),
            material: "Orgánico",
            hardness: 5,
        },
        // Amable por fuera, comportamiento patear por dentro (bestiary, D-132 y D-199).
        HtmlSource(r#"<div id="NARANJOSO_01" class="friendly" data-behavior="kick"></div>"#.into()),
        // El dibujo se pone en `dress_naranjoso`; hasta entonces, un cuadro liso.
        Sprite::from_color(NARANJOSO_COLOR, NARANJOSO_HALF * 2.),
        Transform::from_xyz(NARANJOSO_HOME, FLOOR_TOP + NARANJOSO_HALF.y, 1.),
        Body {
            half: NARANJOSO_HALF,
        },
    ));
}

fn spawn_mimic(commands: &mut Commands) {
    commands.spawn((
        RoomObject,
        Mimic::default(),
        MIMIC_ATTACKS,
        Health::hearts(MIMIC_HEARTS),
        Inspectable {
            id: "CHEST_02".into(),
            material: "Madera",
            hardness: 20,
        },
        // El Scanner muestra `class="chest"`, pero el tipo real es otro (slice, sala del cofre).
        HtmlSource(r#"<div id="CHEST_02" class="chest" data-type="mimic"></div>"#.into()),
        Sprite::from_color(Color::srgb(0.55, 0.36, 0.2), MIMIC_HALF * 2.),
        Transform::from_xyz(MIMIC_HOME, FLOOR_TOP + MIMIC_HALF.y, 1.),
        Solid,
        Collider { half: MIMIC_HALF },
    ));
}

/// Si dos cajas se tocan, con un margen.
pub(crate) fn touching(a: Vec2, ah: Vec2, b: Vec2, bh: Vec2, margin: f32) -> bool {
    (a.x - b.x).abs() < ah.x + bh.x + margin && (a.y - b.y).abs() < ah.y + bh.y + margin
}

#[allow(clippy::type_complexity)]
fn naranjoso_ai(
    time: Res<Time>,
    mut damage: MessageWriter<Damage>,
    mut knock: MessageWriter<Knock>,
    mut happened: MessageWriter<Happened>,
    player: Query<(Entity, &Transform, &Collider, Has<Dead>, Has<Grace>), With<Player>>,
    mut enemies: Query<
        (
            &mut Naranjoso,
            &Perceived,
            &Transform,
            &mut Facing,
            &mut Intent,
            &mut Motion,
            &Attacks,
            &Body,
        ),
        Without<Player>,
    >,
) {
    let Ok((player_entity, player_at, player_box, dead, graced)) = player.single() else {
        return;
    };
    let dt = time.delta_secs();
    let target = player_at.translation.truncate();
    for (mut n, perceived, transform, mut facing, mut intent, mut motion, attacks, body) in
        &mut enemies
    {
        let at = transform.translation.truncate();
        // Chocó con algo (una caja, una pared de arena más alta que un escalón): lo midió la
        // locomoción antes de decidir.
        let stalled = motion.stalled;
        if motion.gave_up {
            // Saltó varias veces sin avanzar y decidió que no llega: deja de perseguir o, si volvía
            // a casa, se queda donde está y ese pasa a ser su puesto.
            motion.gave_up = false;
            match n.mood {
                Mood::Chase => n.mood = Mood::Lost(GIVE_UP_SECS),
                Mood::Return => {
                    n.home = at.x;
                    n.mood = Mood::Idle;
                }
                _ => {}
            }
        }
        n.kick_cooldown = (n.kick_cooldown - dt).max(0.);
        n.roll_cooldown = (n.roll_cooldown - dt).max(0.);
        n.braking = (n.braking - dt).max(0.);
        // Quien tiene pegado lo nota aunque le haya saltado por encima y quede a su espalda.
        let notices = perceived.near && matches!(n.mood, Mood::Chase | Mood::Lost(_));
        let spots = perceived.sees || notices;
        if spots {
            n.last_seen = target.x;
        }
        let (strike, charge) = (attacks.strike, attacks.charge);
        let reach = !dead
            && strike.is_some_and(|k| touching(at, body.half, target, player_box.half, k.reach));
        let mut goal = None;
        let mut speed = 0.;
        match n.mood {
            Mood::Idle | Mood::Return => {
                if spots {
                    facing.0 = (target.x - at.x).signum();
                    n.mood = Mood::Alert(ALERT_SECS);
                    happened.write(Happened::NaranjosoSpotted);
                } else if n.mood == Mood::Return {
                    if (at.x - n.home).abs() < 2. {
                        n.mood = Mood::Idle;
                    } else {
                        goal = Some(n.home);
                        speed = RETURN_SPEED;
                    }
                } else {
                    // Quieta con vida: cada tanto mira para el otro lado.
                    n.idle_left -= dt;
                    if n.idle_left <= 0. {
                        n.seed = n.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        let roll = (n.seed >> 8) as f32 / (1u32 << 24) as f32;
                        if roll > 0.25 {
                            facing.0 = -facing.0;
                        }
                        n.idle_left =
                            IDLE_LOOK_SECS.0 + roll * (IDLE_LOOK_SECS.1 - IDLE_LOOK_SECS.0);
                    }
                }
            }
            Mood::Alert(left) => {
                facing.0 = (target.x - at.x).signum();
                n.mood = if left - dt <= 0. {
                    Mood::Chase
                } else {
                    Mood::Alert(left - dt)
                };
            }
            Mood::Chase => {
                let gap = (target.x - at.x).abs();
                let ready_strike = strike.filter(|_| reach && n.kick_cooldown <= 0.);
                let ready_charge = charge.filter(|c| {
                    spots
                        && n.roll_cooldown <= 0.
                        && (c.min_distance..=c.max_distance).contains(&gap)
                });
                if let Some(k) = ready_strike {
                    n.mood = Mood::Kick(k.windup);
                } else if let Some(c) = ready_charge {
                    facing.0 = (target.x - at.x).signum();
                    n.mood = Mood::Telegraph(c.windup);
                } else if (at.x - n.last_seen).abs() < 4. && !spots {
                    n.mood = Mood::Lost(GIVE_UP_SECS);
                } else {
                    goal = Some(n.last_seen);
                    speed = CHASE_SPEED;
                }
            }
            Mood::Kick(left) => {
                if left - dt > 0. {
                    n.mood = Mood::Kick(left - dt);
                } else {
                    // Si el jugador se corrió en el aviso, pega al aire.
                    n.mood = Mood::Chase;
                    if let Some(k) = strike {
                        n.kick_cooldown = k.cooldown;
                        if reach {
                            hit(&mut damage, &mut knock, player_entity, k.quarters, None);
                            if !graced {
                                happened.write(Happened::NaranjosoKicked);
                            }
                        }
                    }
                }
            }
            Mood::Telegraph(left) => {
                n.mood = match charge {
                    _ if left - dt > 0. => Mood::Telegraph(left - dt),
                    Some(c) => Mood::Roll(c.secs),
                    None => Mood::Chase,
                };
            }
            Mood::Roll(left) => {
                if let Some(c) = charge {
                    let next = Vec2::new(at.x + facing.0 * c.speed * dt, at.y);
                    if stalled {
                        // Chocó con algo (una caja, una pared de arena): termina la rodada.
                        n.roll_cooldown = c.cooldown;
                        n.braking = ROLL_STOP_SECS;
                        n.mood = Mood::Chase;
                    } else {
                        intent.drive = Some(facing.0 * c.speed);
                        if !dead && touching(next, body.half, target, player_box.half, 0.) {
                            n.roll_cooldown = c.cooldown;
                            n.braking = ROLL_STOP_SECS;
                            n.mood = Mood::Chase;
                            let push = Some((c.knock, facing.0));
                            hit(&mut damage, &mut knock, player_entity, c.quarters, push);
                        } else if left - dt <= 0. {
                            n.roll_cooldown = c.cooldown;
                            n.braking = ROLL_STOP_SECS;
                            n.mood = Mood::Chase;
                        } else {
                            n.mood = Mood::Roll(left - dt);
                        }
                    }
                } else {
                    n.mood = Mood::Chase;
                }
            }
            Mood::Lost(left) => {
                if spots {
                    n.mood = Mood::Chase;
                } else if left - dt <= 0. {
                    n.mood = Mood::Return;
                } else {
                    // Busca: mira para un lado y para el otro antes de volver a su puesto.
                    if (left / LOOK_AROUND_SECS) as i32 != ((left - dt) / LOOK_AROUND_SECS) as i32 {
                        facing.0 = -facing.0;
                    }
                    n.mood = Mood::Lost(left - dt);
                }
            }
        }
        if let Some(x) = goal {
            intent.walk = Some(Walk { x, speed });
            if stalled && motion.stuck > STUCK_GIVE_UP && n.mood == Mood::Chase {
                // Un obstáculo que no puede pasar: pierde el interés.
                n.mood = Mood::Lost(GIVE_UP_SECS);
            }
        }
        // Si el jugador está más abajo, bajo el agua, nada hacia abajo (D-177).
        if !dead && matches!(n.mood, Mood::Chase | Mood::Lost(_)) {
            intent.dive_to = Some(target.y);
        }
    }
}

/// Mueve a los enemigos con cuerpo (Naranjoso, el Esqueleto) con el mismo contacto que el jugador: cae, flota en el agua, pisa la arena y se
/// frena contra las cajas ([D-175](../../../docs/07-audit/decision-log.md#d-175)). No choca con el
/// Mímico ni con otros enemigos.
#[allow(clippy::type_complexity)]
pub(crate) fn enemy_physics(
    time: Res<Time>,
    grid: Option<Res<SimGrid>>,
    solids: Query<
        (&Transform, &Collider),
        (
            With<Solid>,
            Without<Player>,
            Without<Naranjoso>,
            Without<Mimic>,
        ),
    >,
    mut enemies: Query<
        (
            &mut Transform,
            &mut Velocity,
            &mut Footing,
            &mut Grounded,
            &Body,
            &BodyProfile,
        ),
        (Without<Player>, Without<Solid>),
    >,
) {
    let solids: Vec<(Vec2, Vec2)> = solids
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.half))
        .collect();
    let dt = time.delta_secs().min(MAX_STEP);
    for (mut transform, mut velocity, mut footing, mut grounded, body, profile) in &mut enemies {
        let mut moving = movement::Body {
            pos: transform.translation.truncate(),
            vel: velocity.0,
            half: body.half,
        };
        step_in_world(
            &mut moving,
            &mut footing,
            &mut grounded.0,
            &solids,
            grid.as_deref().map(|g| &g.0),
            dt,
            profile.water_lift,
        );
        transform.translation.x = moving.pos.x;
        transform.translation.y = moving.pos.y;
        velocity.0 = moving.vel;
    }
}

/// El Mímico muerde cuando lo quieren abrir (`E` cerca de él): 3 cuartos. Ya despierto, también
/// muerde a quien lo toque. Tocarlo dormido no hace nada: es un cofre.
#[allow(clippy::type_complexity)]
fn mimic_bite(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut damage: MessageWriter<Damage>,
    mut knock: MessageWriter<Knock>,
    mut happened: MessageWriter<Happened>,
    player: Query<(Entity, &Transform, &Collider, Has<Dead>, Has<Grace>), With<Player>>,
    mut mimics: Query<(&mut Mimic, &Transform, &Collider, &Attacks), Without<Player>>,
) {
    let Ok((entity, player_at, player_box, dead, graced)) = player.single() else {
        return;
    };
    let opening = keys.just_pressed(KeyCode::KeyE);
    for (mut mimic, transform, body, attacks) in &mut mimics {
        let Some(bite) = attacks.strike else {
            continue;
        };
        mimic.bite_cooldown = (mimic.bite_cooldown - time.delta_secs()).max(0.);
        let margin = if mimic.revealed {
            bite.reach
        } else {
            MIMIC_OPEN_REACH
        };
        let near = touching(
            transform.translation.truncate(),
            body.half,
            player_at.translation.truncate(),
            player_box.half,
            margin,
        );
        let wants = if mimic.revealed { true } else { opening };
        if !dead && near && wants && mimic.bite_cooldown <= 0. {
            mimic.revealed = true;
            mimic.bite_cooldown = bite.cooldown;
            hit(&mut damage, &mut knock, entity, bite.quarters, None);
            if !graced {
                happened.write(Happened::MimicBit);
            }
        }
    }
}

/// En qué punto del ciclo de parpadeo va `entity` en el segundo `t`, de 0 a [`BLINK_PERIOD_SECS`].
/// El parpadeo ocurre mientras vale menos de [`BLINK_SECS`]. Cada cuerpo tiene un desfase propio.
fn blink_at(t: f32, entity: Entity) -> f32 {
    (t + entity.index() as f32 * 1.37) % BLINK_PERIOD_SECS
}

/// Elige el cuadro de Naranjoso según lo que hace, la hace mirar hacia donde va y pone el Mímico
/// rojizo al morder.
#[allow(clippy::type_complexity)]
fn show_enemies(
    time: Res<Time>,
    sheets: Res<NaranjosoSheets>,
    mut naranjosos: Query<
        (
            Entity,
            &Naranjoso,
            &Facing,
            &Attacks,
            &Velocity,
            &Grounded,
            &Footing,
            &mut Transform,
            &mut Sprite,
            Has<crate::locomotion::Shoved>,
        ),
        Without<Mimic>,
    >,
    mut mimics: Query<(&Mimic, &mut Sprite), Without<Naranjoso>>,
) {
    let t = time.elapsed_secs();
    for (
        entity,
        n,
        facing,
        attacks,
        velocity,
        grounded,
        footing,
        mut transform,
        mut sprite,
        shoved,
    ) in &mut naranjosos
    {
        let shake = (t * 60.).sin();
        // El cuadro de una animación que dura lo que dura el aviso: de 0 al último.
        let progress = |left: f32, total: f32, clip: &Clip| {
            (((1. - left / total).clamp(0., 1.) * clip.frames as f32) as u32).min(clip.frames - 1)
        };
        let looping = |clip: &Clip, fps: f32| (t * fps) as u32 % clip.frames;
        let in_water = footing.water > 0.2;
        let (clip, index, rotation, color) = match n.mood {
            // Recién pateado y saliendo despedido: de costado.
            _ if shoved && !matches!(n.mood, Mood::Roll(_)) => {
                (&sheets.smacked, 0, 0., Color::WHITE)
            }
            Mood::Alert(_) => (&sheets.standing, 0, -0.2 * facing.0, Color::WHITE),
            // Se agacha y tiembla: va a patear.
            Mood::Kick(left) => (
                &sheets.kick,
                progress(
                    left,
                    attacks.strike.map_or(KICK_WINDUP, |k| k.windup),
                    &sheets.kick,
                ),
                0.04 * shake,
                Color::srgb(1., 0.85, 0.8),
            ),
            // Se encoge y vibra: va a rodar.
            Mood::Telegraph(left) => (
                &sheets.roll_start,
                progress(
                    left,
                    attacks.charge.map_or(ROLL_TELEGRAPH, |c| c.windup),
                    &sheets.roll_start,
                ),
                0.06 * shake,
                Color::srgb(1., 0.8, 0.7),
            ),
            Mood::Roll(_) => (
                &sheets.rolling,
                looping(&sheets.rolling, NARANJOSO_ROLL_FPS),
                0.,
                Color::WHITE,
            ),
            // Acaba de terminar de rodar: frena.
            _ if n.braking > 0. && grounded.0 => (
                &sheets.roll_stop,
                progress(n.braking, ROLL_STOP_SECS, &sheets.roll_stop),
                0.,
                Color::WHITE,
            ),
            _ if !grounded.0 && !in_water && velocity.0.y > 1. => {
                (&sheets.jumping, 0, 0., Color::WHITE)
            }
            _ if !grounded.0 && !in_water => (
                &sheets.falling,
                looping(&sheets.falling, NARANJOSO_IDLE_FPS),
                0.,
                Color::WHITE,
            ),
            _ if velocity.0.x.abs() > 1. => (
                &sheets.walking,
                looping(&sheets.walking, NARANJOSO_WALK_FPS),
                0.,
                Color::WHITE,
            ),
            // Quieta y sin ver a nadie, cada tanto parpadea. Cada una con su propio ritmo.
            Mood::Idle if blink_at(t, entity) < BLINK_SECS => (
                &sheets.blink,
                ((blink_at(t, entity) / BLINK_SECS * sheets.blink.frames as f32) as u32)
                    .min(sheets.blink.frames - 1),
                0.,
                Color::WHITE,
            ),
            _ => (
                &sheets.idle,
                looping(&sheets.idle, NARANJOSO_IDLE_FPS),
                0.,
                Color::WHITE,
            ),
        };
        transform.rotation = Quat::from_rotation_z(rotation);
        if sprite.image != clip.image {
            sprite.image = clip.image.clone();
        }
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            if atlas.layout != clip.layout {
                atlas.layout = clip.layout.clone();
            }
            atlas.index = index as usize;
        }
        // El dibujo mira hacia la derecha.
        sprite.flip_x = facing.0 < 0.;
        if sprite.color != color {
            sprite.color = color;
        }
    }
    for (mimic, mut sprite) in &mut mimics {
        let color = if mimic.revealed {
            Color::srgb(0.75, 0.22, 0.2)
        } else {
            Color::srgb(0.55, 0.36, 0.2)
        };
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{Knockback, SimViewPlugin, Velocity, WorldPlugin};
    use bevy::time::TimeUpdateStrategy;
    use codex_core::{Grace, Happened, Health};
    use codex_sim::Cell;
    use std::time::Duration;

    pub(crate) fn app() -> (App, Entity) {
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
        // Sala sin materiales: no hay nada que tape ni queme.
        let (w, h) = {
            let g = &app.world().resource::<SimGrid>().0;
            (g.width(), g.height())
        };
        app.world_mut()
            .resource_mut::<SimGrid>()
            .0
            .fill_rect(0, 0, w, h * 366 / 540, Cell::Empty);
        let player = {
            let world = app.world_mut();
            world
                .query_filtered::<Entity, With<Player>>()
                .single(world)
                .unwrap()
        };
        (app, player)
    }

    pub(crate) fn run(app: &mut App, frames: usize) {
        for _ in 0..frames {
            app.update();
        }
    }

    pub(crate) fn put_player(app: &mut App, e: Entity, x: f32) {
        app.world_mut()
            .get_mut::<Transform>(e)
            .unwrap()
            .translation
            .x = x;
    }

    fn quarters(app: &App, e: Entity) -> u8 {
        app.world().get::<Health>(e).unwrap().quarters
    }

    fn mood(app: &mut App) -> Mood {
        let world = app.world_mut();
        world.query::<&Naranjoso>().single(world).unwrap().mood
    }

    fn naranjoso_x(app: &mut App) -> f32 {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<Naranjoso>>()
            .single(world)
            .unwrap()
            .translation
            .x
    }

    #[derive(Resource, Default)]
    struct Told(Vec<Happened>);

    fn tell(mut happened: MessageReader<Happened>, mut told: ResMut<Told>) {
        told.0.extend(happened.read().cloned());
    }

    fn listening() -> (App, Entity) {
        let (mut app, e) = app();
        app.init_resource::<Told>().add_systems(Last, tell);
        (app, e)
    }

    fn told(app: &App) -> &[Happened] {
        &app.world().resource::<Told>().0
    }

    fn count(app: &App, what: Happened) -> usize {
        told(app).iter().filter(|h| **h == what).count()
    }

    fn set_mood(app: &mut App, mood: Mood) {
        let world = app.world_mut();
        world
            .query::<&mut Naranjoso>()
            .single_mut(world)
            .unwrap()
            .mood = mood;
    }

    fn tap_space(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::Space);
        keys.clear();
    }

    #[test]
    fn a_jump_from_the_ground_is_reported() {
        let (mut app, _) = listening();
        remove_naranjoso(&mut app);
        run(&mut app, 30);
        tap_space(&mut app);
        assert_eq!(told(&app), [Happened::PlayerJumped]);
    }

    #[test]
    fn a_stroke_in_water_is_not_a_jump() {
        let (mut app, e) = listening();
        remove_naranjoso(&mut app);
        run(&mut app, 30);
        app.world_mut().get_mut::<crate::Footing>(e).unwrap().water = 1.;
        tap_space(&mut app);
        assert_eq!(told(&app), []);
    }

    #[test]
    fn naranjoso_reports_when_she_spots_the_player() {
        let (mut app, e) = listening();
        put_player(&mut app, e, 235.);
        run(&mut app, 3);
        assert_eq!(told(&app), [Happened::NaranjosoSpotted]);
    }

    #[test]
    fn a_landed_kick_is_reported() {
        let (mut app, e) = listening();
        put_player(&mut app, e, 235.);
        for _ in 0..80 {
            app.update();
            if quarters(&app, e) < 12 {
                break;
            }
        }
        run(&mut app, 1);
        assert_eq!(count(&app, Happened::NaranjosoKicked), 1);
    }

    #[test]
    fn a_missed_kick_is_not_reported() {
        let (mut app, e) = listening();
        put_player(&mut app, e, 235.);
        for _ in 0..80 {
            app.update();
            if matches!(mood(&mut app), Mood::Kick(_)) {
                break;
            }
        }
        assert!(matches!(mood(&mut app), Mood::Kick(_)));
        put_player(&mut app, e, -300.);
        run(&mut app, 20);
        assert_eq!(count(&app, Happened::NaranjosoKicked), 0);
    }

    #[test]
    fn a_roll_that_hits_is_not_a_kick() {
        let (mut app, e) = listening();
        put_player(&mut app, e, NARANJOSO_HOME - 45.);
        set_mood(&mut app, Mood::Roll(1.));
        run(&mut app, 2);
        assert!(quarters(&app, e) < 12, "la rodada pegó");
        assert_eq!(count(&app, Happened::NaranjosoKicked), 0);
    }

    #[test]
    fn a_bite_that_hurts_is_reported() {
        let (mut app, e) = listening();
        remove_naranjoso(&mut app);
        put_player(&mut app, e, beside_the_mimic());
        run(&mut app, 2);
        press_e(&mut app);
        assert_eq!(count(&app, Happened::MimicBit), 1);
    }

    #[test]
    fn a_bite_during_grace_is_not_reported() {
        let (mut app, e) = listening();
        remove_naranjoso(&mut app);
        put_player(&mut app, e, beside_the_mimic());
        run(&mut app, 2);
        app.world_mut().entity_mut(e).insert(Grace(5.));
        press_e(&mut app);
        assert_eq!(count(&app, Happened::MimicBit), 0);
    }

    #[test]
    fn naranjoso_stays_quiet_if_it_does_not_see_the_player() {
        let (mut app, _) = app();
        run(&mut app, 40);
        assert_eq!(mood(&mut app), Mood::Idle);
        // Vuelve a su lugar, a un paso de distancia como mucho.
        assert!((naranjoso_x(&mut app) - NARANJOSO_HOME).abs() < 2.);
    }

    #[test]
    fn naranjoso_stops_and_tilts_its_head_then_chases_and_kicks_half_a_heart() {
        let (mut app, e) = app();
        put_player(&mut app, e, 235.);
        run(&mut app, 3);
        assert!(
            matches!(mood(&mut app), Mood::Alert(_)),
            "{:?}",
            mood(&mut app)
        );
        let still = naranjoso_x(&mut app);
        run(&mut app, 2);
        assert_eq!(
            naranjoso_x(&mut app),
            still,
            "quieta mientras inclina la cabeza"
        );
        run(&mut app, 60); // 3 s
        assert!(naranjoso_x(&mut app) < NARANJOSO_HOME - 20., "se acercó");
        assert!(quarters(&app, e) <= 10, "pateó: {}", quarters(&app, e));
    }

    #[test]
    fn a_kick_does_not_repeat_during_the_grace_period() {
        let (mut app, e) = app();
        put_player(&mut app, e, 235.);
        run(&mut app, 80);
        let hurt = 12 - quarters(&app, e);
        assert!(
            hurt.is_multiple_of(2) && hurt >= 2,
            "de a medio corazón: {hurt}"
        );
        assert!(hurt <= 4, "no pateó de más en 4 s: {hurt}");
    }

    #[test]
    fn naranjoso_gives_up_and_returns_home_after_losing_the_player() {
        let (mut app, e) = app();
        put_player(&mut app, e, 235.);
        run(&mut app, 12);
        // El jugador desaparece detrás del pedestal, lejos de la mirada.
        put_player(&mut app, e, -300.);
        run(&mut app, 250); // 12 s
        assert_eq!(mood(&mut app), Mood::Idle);
        assert!((naranjoso_x(&mut app) - NARANJOSO_HOME).abs() < 2.);
    }

    fn press_e(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::KeyE);
        keys.clear();
    }

    fn mimic_revealed(app: &mut App) -> bool {
        let world = app.world_mut();
        world.query::<&Mimic>().single(world).unwrap().revealed
    }

    fn beside_the_mimic() -> f32 {
        MIMIC_HOME + MIMIC_HALF.x + PLAYER_HALF_X + 4.
    }

    #[test]
    fn touching_a_dormant_mimic_does_nothing_it_is_just_a_chest() {
        let (mut app, e) = app();
        remove_naranjoso(&mut app);
        put_player(&mut app, e, beside_the_mimic());
        run(&mut app, 30);
        assert_eq!(quarters(&app, e), 12);
        assert!(!mimic_revealed(&mut app));
    }

    #[test]
    fn trying_to_open_the_mimic_makes_it_bite_three_quarters() {
        let (mut app, e) = app();
        remove_naranjoso(&mut app);
        put_player(&mut app, e, beside_the_mimic());
        run(&mut app, 2);
        press_e(&mut app);
        run(&mut app, 2);
        assert_eq!(quarters(&app, e), 9);
        assert!(mimic_revealed(&mut app));
    }

    #[test]
    fn pressing_e_far_from_the_mimic_does_nothing() {
        let (mut app, e) = app();
        remove_naranjoso(&mut app);
        put_player(&mut app, e, beside_the_mimic() + 80.);
        run(&mut app, 2);
        press_e(&mut app);
        run(&mut app, 2);
        assert_eq!(quarters(&app, e), 12);
        assert!(!mimic_revealed(&mut app));
    }

    #[test]
    fn an_awake_mimic_keeps_biting_whoever_stays_next_to_it() {
        let (mut app, e) = app();
        remove_naranjoso(&mut app);
        put_player(&mut app, e, beside_the_mimic());
        run(&mut app, 2);
        press_e(&mut app);
        run(&mut app, 45); // pasan 2 s: mordida 1 y otra al terminar el descanso
        assert!(quarters(&app, e) <= 6, "{}", quarters(&app, e));
    }

    fn remove_naranjoso(app: &mut App) {
        let world = app.world_mut();
        let all: Vec<Entity> = world
            .query_filtered::<Entity, With<Naranjoso>>()
            .iter(world)
            .collect();
        for n in all {
            world.despawn(n);
        }
    }

    fn remove_mimic(app: &mut App) {
        let world = app.world_mut();
        let mimics: Vec<Entity> = world
            .query_filtered::<Entity, With<Mimic>>()
            .iter(world)
            .collect();
        for m in mimics {
            world.despawn(m);
        }
    }

    #[test]
    fn at_mid_distance_it_telegraphs_then_rolls_and_pushes_the_player_back() {
        let (mut app, e) = app();
        remove_mimic(&mut app);
        put_player(&mut app, e, 150.);
        let (mut telegraphed, mut rolled, mut pushed, mut at_push) = (false, false, false, 0);
        for _ in 0..80 {
            app.update();
            telegraphed |= matches!(mood(&mut app), Mood::Telegraph(_));
            rolled |= matches!(mood(&mut app), Mood::Roll(_));
            if !pushed && app.world().get::<Knockback>(e).is_some() {
                pushed = true;
                at_push = quarters(&app, e);
            }
        }
        assert!(telegraphed, "avisa antes de rodar");
        assert!(rolled, "rueda");
        assert!(pushed, "empuja al jugador");
        assert_eq!(at_push, 11, "un cuarto por la rodada");
    }

    #[test]
    fn a_pushed_player_cannot_walk_until_the_push_ends() {
        let (mut app, e) = app();
        app.world_mut().write_message(Knock {
            target: e,
            impulse: Vec2::new(-420., 0.),
        });
        run(&mut app, 2);
        assert!(app.world().get::<Knockback>(e).is_some());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyD);
        run(&mut app, 2);
        assert!(
            app.world().get::<Velocity>(e).unwrap().0.x <= 0.,
            "sigue empujado"
        );
        run(&mut app, 10);
        assert!(
            app.world().get::<Knockback>(e).is_none(),
            "se acabó el empujón"
        );
    }

    #[test]
    fn the_kick_warns_first_and_a_player_who_steps_away_is_not_hurt() {
        let (mut app, e) = app();
        put_player(&mut app, e, 235.);
        let mut warned = false;
        for _ in 0..80 {
            app.update();
            if matches!(mood(&mut app), Mood::Kick(_)) {
                warned = true;
                break;
            }
        }
        assert!(warned, "se agranda antes de patear");
        assert_eq!(quarters(&app, e), 12, "todavía no pateó");
        put_player(&mut app, e, -300.);
        run(&mut app, 10);
        assert_eq!(quarters(&app, e), 12, "pateó al aire");
    }

    const PLAYER_HALF_X: f32 = 18.;

    #[test]
    fn a_paused_world_freezes_the_enemies() {
        let (mut app, e) = app();
        put_player(&mut app, e, 235.);
        run(&mut app, 2);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        let before = naranjoso_x(&mut app);
        run(&mut app, 60);
        assert_eq!(naranjoso_x(&mut app), before);
        assert_eq!(quarters(&app, e), 12);
    }

    #[test]
    fn dying_puts_the_enemies_back_where_they_started() {
        let (mut app, e) = app();
        put_player(&mut app, e, 235.);
        app.world_mut().get_mut::<Health>(e).unwrap().quarters = 1;
        run(&mut app, 60); // lo alcanza, patea y muere
        run(&mut app, 40); // fundido y reaparición
        assert_eq!(quarters(&app, e), 12, "reapareció");
        assert_eq!(mood(&mut app), Mood::Idle);
        assert!((naranjoso_x(&mut app) - NARANJOSO_HOME).abs() < 2.);
        let world = app.world_mut();
        assert_eq!(world.query::<&Naranjoso>().iter(world).count(), 1);
        assert_eq!(world.query::<&Mimic>().iter(world).count(), 1);
    }

    fn naranjoso_y(app: &mut App) -> f32 {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<Naranjoso>>()
            .single(world)
            .unwrap()
            .translation
            .y
    }

    fn put_naranjoso(app: &mut App, at: Vec2) {
        let world = app.world_mut();
        let mut q = world.query_filtered::<&mut Transform, With<Naranjoso>>();
        let mut t = q.single_mut(world).unwrap();
        t.translation.x = at.x;
        t.translation.y = at.y;
    }

    /// B4: ya no está pegada a una altura fija, cae hasta el piso.
    #[test]
    fn naranjoso_falls_to_the_floor_when_it_is_in_the_air() {
        let (mut app, _) = app();
        put_naranjoso(&mut app, Vec2::new(NARANJOSO_HOME, FLOOR_TOP + 200.));
        run(&mut app, 60);
        let rest = FLOOR_TOP + NARANJOSO_HALF.y;
        assert!(
            (naranjoso_y(&mut app) - rest).abs() < 1.,
            "y = {}",
            naranjoso_y(&mut app)
        );
    }

    /// Un estanque hondo alrededor de Naranjoso, con piso abajo.
    fn pond_around_naranjoso(app: &mut App) {
        let mut grid = app.world_mut().resource_mut::<SimGrid>();
        let (w, h) = (grid.0.width(), grid.0.height());
        let floor = h * 366 / 540;
        let x0 = w * (480 + NARANJOSO_HOME as usize - 150) / 960;
        grid.0
            .fill_rect(x0, floor.saturating_sub(40), x0 + 100, floor, Cell::Water);
    }

    /// B4: en el agua flota y nada con los ojos sobre la superficie ([D-177]).
    #[test]
    fn naranjoso_floats_in_water_with_its_eyes_above_the_surface() {
        let (mut app, _) = app();
        pond_around_naranjoso(&mut app);
        put_naranjoso(&mut app, Vec2::new(NARANJOSO_HOME, FLOOR_TOP + 30.));
        run(&mut app, 120);
        let rest = FLOOR_TOP + NARANJOSO_HALF.y;
        let y = naranjoso_y(&mut app);
        assert!(y > rest + 4., "no flota: y = {y}");
        // La superficie de verdad (el agua se acomoda sola): la celda de agua más alta de su columna.
        let x = naranjoso_x(&mut app);
        let grid = &app.world().resource::<SimGrid>().0;
        let col = ((x + 480.) / 960. * grid.width() as f32) as usize;
        let cell = 540. / grid.height() as f32;
        let top_row = (0..grid.height())
            .find(|&r| grid.get(col, r) == Cell::Water)
            .expect("no hay agua");
        let surface = 270. - top_row as f32 * cell;
        // Los ojos, a unos 8 px sobre el centro.
        assert!(
            y + 8. > surface,
            "los ojos quedan bajo el agua: y = {y}, superficie = {surface}"
        );
    }

    /// Mantiene a Naranjoso hundida en el estanque, con la cabeza bajo el agua, durante `secs`.
    fn hold_naranjoso_underwater(app: &mut App, secs: f32) {
        for _ in 0..(secs / 0.05) as usize {
            put_naranjoso(app, Vec2::new(NARANJOSO_HOME, FLOOR_TOP + NARANJOSO_HALF.y));
            app.update();
        }
    }

    fn naranjoso_quarters(app: &mut App) -> u8 {
        let world = app.world_mut();
        world
            .query_filtered::<&Health, With<Naranjoso>>()
            .single(world)
            .unwrap()
            .quarters
    }

    /// D-177: el que respira se asfixia de a poco con la cabeza bajo el agua.
    #[test]
    fn naranjoso_loses_life_slowly_when_its_head_stays_underwater() {
        let (mut app, _) = app();
        pond_around_naranjoso(&mut app);
        let full = naranjoso_quarters(&mut app);
        hold_naranjoso_underwater(&mut app, NARANJOSO_AIR_SECS - 2.);
        assert_eq!(naranjoso_quarters(&mut app), full, "todavía le queda aire");
        hold_naranjoso_underwater(&mut app, 5.);
        assert!(naranjoso_quarters(&mut app) < full, "no se asfixió");
    }

    /// Flotando con los ojos sobre el agua respira: no pierde vida por nadar.
    #[test]
    fn a_floating_naranjoso_does_not_suffocate() {
        let (mut app, _) = app();
        pond_around_naranjoso(&mut app);
        let full = naranjoso_quarters(&mut app);
        put_naranjoso(&mut app, Vec2::new(NARANJOSO_HOME, FLOOR_TOP + 30.));
        run(&mut app, 300); // 15 s
        assert_eq!(naranjoso_quarters(&mut app), full);
    }

    /// D-177: si el jugador está más abajo, bajo el agua, Naranjoso se sumerge a buscarlo.
    #[test]
    fn naranjoso_dives_after_a_player_who_is_underwater() {
        let (mut app, e) = app();
        pond_around_naranjoso(&mut app);
        put_naranjoso(&mut app, Vec2::new(NARANJOSO_HOME, FLOOR_TOP + 30.));
        run(&mut app, 100);
        let floating = naranjoso_y(&mut app);
        {
            let world = app.world_mut();
            world.get_mut::<Transform>(e).unwrap().translation =
                Vec3::new(NARANJOSO_HOME, FLOOR_TOP + crate::PLAYER_HALF.y, 1.);
            let mut q = world.query::<&mut Naranjoso>();
            let mut n = q.single_mut(world).unwrap();
            n.mood = Mood::Chase;
            n.last_seen = NARANJOSO_HOME;
        }
        run(&mut app, 20);
        assert!(
            naranjoso_y(&mut app) < floating - 10.,
            "no se sumergió: {} contra {floating}",
            naranjoso_y(&mut app)
        );
    }

    /// D-175: los enemigos no chocan entre sí. Naranjoso rodando atraviesa al Mímico, que ya no la
    /// deja trabada contra él.
    #[test]
    fn rolling_naranjoso_is_not_stopped_by_the_mimic() {
        let (mut app, e) = app();
        {
            let world = app.world_mut();
            let mut q = world.query::<(&Mimic, &mut Transform)>();
            q.single_mut(world).unwrap().1.translation.x = NARANJOSO_HOME - 80.;
        }
        let _ = e;
        put_naranjoso(
            &mut app,
            Vec2::new(NARANJOSO_HOME, FLOOR_TOP + NARANJOSO_HALF.y),
        );
        {
            let world = app.world_mut();
            let mut q = world.query::<(&mut Naranjoso, &mut Facing)>();
            let (mut n, mut facing) = q.single_mut(world).unwrap();
            facing.0 = -1.;
            n.mood = Mood::Roll(1.);
        }
        run(&mut app, 12);
        assert!(
            naranjoso_x(&mut app) < NARANJOSO_HOME - 120.,
            "x = {}",
            naranjoso_x(&mut app)
        );
    }

    /// D-176: no empieza quieta mirando a un lado: cada tanto cambia de lado.
    #[test]
    fn an_idle_naranjoso_looks_around() {
        let (mut app, _) = app();
        let mut faces = std::collections::HashSet::new();
        for _ in 0..400 {
            app.update();
            let world = app.world_mut();
            faces.insert(world.query::<&Facing>().single(world).unwrap().0 as i32);
        }
        assert_eq!(faces.len(), 2, "nunca cambió de lado");
    }

    /// D-177: rodando contra una pared de arena más alta que un escalón, la arena la frena y la
    /// rodada termina.
    #[test]
    fn a_roll_against_a_tall_wall_of_sand_stops_there() {
        let (mut app, _) = app();
        {
            let mut grid = app.world_mut().resource_mut::<SimGrid>();
            let (w, h) = (grid.0.width(), grid.0.height());
            let floor = h * 366 / 540;
            let x = w * (480 + NARANJOSO_HOME as usize - 120) / 960;
            grid.0.fill_rect(x - 6, floor - 20, x, floor, Cell::Sand);
        }
        put_naranjoso(
            &mut app,
            Vec2::new(NARANJOSO_HOME, FLOOR_TOP + NARANJOSO_HALF.y),
        );
        {
            let world = app.world_mut();
            let mut q = world.query::<(&mut Naranjoso, &mut Facing)>();
            let (mut n, mut facing) = q.single_mut(world).unwrap();
            facing.0 = -1.;
            n.mood = Mood::Roll(3.);
        }
        run(&mut app, 30);
        assert!(
            naranjoso_x(&mut app) > NARANJOSO_HOME - 140.,
            "la atravesó: x = {}",
            naranjoso_x(&mut app)
        );
        assert_ne!(mood(&mut app), Mood::Roll(0.));
    }

    /// Naranjoso se dibuja con su sprite (no un cuadro liso) y mira hacia donde va.
    #[test]
    fn naranjoso_is_drawn_with_its_sprite_and_faces_where_it_goes() {
        let (mut app, _) = app();
        run(&mut app, 3);
        let (textured, flipped) = {
            let world = app.world_mut();
            let (facing, sprite) = world.query::<(&Facing, &Sprite)>().single(world).unwrap();
            (
                sprite.texture_atlas.is_some(),
                sprite.flip_x == (facing.0 < 0.),
            )
        };
        assert!(textured, "sigue siendo un cuadro liso");
        assert!(flipped);
        let images = app.world().resource::<Assets<Image>>();
        let sheets = app.world().resource::<NaranjosoSheets>();
        let idle = images.get(&sheets.idle.image).unwrap();
        // La esquina del cuadro es transparente (el blanco del archivo original pasó a alfa 0).
        assert_eq!(idle.get_color_at(0, 0).unwrap().alpha(), 0.);
    }

    /// La hoja y el cuadro con que se dibuja hoy a Naranjoso.
    fn drawn(app: &mut App) -> (Handle<Image>, usize) {
        let world = app.world_mut();
        let sprite = world
            .query_filtered::<&Sprite, With<Naranjoso>>()
            .single(world)
            .unwrap();
        (
            sprite.image.clone(),
            sprite.texture_atlas.as_ref().unwrap().index,
        )
    }

    /// Los cuadros que se ven en `frames` cuadros seguidos, de la hoja `clip`.
    fn frames_seen(
        app: &mut App,
        frames: usize,
        clip: fn(&NaranjosoSheets) -> &Clip,
    ) -> Vec<usize> {
        let mut seen = Vec::new();
        for _ in 0..frames {
            app.update();
            let (image, index) = drawn(app);
            if image == clip(app.world().resource::<NaranjosoSheets>()).image {
                seen.push(index);
            }
        }
        seen
    }

    #[test]
    fn when_a_roll_ends_it_brakes_with_the_stop_frames_and_then_stops_braking() {
        let (mut app, _) = app();
        run(&mut app, 5);
        set_mood(&mut app, Mood::Roll(0.04));
        let seen = frames_seen(&mut app, 8, |s| &s.roll_stop);
        assert!(!seen.is_empty(), "no se vio el dibujo de frenar");
        assert_eq!(seen.first(), Some(&0), "arranca por el primer cuadro");
        assert!(
            seen.windows(2).all(|w| w[0] <= w[1]),
            "los cuadros van en orden: {seen:?}"
        );
        assert!(seen.iter().all(|i| *i < 3), "la hoja tiene 3 cuadros");
        // Pasado el tiempo de frenar, vuelve a lo suyo.
        run(&mut app, 10);
        let (image, _) = drawn(&mut app);
        assert_ne!(
            image,
            app.world().resource::<NaranjosoSheets>().roll_stop.image
        );
    }

    fn braking(app: &mut App) -> f32 {
        let world = app.world_mut();
        world.query::<&Naranjoso>().single(world).unwrap().braking
    }

    #[test]
    fn a_roll_that_hits_the_player_also_ends_braking() {
        let (mut app, e) = listening();
        put_player(&mut app, e, NARANJOSO_HOME - 45.);
        set_mood(&mut app, Mood::Roll(1.));
        run(&mut app, 2);
        assert!(quarters(&app, e) < 12, "la rodada pegó");
        assert!(braking(&mut app) > 0., "y frena");
    }

    #[test]
    fn a_roll_that_runs_into_a_wall_also_ends_braking() {
        let (mut app, _) = app();
        app.world_mut().spawn((
            Solid,
            Collider {
                half: Vec2::new(12., 150.),
            },
            Transform::from_xyz(NARANJOSO_HOME - 90., FLOOR_TOP + 150., 1.),
        ));
        run(&mut app, 5);
        set_mood(&mut app, Mood::Roll(3.));
        let mut braked = false;
        for _ in 0..20 {
            app.update();
            braked |= braking(&mut app) > 0.;
        }
        assert!(braked, "chocó y no frenó");
        assert_ne!(mood(&mut app), Mood::Roll(0.));
    }

    #[test]
    fn it_does_not_brake_if_it_never_rolled() {
        let (mut app, _) = app();
        run(&mut app, 5);
        assert!(frames_seen(&mut app, 30, |s| &s.roll_stop).is_empty());
    }

    #[test]
    fn standing_still_without_seeing_anyone_it_blinks_now_and_then() {
        let (mut app, _) = app();
        run(&mut app, 5);
        // Un ciclo entero y medio de parpadeo (3,2 s cada uno, a 50 ms por cuadro).
        let seen = frames_seen(&mut app, 100, |s| &s.blink);
        assert!(seen.contains(&0) && seen.contains(&1), "parpadeó: {seen:?}");
        assert!(
            seen.len() < 40,
            "parpadea un rato corto, no siempre: {}",
            seen.len()
        );
    }

    #[test]
    fn it_does_not_blink_while_it_is_not_idle() {
        let (mut app, _) = app();
        run(&mut app, 5);
        // Esperando a que se le pase (`Lost`) está quieta, pero no está tranquila.
        set_mood(&mut app, Mood::Lost(100.));
        assert!(frames_seen(&mut app, 100, |s| &s.blink).is_empty());
    }

    /// Visto jugando: frente a un obstáculo que no puede saltar, no sigue saltando para siempre:
    /// decide que no llega y deja de perseguir.
    #[test]
    fn naranjoso_gives_up_after_a_few_hops_at_a_wall_it_cannot_clear() {
        let (mut app, e) = app();
        app.world_mut().spawn((
            Solid,
            Collider {
                half: Vec2::new(12., 150.),
            },
            Transform::from_xyz(240., FLOOR_TOP + 150., 1.),
        ));
        put_player(&mut app, e, -300.);
        {
            let world = app.world_mut();
            let mut q = world.query::<(&mut Naranjoso, &mut Facing)>();
            let (mut n, mut facing) = q.single_mut(world).unwrap();
            n.mood = Mood::Chase;
            n.last_seen = 150.;
            facing.0 = -1.;
        }
        run(&mut app, 40); // 2 s
        assert_ne!(mood(&mut app), Mood::Chase, "sigue queriendo pasar");
    }

    /// Volviendo a su puesto tras un muro que no puede saltar, decide que no llega y se queda donde
    /// está: ese pasa a ser su puesto.
    #[test]
    fn naranjoso_going_home_past_a_wall_it_cannot_clear_settles_where_it_is() {
        let (mut app, e) = app();
        app.world_mut().spawn((
            Solid,
            Collider {
                half: Vec2::new(12., 150.),
            },
            Transform::from_xyz(240., FLOOR_TOP + 150., 1.),
        ));
        put_player(&mut app, e, -300.);
        {
            let world = app.world_mut();
            let mut q = world.query::<(&mut Naranjoso, &mut Facing)>();
            let (mut n, mut facing) = q.single_mut(world).unwrap();
            n.mood = Mood::Return;
            n.home = 150.;
            facing.0 = -1.;
        }
        run(&mut app, 160); // 8 s
        let world = app.world_mut();
        let n = world.query::<&Naranjoso>().single(world).unwrap();
        assert_eq!(n.mood, Mood::Idle, "sigue intentando pasar");
        assert!(n.home > 240., "su puesto quedó del otro lado: {}", n.home);
    }

    /// Visto jugando: si el jugador le salta por encima y queda a su espalda, se da vuelta y lo sigue.
    #[test]
    fn naranjoso_turns_around_when_the_player_lands_behind_it() {
        let (mut app, e) = app();
        put_player(&mut app, e, NARANJOSO_HOME + 60.);
        {
            let world = app.world_mut();
            let mut q = world.query::<(&mut Naranjoso, &mut Facing)>();
            let (mut n, mut facing) = q.single_mut(world).unwrap();
            n.mood = Mood::Chase;
            facing.0 = -1.;
            n.last_seen = NARANJOSO_HOME - 80.;
        }
        run(&mut app, 3);
        let world = app.world_mut();
        let facing = world.query::<&Facing>().single(world).unwrap().0;
        let n = world.query::<&Naranjoso>().single(world).unwrap();
        assert_eq!(facing, 1., "no se dio vuelta");
        assert_eq!(n.last_seen, NARANJOSO_HOME + 60.);
    }

    /// Al perder al jugador, mira para un lado y para el otro antes de volver a su puesto.
    #[test]
    fn naranjoso_looks_both_ways_after_losing_the_player() {
        let (mut app, e) = app();
        put_player(&mut app, e, -400.);
        {
            let world = app.world_mut();
            let mut q = world.query::<(&mut Naranjoso, &mut Facing)>();
            let (mut n, mut facing) = q.single_mut(world).unwrap();
            n.mood = Mood::Lost(GIVE_UP_SECS);
            facing.0 = 1.;
        }
        let mut faces = std::collections::HashSet::new();
        for _ in 0..40 {
            app.update();
            let world = app.world_mut();
            faces.insert(world.query::<&Facing>().single(world).unwrap().0 as i32);
        }
        assert_eq!(faces.len(), 2);
    }
}
