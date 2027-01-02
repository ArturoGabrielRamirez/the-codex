//! El Esqueleto, segunda especie de la IA por capacidades ([D-179], paso E4 de la
//! [arquitectura](../../../docs/05-technical/enemy-ai-architecture.md)). Prueba que el contrato sirve
//! con una especie distinta de Naranjoso: usa la **misma** percepción, locomoción, física y
//! aviso de ataque, y solo trae su cerebro y su dibujo.
//!
//! Primera versión con números provisorios (`PROPUESTA`):
//!
//! - **Camina cojeando** hacia donde te vio. No salta (omite la capacidad: [`Locomotion`] sin
//!   `hop_speed`) ni respira (no tiene [`Air`](crate::Air)): no se asfixia.
//! - **Lanza un hueso** a media distancia, con aviso ([D-180]): cae en arco hacia donde estabas, así
//!   que se esquiva moviéndose, y también de cerca. **Tocarlo no lastima** ([D-188]): su ataque es el
//!   hueso, como los de Naranjoso son los suyos. El hueso sale de la mano a mitad de la animación.
//! - **Se desarma** al pisarlo ([D-186]) o al recibir daño: queda como pila de huesos un rato y **se rearma** y vuelve a
//!   seguirte. Llevarse un hueso clave para que no pueda rearmarse queda para después ([I-48]).
//! - Todavía no vive en la sala: **F8** lo pone adelante del jugador para probarlo.
//!
//! [D-179]: ../../../docs/07-audit/decision-log.md
//! [D-180]: ../../../docs/07-audit/decision-log.md
//! [D-188]: ../../../docs/07-audit/decision-log.md
//! [I-48]: ../../../docs/07-audit/ideas.md

use crate::attacks::{Attacks, Throw, hit};
use crate::enemies::{Body, Clip, make_clip, touching};
use crate::locomotion::{ENEMY_DIG, Facing, Intent, Locomotion, Motion, Walk};
use crate::movement::{Footing, Grounded, JUMP_SPEED, MAX_STEP, Velocity};
use crate::perception::{Perceived, Senses, Vision};
use crate::profile::BodyProfile;
use crate::{FLOOR_TOP, Knock, RoomObject, respawn::Dead, sim_view::SCENE, sim_view::SimGrid};
use bevy::{prelude::*, sprite::Anchor};
use codex_core::{
    Collider, DAMAGE_GRACE_SECS, Damage, Grace, Health, HtmlSource, Inspectable, Player,
    Simulation, Solid,
};
use codex_sim::{Cell, Grid};

const HALF: Vec2 = Vec2::new(21., 40.);
const HEARTS: u8 = 2;
/// Tamaño de un cuadro del dibujo en píxeles del mundo (32 × 32 nativos, ×3).
const ART: f32 = 96.;
/// Segundos quieto, con aviso, antes de perseguir.
const ALERT_SECS: f32 = 0.5;
const CHASE_SPEED: f32 = 70.;
const RETURN_SPEED: f32 = 45.;
/// Segundos sin ver al jugador, ya en el último punto visto, antes de volver a su lugar.
const GIVE_UP_SECS: f32 = 3.;
/// Cuánto frenado contra algo antes de perder el interés, en segundos.
const STUCK_GIVE_UP: f32 = 1.2;
/// Segundos que descansa hecho pila de huesos desde la última vez que lo pisaron, antes de rearmarse.
const CRUMBLE_SECS: f32 = 4.;
/// Velocidad de caída mínima del jugador para que cuente como pisotón, en px/s.
const STOMP_MIN_FALL: f32 = 60.;
/// Rebote del jugador al pisarlo: una fracción de un salto.
const STOMP_BOUNCE: f32 = JUMP_SPEED * 0.55;
/// Mitad del alto de la pila de huesos: lo que cuenta como «pisarla».
const PILE_HALF_H: f32 = 20.;
/// Segundos de la caída de huesos, al principio del desarme (antes de quedar en pila).
const CRUMBLE_ANIM_SECS: f32 = 0.5;
/// Lo que le queda al desarmarse: la caída y después el descanso en la pila.
const CRUMBLE_START: f32 = CRUMBLE_SECS + CRUMBLE_ANIM_SECS;
/// Segundos que tarda en rearmarse.
const REARM_SECS: f32 = 0.7;
/// Huesos que lleva armado ([D-199](../../../docs/07-audit/decision-log.md#d-199)). **Provisorio:**
/// se ajusta al probar.
const SKELETON_BONES: u8 = 5;
/// Con tan pocos huesos o menos, camina cojeando.
const LOW_BONES: u8 = 2;
/// Cuánto más cerca que tocar alcanza para recoger un hueso, en píxeles.
const PICKUP_MARGIN: f32 = 6.;
/// A qué distancia va a buscar un hueso suelto al volver a su puesto, en píxeles.
const FETCH_RANGE: f32 = 240.;
/// Lo que se ve el dibujo de golpe recibido, al empezar el período sin daño (2 cuadros).
const HURT_SECS: f32 = 0.3;
/// Lo que se ve el dibujo de aterrizar, al tocar el piso tras estar en el aire (2 cuadros).
const LANDED_SECS: f32 = 0.15;
/// Cada cuántos segundos se pone inquieto quieto y lo que dura (4 cuadros). Cada cuerpo tiene su
/// propio desfase.
const TWITCH_PERIOD_SECS: f32 = 6.;
const TWITCH_SECS: f32 = 0.6;
/// Su único ataque es el hueso: cuarto de corazón, con aviso y arco, de cerca y de lejos. Tocarlo no
/// lastima ([D-188](../../../docs/07-audit/decision-log.md#d-187)), como con Naranjoso.
const SKELETON_ATTACKS: Attacks = Attacks {
    strike: None,
    charge: None,
    throw: Some(Throw {
        min_distance: 30.,
        max_distance: 320.,
        windup: 0.6,
        cooldown: 2.5,
        quarters: 1,
        speed: 260.,
    }),
};
const SKELETON_SENSES: Senses = Senses {
    eye: Vec2::new(0., 24.),
    vision: Some(Vision {
        range: 320.,
        half_angle_deg: 45.,
    }),
    notice_range: Some(60.),
};
/// Gravedad del hueso, en px/s².
const BONE_GRAVITY: f32 = 900.;
const BONE_HALF: Vec2 = Vec2::new(8., 8.);
const BONE_ART: f32 = 48.;
const BONE_FPS: f32 = 14.;
/// Frenado horizontal del agua sobre el hueso, por segundo: va lento, pero llega algo lejos (`PROPUESTA`).
const BONE_WATER_DRAG: f32 = 6.;
/// Gravedad extra bajo el agua, en px/s²: el hueso decae pesado hacia el piso.
const BONE_WATER_GRAVITY: f32 = 1500.;
/// Velocidad máxima de caída bajo el agua, en px/s.
const BONE_SINK: f32 = 140.;

/// Un paso del hueso dentro del agua: pierde velocidad hacia los lados y cae pesado, con tope.
fn water_step(vel: Vec2, dt: f32) -> Vec2 {
    Vec2::new(
        vel.x * (-BONE_WATER_DRAG * dt).exp(),
        (vel.y - BONE_WATER_GRAVITY * dt).max(-BONE_SINK),
    )
}
/// Cuánto del aviso pasó cuando el hueso sale de la mano: el cuadro 3 de 5 del dibujo del
/// lanzamiento (el brazo en pleno movimiento), no al final.
const THROW_RELEASE: f32 = 0.4;
/// De dónde sale el hueso respecto del centro del cuerpo: adelante y a la altura de la mano.
const BONE_FROM: Vec2 = Vec2::new(20., 22.);
/// Margen con el que cuenta como pisotón, en píxeles: un poco antes de tocarlo de verdad.
const STOMP_MARGIN: f32 = 4.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Pose {
    /// Quieto en su lugar.
    Idle,
    /// Te vio: se detiene un instante.
    Alert(f32),
    /// Te sigue hasta donde te vio por última vez.
    Chase,
    /// Se echa para atrás con el hueso en la mano, antes de lanzarlo.
    Throw(f32),
    /// Te perdió: mira a un lado y al otro antes de volver.
    Lost(f32),
    /// Vuelve a su lugar.
    Return,
    /// Hecho una pila de huesos, un rato.
    Crumbled(f32),
    /// Se vuelve a armar.
    Rearm(f32),
}

#[derive(Component, Debug)]
pub(crate) struct Skeleton {
    pub pose: Pose,
    home: f32,
    last_seen: f32,
    throw_cooldown: f32,
    /// El hueso de este lanzamiento ya salió de la mano.
    released: bool,
    /// Su vida en el cuadro anterior: si baja, se desarma.
    last_quarters: u8,
    /// Estaba en el aire en el cuadro anterior: al tocar el piso, aterriza.
    in_air: bool,
    /// Cuánto le queda al dibujo de aterrizar.
    landed: f32,
    /// Huesos que le quedan: cada lanzamiento gasta uno y, sin ninguno, se desarma (D-199).
    pub(crate) bones: u8,
}

/// Un hueso que quedó en el suelo, a la espera de que el Esqueleto lo recoja.
#[derive(Component, Debug, Default)]
pub(crate) struct LooseBone {
    /// Velocidad de caída, en px/s (negativa hacia abajo). 0 si está apoyado.
    vy: f32,
    /// Velocidad horizontal mientras salta hacia el cuerpo, en px/s. 0 si está apoyado.
    vx: f32,
    /// Cuánto falta para el próximo saltito, en segundos.
    pause: f32,
}

/// Un hueso en el aire.
#[derive(Component, Debug)]
pub(crate) struct Bone {
    vel: Vec2,
    quarters: u8,
}

pub(crate) fn spawn_skeleton(commands: &mut Commands, x: f32) {
    commands.spawn((
        RoomObject,
        Skeleton {
            pose: Pose::Idle,
            home: x,
            last_seen: x,
            throw_cooldown: 0.,
            released: false,
            last_quarters: HEARTS * 4,
            in_air: false,
            landed: 0.,
            bones: SKELETON_BONES,
        },
        (
            Facing(-1.),
            SKELETON_SENSES,
            SKELETON_ATTACKS,
            Perceived::default(),
            Intent::default(),
            Motion::default(),
            // Camina, no salta; sin `Air`, no se asfixia (D-179).
            Locomotion {
                hop_speed: None,
                max_hops: 0,
                dig: Some(ENEMY_DIG),
            },
            BodyProfile { water_lift: 1. },
        ),
        Velocity::default(),
        Grounded::default(),
        Footing::default(),
        Health::hearts(HEARTS),
        Inspectable {
            id: "SKELETON_01".into(),
            material: "Hueso",
            hardness: 4,
        },
        HtmlSource(
            r#"<div id="SKELETON_01" class="hostile" data-behavior="rebuild"></div>"#.into(),
        ),
        Sprite::from_color(Color::srgb(0.9, 0.88, 0.8), HALF * 2.),
        Transform::from_xyz(x, FLOOR_TOP + HALF.y, 1.),
        Body { half: HALF },
        // La patada lo desarma en vez de dañarlo (D-189).
        crate::kick::Disarmable,
    ));
}

/// F8 pone un Esqueleto delante del jugador, para probarlo mientras no tiene lugar en la sala.
pub(crate) fn spawn_on_key(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    existing: Query<(), With<Skeleton>>,
) {
    if !keys.just_pressed(KeyCode::F8) {
        return;
    }
    let Ok(at) = player.single() else {
        return;
    };
    spawn_skeleton(
        &mut commands,
        test_spot(at.translation.x, existing.iter().count()),
    );
}

/// Dónde pone F8 el Esqueleto número `existing` (0 es el primero): delante del jugador y un poco más
/// lejos cada vez, para que varios no queden apilados y tiren los huesos en el mismo instante (los
/// golpes del mismo cuadro cuentan como uno por el período sin daño).
fn test_spot(player_x: f32, existing: usize) -> f32 {
    let side = if player_x > 0. { -1. } else { 1. };
    let extra = 70. * (existing % 4) as f32;
    (player_x + side * (260. + extra)).clamp(-440., 440.)
}

/// Velocidad con la que sale el hueso para caer sobre `to`: un arco, no una línea.
fn bone_velocity(from: Vec2, to: Vec2, speed: f32) -> Vec2 {
    let dx = to.x - from.x;
    let t = (dx.abs() / speed).clamp(0.35, 1.2);
    Vec2::new(dx / t, (to.y - from.y + 0.5 * BONE_GRAVITY * t * t) / t)
}

/// El cerebro del Esqueleto: solo decide; el movimiento lo hace la locomoción compartida.
#[allow(clippy::type_complexity)]
pub(crate) fn skeleton_ai(
    time: Res<Time>,
    mut commands: Commands,
    mut player: Query<(&Transform, &Collider, &mut Velocity, Has<Dead>), With<Player>>,
    loose: Query<&Transform, (With<LooseBone>, Without<Skeleton>, Without<Player>)>,
    mut skeletons: Query<
        (
            &mut Skeleton,
            &Perceived,
            &Transform,
            &mut Facing,
            &mut Intent,
            &Motion,
            &Attacks,
            &Body,
            &Health,
        ),
        Without<Player>,
    >,
) {
    let Ok((player_at, player_box, mut player_vel, dead)) = player.single_mut() else {
        return;
    };
    let player_at = player_at.translation.truncate();
    let dt = time.delta_secs();
    for (mut s, perceived, transform, mut facing, mut intent, motion, attacks, body, health) in
        &mut skeletons
    {
        let at = transform.translation.truncate();
        let target = perceived.target;
        s.throw_cooldown = (s.throw_cooldown - dt).max(0.);
        // El hueso suelto más cercano que vale la pena ir a buscar (solo si le falta alguno).
        let fetch = (s.bones < SKELETON_BONES)
            .then(|| {
                loose
                    .iter()
                    .map(|t| t.translation.x)
                    .filter(|x| (x - at.x).abs() <= FETCH_RANGE)
                    .min_by(|a, b| (a - at.x).abs().total_cmp(&(b - at.x).abs()))
            })
            .flatten();
        // Lo golpearon pero sigue en pie: se desarma.
        if health.quarters < s.last_quarters
            && health.quarters > 0
            && !matches!(s.pose, Pose::Crumbled(_) | Pose::Rearm(_))
        {
            s.pose = Pose::Crumbled(CRUMBLE_START);
        }
        s.last_quarters = health.quarters;
        // Pisarlo lo desarma (y rebota al jugador); pisar la pila de huesos, o quedarse sobre
        // ella, la mantiene desarmada: renace cuando pasa un rato sin que la pisen.
        let down = matches!(s.pose, Pose::Crumbled(_) | Pose::Rearm(_));
        let stomped = !dead
            && !down
            && player_vel.0.y < -STOMP_MIN_FALL
            && touching(at, body.half, player_at, player_box.half, STOMP_MARGIN)
            && player_at.y - player_box.half.y > at.y;
        let on_pile = !dead
            && down
            && touching(
                Vec2::new(at.x, at.y - body.half.y + PILE_HALF_H),
                Vec2::new(body.half.x, PILE_HALF_H),
                player_at,
                player_box.half,
                0.,
            );
        if stomped {
            player_vel.0.y = STOMP_BOUNCE;
            s.pose = Pose::Crumbled(CRUMBLE_START);
        } else if on_pile {
            // Quedarse sobre la pila la mantiene en la pila: si todavía está cayendo sigue cayendo,
            // y si ya cayó, vuelve a contar el descanso sin repetir la caída (que dejaría el
            // dibujo clavado en su primer cuadro hasta salir de encima).
            let left = match s.pose {
                Pose::Crumbled(left) => left.max(CRUMBLE_SECS),
                _ => CRUMBLE_SECS,
            };
            s.pose = Pose::Crumbled(left);
        }
        let spots =
            perceived.sees || (perceived.near && matches!(s.pose, Pose::Chase | Pose::Lost(_)));
        if spots && !matches!(s.pose, Pose::Crumbled(_) | Pose::Rearm(_)) {
            s.last_seen = target.x;
        }
        let gap = (target.x - at.x).abs();
        let mut goal = None;
        let mut speed = 0.;
        match s.pose {
            Pose::Idle | Pose::Return => {
                if spots {
                    facing.0 = (target.x - at.x).signum();
                    s.pose = Pose::Alert(ALERT_SECS);
                } else if s.pose == Pose::Return {
                    if let Some(x) = fetch {
                        // Vuelve a su puesto, pero antes recoge lo que tiró.
                        goal = Some(x);
                        speed = RETURN_SPEED;
                    } else if (at.x - s.home).abs() < 2. {
                        s.pose = Pose::Idle;
                    } else {
                        goal = Some(s.home);
                        speed = RETURN_SPEED;
                    }
                }
            }
            Pose::Alert(left) => {
                facing.0 = (target.x - at.x).signum();
                s.pose = if left - dt <= 0. {
                    Pose::Chase
                } else {
                    Pose::Alert(left - dt)
                };
            }
            Pose::Chase => {
                let ready = attacks.throw.filter(|t| {
                    spots
                        && s.bones > 0
                        && s.throw_cooldown <= 0.
                        && (t.min_distance..=t.max_distance).contains(&gap)
                });
                if let Some(t) = ready {
                    facing.0 = (target.x - at.x).signum();
                    s.released = false;
                    s.pose = Pose::Throw(t.windup);
                } else if (at.x - s.last_seen).abs() < 4. && !spots {
                    s.pose = Pose::Lost(GIVE_UP_SECS);
                } else {
                    goal = Some(s.last_seen);
                    speed = CHASE_SPEED;
                    if motion.stalled && motion.stuck > STUCK_GIVE_UP {
                        // Un obstáculo que no puede pasar (no salta): pierde el interés.
                        s.pose = Pose::Lost(GIVE_UP_SECS);
                    }
                }
            }
            Pose::Throw(left) => {
                facing.0 = (target.x - at.x).signum();
                let Some(t) = attacks.throw else {
                    s.pose = Pose::Chase;
                    continue;
                };
                // El hueso sale de la mano a mitad de la animación (el brazo en pleno
                // movimiento), no al final: el resto es lo que sigue el brazo.
                if !s.released && 1. - left / t.windup >= THROW_RELEASE {
                    s.released = true;
                    // Lanzar cuesta un hueso.
                    s.bones = s.bones.saturating_sub(1);
                    s.throw_cooldown = t.cooldown;
                    let from = at + Vec2::new(facing.0 * BONE_FROM.x, BONE_FROM.y);
                    commands.spawn((
                        RoomObject,
                        Bone {
                            vel: bone_velocity(from, target, t.speed),
                            quarters: t.quarters,
                        },
                        Sprite::from_color(Color::srgb(0.99, 0.96, 0.94), BONE_HALF * 2.),
                        Transform::from_translation(from.extend(2.)),
                    ));
                }
                s.pose = if left - dt > 0. {
                    Pose::Throw(left - dt)
                } else if s.bones == 0 {
                    // Tiró el último hueso: sin huesos, se desarma.
                    Pose::Crumbled(CRUMBLE_START)
                } else {
                    Pose::Chase
                };
            }
            Pose::Lost(left) => {
                if spots {
                    s.pose = Pose::Chase;
                } else if left - dt <= 0. {
                    s.pose = Pose::Return;
                } else {
                    // Busca: mira para un lado y para el otro antes de volver.
                    if (left / 0.7) as i32 != ((left - dt) / 0.7) as i32 {
                        facing.0 = -facing.0;
                    }
                    s.pose = Pose::Lost(left - dt);
                }
            }
            Pose::Crumbled(left) => {
                s.pose = if left - dt <= 0. {
                    Pose::Rearm(REARM_SECS)
                } else {
                    Pose::Crumbled(left - dt)
                };
            }
            Pose::Rearm(left) => {
                s.pose = if left - dt <= 0. {
                    // Se arma entero, con todos sus huesos.
                    s.bones = SKELETON_BONES;
                    Pose::Lost(GIVE_UP_SECS)
                } else {
                    Pose::Rearm(left - dt)
                };
            }
        }
        if let Some(x) = goal {
            intent.walk = Some(Walk { x, speed });
        }
        // Desarmado o rearmándose, no hace nada: la física lo sigue moviendo (lo cubre la arena),
        // pero no camina, no salta ni cava hasta renacer.
        intent.frozen = matches!(s.pose, Pose::Crumbled(_) | Pose::Rearm(_));
    }
}

/// La celda de la grilla bajo el punto `p` del mundo, si está dentro.
fn cell_at(grid: &Grid, p: Vec2) -> Option<Cell> {
    let (w, h) = (grid.width() as f32, grid.height() as f32);
    let col = ((p.x + SCENE.x / 2.) / SCENE.x * w).floor();
    let row = ((SCENE.y / 2. - p.y) / SCENE.y * h).floor();
    (col >= 0. && row >= 0. && (col as usize) < grid.width() && (row as usize) < grid.height())
        .then(|| grid.get(col as usize, row as usize))
}

/// Una patada lo desarma ([D-189](../../../docs/07-audit/decision-log.md#d-189)): al armado lo deja
/// hecho una pila de huesos, sin quitarle vida. A la pila ya desarmada no le hace nada (la cabeza
/// que rueda con la patada cargada espera a [Q-188](../../../docs/07-audit/open-questions.md#q-188)).
pub(crate) fn disarm_on_kick(
    mut kicks: MessageReader<crate::kick::Kicked>,
    mut skeletons: Query<&mut Skeleton>,
) {
    for kick in kicks.read() {
        let Ok(mut s) = skeletons.get_mut(kick.target) else {
            continue;
        };
        if !matches!(s.pose, Pose::Crumbled(_) | Pose::Rearm(_)) {
            s.pose = Pose::Crumbled(CRUMBLE_START);
        }
    }
}

/// Si el tramo `a`–`b` del vuelo del hueso atraviesa arena, ceniza o pared: lo frenan, como a la caja del
/// medio ([D-188](../../../docs/07-audit/decision-log.md#d-188)). El agua no lo corta de golpe: lo
/// frena fuerte y lo hunde (ver `fly_bones`).
fn blocked_by_material(grid: &Grid, a: Vec2, b: Vec2) -> bool {
    let cell = SCENE.x / grid.width() as f32;
    let steps = ((b - a).length() / cell).ceil().max(1.) as usize;
    (0..=steps).any(|i| {
        matches!(
            cell_at(grid, a.lerp(b, i as f32 / steps as f32)),
            Some(Cell::Sand | Cell::Ash | Cell::Wall)
        )
    })
}

/// El hueso deja de volar y queda suelto, en `at`, para que el Esqueleto lo recoja (E-2). Desde ahí
/// cae hasta apoyarse en lo que tenga debajo (el piso o lo alto de un sólido): ver [`rest_bones`].
/// **Provisorio:** que ruede o dé saltitos hacia su cuerpo es E-4.
fn settle(commands: &mut Commands, entity: Entity, at: Vec2) {
    commands.entity(entity).remove::<Bone>().insert((
        LooseBone::default(),
        Transform::from_translation(at.extend(2.)),
    ));
}

/// Impulso vertical de cada saltito del hueso hacia su cuerpo, en px/s. **Provisorio** (E-4).
const BONE_HOP_VY: f32 = 220.;
/// Velocidad horizontal de cada saltito, en px/s. Con las pausas da unos 80 px/s de avance, o sea que
/// los 240 px de [`FETCH_RANGE`] se hacen en unos **3 s**, lo que pidió Arturo. **Provisorio.**
const BONE_HOP_VX: f32 = 120.;
/// Pausa entre saltitos, en segundos.
const BONE_HOP_PAUSE: f32 = 0.25;
/// A qué distancia del cuerpo el hueso deja de saltar: ya lo alcanza la mano, en píxeles.
const BONE_HOP_REACH: f32 = 12.;

/// Cuánto más arriba del apoyo queda el centro del dibujo de un hueso suelto, en píxeles.
const BONE_REST_LIFT: f32 = BONE_HALF.y + 8.;

/// Cuánto puede subir un hueso metido en un montón de arena hasta dar con la superficie, en píxeles.
const BONE_PILE_CLIMB: f32 = 200.;

/// La altura de la superficie de arena o ceniza donde se apoya un hueso con el centro en `(x, y)`:
/// si está **metido** en el montón (el centro o los pies), sube hasta la superficie; si está **en el
/// aire**, baja hasta la primera celda de arena o ceniza que tenga debajo. `None` si no hay nada hasta
/// el piso. Lee la grilla, no las entidades sólidas: la arena no es un `Solid` (K-06).
fn pile_top(grid: &Grid, x: f32, y: f32) -> Option<f32> {
    let step = SCENE.x / grid.width() as f32 / 2.;
    let heap = |y: f32| matches!(cell_at(grid, Vec2::new(x, y)), Some(Cell::Sand | Cell::Ash));
    let feet = y - BONE_REST_LIFT;
    let buried_from = if heap(y) {
        Some(y)
    } else {
        heap(feet - step / 2.).then_some(feet)
    };
    if let Some(start) = buried_from {
        let mut top = start;
        while top - start < BONE_PILE_CLIMB && heap(top + step / 2.) {
            top += step;
        }
        Some(top)
    } else {
        let mut at = feet;
        while at > FLOOR_TOP {
            if heap(at - step / 2.) {
                return Some(at);
            }
            at -= step;
        }
        None
    }
}

/// Cuánto puede estar hundido un hueso en la cara de arriba de un sólido y aun así subir a apoyarse
/// encima, en píxeles. Más hondo que eso, sale por el costado.
const BONE_SINK_LIMIT: f32 = BONE_HALF.y * 2.;

/// Los huesos sueltos caen y se apoyan en lo más alto que tengan debajo: el piso, la cara de arriba
/// de un sólido (una caja) o la superficie de un montón de arena o ceniza. Si lo que los sostenía desaparece (una caja que se rompe), vuelven a
/// caer.
#[allow(clippy::type_complexity)]
pub(crate) fn rest_bones(
    time: Res<Time>,
    solids: Query<(&Transform, &Collider), (With<Solid>, Without<Player>, Without<LooseBone>)>,
    grid: Option<Res<SimGrid>>,
    skeletons: Query<(&Skeleton, &Transform), Without<LooseBone>>,
    mut bones: Query<(&mut LooseBone, &mut Transform)>,
) {
    let dt = time.delta_secs().min(MAX_STEP);
    for (mut bone, mut transform) in &mut bones {
        // En el aire de un saltito, avanza hacia el cuerpo.
        transform.translation.x += bone.vx * dt;
        // Si quedó metido en un sólido, no lo atraviesa: si apenas se hundió por arriba, sube y
        // queda sobre él; si se hundió más, sale por el costado más cercano.
        let inside = solids.iter().find(|(t, c)| {
            (t.translation.x - transform.translation.x).abs() < c.half.x + BONE_HALF.x
                && (t.translation.y - transform.translation.y).abs() < c.half.y + BONE_HALF.y
        });
        if let Some((t, c)) = inside {
            let sunk = t.translation.y + c.half.y - (transform.translation.y - BONE_HALF.y);
            if sunk <= BONE_SINK_LIMIT {
                transform.translation.y = t.translation.y + c.half.y + BONE_REST_LIFT;
                bone.vy = 0.;
            } else {
                let side = if transform.translation.x < t.translation.x {
                    -1.
                } else {
                    1.
                };
                transform.translation.x = t.translation.x + side * (c.half.x + BONE_HALF.x + 0.5);
            }
        }
        let x = transform.translation.x;
        // La cara de arriba más alta, bajo el hueso, de lo que está debajo de él.
        let support = solids
            .iter()
            .filter(|(t, c)| (t.translation.x - x).abs() < c.half.x + BONE_HALF.x)
            .map(|(t, c)| t.translation.y + c.half.y)
            .filter(|top| top + BONE_REST_LIFT <= transform.translation.y + 1.)
            .fold(FLOOR_TOP, f32::max);
        // Y la arena o la ceniza que tenga debajo, o en la que esté metido.
        let support = grid
            .as_deref()
            .and_then(|g| pile_top(&g.0, x, transform.translation.y))
            .map_or(support, |pile| support.max(pile));
        let rest = support + BONE_REST_LIFT;
        if transform.translation.y <= rest + 0.5 {
            transform.translation.y = rest;
            bone.vy = 0.;
            bone.vx = 0.;
            bone.pause = (bone.pause - dt).max(0.);
            // Apoyado, da un saltito hacia el cuerpo más cercano al que le falte algún hueso.
            if bone.pause == 0. {
                let me = transform.translation.x;
                let target = skeletons
                    .iter()
                    .filter(|(s, _)| s.bones < SKELETON_BONES)
                    .map(|(_, t)| t.translation.x - me)
                    .filter(|d| d.abs() <= FETCH_RANGE)
                    .min_by(|a, b| a.abs().total_cmp(&b.abs()));
                if let Some(d) = target.filter(|d| d.abs() > BONE_HOP_REACH) {
                    bone.vy = BONE_HOP_VY;
                    bone.vx = BONE_HOP_VX * d.signum();
                    bone.pause = BONE_HOP_PAUSE;
                    transform.translation.y += bone.vy * dt;
                }
            }
        } else {
            bone.vy -= BONE_GRAVITY * dt;
            transform.translation.y = (transform.translation.y + bone.vy * dt).max(rest);
        }
    }
}

/// Un Esqueleto armado al que le falta algún hueso recoge el que toca.
pub(crate) fn pick_up_bones(
    mut commands: Commands,
    loose: Query<(Entity, &Transform), With<LooseBone>>,
    mut skeletons: Query<(&mut Skeleton, &Transform, &Body)>,
) {
    for (mut s, at, body) in &mut skeletons {
        if matches!(s.pose, Pose::Crumbled(_) | Pose::Rearm(_)) {
            continue;
        }
        for (bone, t) in &loose {
            if s.bones >= SKELETON_BONES {
                break;
            }
            if touching(
                at.translation.truncate(),
                body.half,
                t.translation.truncate(),
                BONE_HALF,
                PICKUP_MARGIN,
            ) {
                s.bones += 1;
                commands.entity(bone).despawn();
            }
        }
    }
}

/// Mueve los huesos en arco; pegan al jugador, y se pierden contra el piso, un sólido o al salir.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(crate) fn fly_bones(
    time: Res<Time>,
    grid: Option<Res<SimGrid>>,
    mut commands: Commands,
    mut damage: MessageWriter<Damage>,
    mut knock: MessageWriter<Knock>,
    player: Query<(Entity, &Transform, &Collider, Has<Dead>), With<Player>>,
    solids: Query<(&Transform, &Collider), (With<Solid>, Without<Player>, Without<Bone>)>,
    mut bones: Query<(Entity, &mut Bone, &mut Transform), Without<Player>>,
) {
    let dt = time.delta_secs().min(MAX_STEP);
    for (entity, mut bone, mut transform) in &mut bones {
        bone.vel.y -= BONE_GRAVITY * dt;
        let from = transform.translation.truncate();
        transform.translation.x += bone.vel.x * dt;
        transform.translation.y += bone.vel.y * dt;
        transform.rotation =
            Quat::from_rotation_z(transform.rotation.to_euler(EulerRot::XYZ).2 - 12. * dt);
        let at = transform.translation.truncate();
        // En el agua va lento y decae pesado hacia el piso, también al entrar desde afuera: nadar
        // bajo el agua cubre, pero se paga con el aire.
        if grid
            .as_deref()
            .is_some_and(|g| cell_at(&g.0, at) == Some(Cell::Water))
        {
            bone.vel = water_step(bone.vel, dt);
        }
        if let Ok((player_entity, player_at, player_box, dead)) = player.single()
            && !dead
            && touching(
                at,
                BONE_HALF,
                player_at.translation.truncate(),
                player_box.half,
                0.,
            )
        {
            hit(&mut damage, &mut knock, player_entity, bone.quarters, None);
            commands.entity(entity).despawn();
            continue;
        }
        if grid
            .as_deref()
            .is_some_and(|g| blocked_by_material(&g.0, from, at))
        {
            settle(&mut commands, entity, from);
            continue;
        }
        let in_solid = solids
            .iter()
            .any(|(t, c)| touching(at, BONE_HALF, t.translation.truncate(), c.half, 0.));
        if at.x.abs() > 520. {
            commands.entity(entity).despawn();
        } else if at.y - BONE_HALF.y < FLOOR_TOP || in_solid {
            settle(&mut commands, entity, if in_solid { from } else { at });
        }
    }
}

/// Las tiras de cuadros del Esqueleto: "Sprite Pack 6" de GrafxKid, CC0 (`assets/skeleton/`).
#[derive(Resource)]
pub(crate) struct SkeletonSheets {
    idle: Clip,
    walking: Clip,
    toss: Clip,
    crumbling: Clip,
    pile: Clip,
    wakeup: Clip,
    standing: Clip,
    /// En el aire: los saltitos al cavar en la arena, el salto de un escalón y las caídas.
    jumping: Clip,
    /// Golpe recibido (2 cuadros).
    hurt: Clip,
    /// Aterrizar (2 cuadros).
    landed: Clip,
    /// Cojea, con pocos huesos (6 cuadros).
    limping: Clip,
    /// Reposo inquieto (4 cuadros).
    twitching: Clip,
    /// Se sobresalta de pie al verte (3 cuadros).
    standing_wakeup: Clip,
    bone: Clip,
}

pub(crate) fn load_sheets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut clip = |bytes: &[u8], frame: u32, frames: u32| {
        make_clip(&mut images, &mut layouts, bytes, frame, frames)
    };
    commands.insert_resource(SkeletonSheets {
        idle: clip(include_bytes!("../assets/skeleton/idle.png"), 32, 9),
        walking: clip(include_bytes!("../assets/skeleton/walking.png"), 32, 6),
        toss: clip(include_bytes!("../assets/skeleton/bone_toss.png"), 32, 5),
        crumbling: clip(include_bytes!("../assets/skeleton/crumbling.png"), 32, 7),
        pile: clip(include_bytes!("../assets/skeleton/bone_pile.png"), 32, 1),
        wakeup: clip(include_bytes!("../assets/skeleton/wakeup.png"), 32, 7),
        standing: clip(include_bytes!("../assets/skeleton/standing.png"), 32, 1),
        jumping: clip(include_bytes!("../assets/skeleton/jumping.png"), 32, 1),
        hurt: clip(include_bytes!("../assets/skeleton/hurt.png"), 32, 2),
        landed: clip(include_bytes!("../assets/skeleton/landed.png"), 32, 2),
        limping: clip(include_bytes!("../assets/skeleton/limping.png"), 32, 6),
        twitching: clip(include_bytes!("../assets/skeleton/twitching.png"), 32, 4),
        standing_wakeup: clip(
            include_bytes!("../assets/skeleton/standing_wakeup.png"),
            32,
            3,
        ),
        bone: clip(include_bytes!("../assets/skeleton/bone.png"), 16, 4),
    });
}

#[allow(clippy::type_complexity)]
/// Le pone el dibujo al Esqueleto, con los pies a la altura de su caja.
pub(crate) fn dress(
    mut commands: Commands,
    sheets: Res<SkeletonSheets>,
    mut fresh: Query<(Entity, &mut Sprite), Added<Skeleton>>,
    mut bones: Query<(Entity, &mut Sprite), (Added<Bone>, Without<Skeleton>)>,
) {
    for (entity, mut sprite) in &mut fresh {
        *sprite = Sprite {
            image: sheets.idle.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: sheets.idle.layout.clone(),
                index: 0,
            }),
            custom_size: Some(Vec2::splat(ART)),
            ..default()
        };
        commands
            .entity(entity)
            .insert(Anchor(Vec2::new(0., -0.5 + HALF.y / ART)));
    }
    for (_, mut sprite) in &mut bones {
        *sprite = Sprite {
            image: sheets.bone.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: sheets.bone.layout.clone(),
                index: 0,
            }),
            custom_size: Some(Vec2::splat(BONE_ART)),
            ..default()
        };
    }
}

#[allow(clippy::type_complexity)]
/// Elige el cuadro del Esqueleto según lo que hace y lo hace mirar hacia donde va.
/// En qué punto del ciclo de inquietud va `entity` en el segundo `t`. Se pone inquieto mientras
/// vale menos de [`TWITCH_SECS`].
fn twitch_at(t: f32, entity: Entity) -> f32 {
    (t + entity.index() as f32 * 2.11) % TWITCH_PERIOD_SECS
}

#[allow(clippy::type_complexity)]
pub(crate) fn show(
    time: Res<Time>,
    sheets: Res<SkeletonSheets>,
    mut skeletons: Query<
        (
            Entity,
            &mut Skeleton,
            &Facing,
            &Velocity,
            &Grounded,
            &Footing,
            Option<&Grace>,
            &mut Sprite,
        ),
        Without<Bone>,
    >,
    mut bones: Query<&mut Sprite, (With<Bone>, Without<Skeleton>)>,
) {
    let t = time.elapsed_secs();
    let progress = |left: f32, total: f32, clip: &Clip| {
        (((1. - left / total).clamp(0., 1.) * clip.frames as f32) as u32).min(clip.frames - 1)
    };
    let looping = |clip: &Clip, fps: f32| (t * fps) as u32 % clip.frames;
    let dt = time.delta_secs();
    for (entity, mut s, facing, velocity, grounded, footing, grace, mut sprite) in &mut skeletons {
        // Al volver al piso tras estar en el aire, aterriza un instante.
        let airborne = !grounded.0 && footing.water <= 0.2;
        if s.in_air && !airborne {
            s.landed = LANDED_SECS;
        }
        s.in_air = airborne;
        s.landed = (s.landed - dt).max(0.);
        // Recién golpeado: los primeros instantes del período sin daño.
        let hurt_left = grace.map(|g| g.0 - (DAMAGE_GRACE_SECS - HURT_SECS));
        let (clip, index) = match s.pose {
            Pose::Crumbled(left) if left > CRUMBLE_SECS => (
                &sheets.crumbling,
                progress(left - CRUMBLE_SECS, CRUMBLE_ANIM_SECS, &sheets.crumbling),
            ),
            Pose::Crumbled(_) => (&sheets.pile, 0),
            Pose::Rearm(left) => (&sheets.wakeup, progress(left, REARM_SECS, &sheets.wakeup)),
            Pose::Throw(left) => (
                &sheets.toss,
                progress(
                    left,
                    SKELETON_ATTACKS.throw.map_or(0.6, |t| t.windup),
                    &sheets.toss,
                ),
            ),
            // Se sobresalta de pie y, en la segunda mitad del aviso, te mira quieto.
            Pose::Alert(left) if left > ALERT_SECS / 2. => (
                &sheets.standing_wakeup,
                progress(
                    left - ALERT_SECS / 2.,
                    ALERT_SECS / 2.,
                    &sheets.standing_wakeup,
                ),
            ),
            Pose::Alert(_) => (&sheets.standing, 0),
            _ if hurt_left.is_some_and(|left| left > 0.) => (
                &sheets.hurt,
                progress(hurt_left.unwrap_or(0.), HURT_SECS, &sheets.hurt),
            ),
            // En el aire (cada impulso al cavar en la arena, un escalón o una caída), fuera del agua.
            _ if airborne => (&sheets.jumping, 0),
            _ if s.landed > 0. => (
                &sheets.landed,
                progress(s.landed, LANDED_SECS, &sheets.landed),
            ),
            // Con pocos huesos camina cojeando.
            _ if velocity.0.x.abs() > 1. && s.bones <= LOW_BONES => {
                (&sheets.limping, looping(&sheets.limping, 8.))
            }
            _ if velocity.0.x.abs() > 1. => (&sheets.walking, looping(&sheets.walking, 8.)),
            // Quieto en su puesto, cada tanto se pone inquieto.
            Pose::Idle if twitch_at(t, entity) < TWITCH_SECS => (
                &sheets.twitching,
                ((twitch_at(t, entity) / TWITCH_SECS * sheets.twitching.frames as f32) as u32)
                    .min(sheets.twitching.frames - 1),
            ),
            _ => (&sheets.idle, looping(&sheets.idle, 6.)),
        };
        if sprite.image != clip.image {
            sprite.image = clip.image.clone();
        }
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            if atlas.layout != clip.layout {
                atlas.layout = clip.layout.clone();
            }
            atlas.index = index as usize;
        }
        sprite.flip_x = facing.0 < 0.;
    }
    for mut sprite in &mut bones {
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = (t * BONE_FPS) as usize % sheets.bone.frames as usize;
        }
    }
}

/// Los sistemas del Esqueleto que no son su cerebro (ese corre con el resto, antes de la
/// locomoción): sus dibujos, sus huesos y la tecla de prueba.
pub(crate) struct SkeletonPlugin;

impl Plugin for SkeletonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_sheets).add_systems(
            Update,
            (
                spawn_on_key,
                dress,
                (fly_bones, rest_bones, pick_up_bones)
                    .chain()
                    .run_if(resource_equals(Simulation::Running)),
                show,
            )
                .chain()
                .after(crate::enemies::enemy_physics),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enemies::tests::{app, put_player, run};
    use crate::{Air, Naranjoso};

    /// Pone al jugador en el aire sobre `x`, `height` px por encima de sus pies, para que caiga.
    fn drop_player_onto(app: &mut App, player: Entity, x: f32, height: f32) {
        let mut t = app.world_mut().get_mut::<Transform>(player).unwrap();
        t.translation.x = x;
        t.translation.y = FLOOR_TOP + crate::PLAYER_HALF.y + height;
    }

    /// Una sala sin Naranjoso (que perseguiría al jugador) y con un Esqueleto en `x`.
    fn with_skeleton(x: f32) -> (App, Entity) {
        let (mut app, player) = app();
        let world = app.world_mut();
        let naranjoso: Vec<Entity> = world
            .query_filtered::<Entity, With<Naranjoso>>()
            .iter(world)
            .collect();
        for e in naranjoso {
            world.entity_mut(e).despawn();
        }
        let mut commands = world.commands();
        spawn_skeleton(&mut commands, x);
        world.flush();
        (app, player)
    }

    fn skeleton(app: &mut App) -> (Pose, f32) {
        let world = app.world_mut();
        let (s, t) = world
            .query::<(&Skeleton, &Transform)>()
            .single(world)
            .unwrap();
        (s.pose, t.translation.x)
    }

    fn quarters(app: &mut App, e: Entity) -> u8 {
        app.world().get::<Health>(e).unwrap().quarters
    }

    fn skeleton_entity(app: &mut App) -> Entity {
        let world = app.world_mut();
        world
            .query_filtered::<Entity, With<Skeleton>>()
            .single(world)
            .unwrap()
    }

    /// Los cuadros que se ven en `frames` cuadros seguidos, de la hoja `clip`.
    fn frames_seen(app: &mut App, frames: usize, clip: fn(&SkeletonSheets) -> &Clip) -> Vec<usize> {
        let mut seen = Vec::new();
        for _ in 0..frames {
            app.update();
            let e = skeleton_entity(app);
            let sprite = app.world().get::<Sprite>(e).unwrap();
            let (image, index) = (
                sprite.image.clone(),
                sprite.texture_atlas.as_ref().unwrap().index,
            );
            if image == clip(app.world().resource::<SkeletonSheets>()).image {
                seen.push(index);
            }
        }
        seen
    }

    fn set_pose(app: &mut App, pose: Pose) {
        let e = skeleton_entity(app);
        app.world_mut().get_mut::<Skeleton>(e).unwrap().pose = pose;
    }

    /// Un Esqueleto lejos del jugador, que no lo ve.
    fn calm_skeleton() -> App {
        let (mut app, player) = with_skeleton(300.);
        put_player(&mut app, player, -400.);
        run(&mut app, 5);
        app
    }

    #[test]
    fn right_after_a_hit_it_shows_the_hurt_frames_and_then_goes_back() {
        let mut app = calm_skeleton();
        let e = skeleton_entity(&mut app);
        app.world_mut()
            .entity_mut(e)
            .insert(Grace(DAMAGE_GRACE_SECS));
        let seen = frames_seen(&mut app, 6, |s| &s.hurt);
        assert!(seen.contains(&0) && seen.contains(&1), "{seen:?}");
        assert_eq!(seen.first(), Some(&0));
        // El período sin daño sigue, pero el dibujo de golpe ya pasó.
        assert!(frames_seen(&mut app, 8, |s| &s.hurt).is_empty());
    }

    #[test]
    fn it_does_not_show_the_hurt_frames_if_nothing_hit_it() {
        let mut app = calm_skeleton();
        assert!(frames_seen(&mut app, 40, |s| &s.hurt).is_empty());
    }

    #[test]
    fn it_lands_for_an_instant_after_a_fall() {
        let mut app = calm_skeleton();
        let e = skeleton_entity(&mut app);
        app.world_mut()
            .get_mut::<Transform>(e)
            .unwrap()
            .translation
            .y = FLOOR_TOP + HALF.y + 90.;
        let jumping = frames_seen(&mut app, 1, |s| &s.jumping);
        assert!(!jumping.is_empty(), "primero cae");
        let landed = frames_seen(&mut app, 20, |s| &s.landed);
        assert!(!landed.is_empty(), "aterrizó y no se vio");
        assert!(landed.iter().all(|i| *i < 2));
        assert!(frames_seen(&mut app, 10, |s| &s.landed).is_empty(), "pasó");
    }

    #[test]
    fn it_does_not_show_the_landing_if_it_never_left_the_floor() {
        let mut app = calm_skeleton();
        assert!(frames_seen(&mut app, 60, |s| &s.landed).is_empty());
    }

    #[test]
    fn standing_still_in_its_spot_it_twitches_now_and_then() {
        let mut app = calm_skeleton();
        // Un ciclo entero y más (6 s cada uno, a 50 ms por cuadro).
        let seen = frames_seen(&mut app, 140, |s| &s.twitching);
        for frame in 0..4 {
            assert!(
                seen.contains(&frame),
                "no se vio el cuadro {frame}: {seen:?}"
            );
        }
        assert!(seen.len() < 40, "un rato corto, no siempre: {}", seen.len());
    }

    #[test]
    fn it_does_not_twitch_while_it_is_not_idle() {
        let mut app = calm_skeleton();
        set_pose(&mut app, Pose::Lost(100.));
        assert!(frames_seen(&mut app, 140, |s| &s.twitching).is_empty());
    }

    #[test]
    fn spotting_the_player_it_startles_and_then_stands_looking() {
        let mut app = calm_skeleton();
        set_pose(&mut app, Pose::Alert(ALERT_SECS));
        let startled = frames_seen(&mut app, 3, |s| &s.standing_wakeup);
        assert!(!startled.is_empty(), "no se sobresaltó");
        assert_eq!(startled.first(), Some(&0));
        let looking = frames_seen(&mut app, 3, |s| &s.standing);
        assert!(!looking.is_empty(), "después te mira quieto");
    }

    fn bones_of(app: &mut App) -> u8 {
        let world = app.world_mut();
        world.query::<&Skeleton>().single(world).unwrap().bones
    }

    fn set_bones(app: &mut App, bones: u8) {
        let e = skeleton_entity(app);
        app.world_mut().get_mut::<Skeleton>(e).unwrap().bones = bones;
    }

    fn count<T: Component>(app: &mut App) -> usize {
        let world = app.world_mut();
        world.query::<&T>().iter(world).count()
    }

    fn drop_loose_bone(app: &mut App, x: f32) {
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(x, FLOOR_TOP + BONE_HALF.y + 8., 2.),
        ));
    }

    /// Un hueso suelto que no salta hacia el cuerpo (para probar lo que hace el Esqueleto solo).
    fn drop_still_bone(app: &mut App, x: f32) {
        app.world_mut().spawn((
            RoomObject,
            LooseBone {
                pause: f32::MAX,
                ..default()
            },
            Transform::from_xyz(x, FLOOR_TOP + BONE_HALF.y + 8., 2.),
        ));
    }

    #[test]
    fn it_is_built_with_five_bones() {
        let (mut app, _) = with_skeleton(0.);
        assert_eq!(bones_of(&mut app), SKELETON_BONES);
        assert_eq!(SKELETON_BONES, 5);
    }

    #[test]
    fn throwing_a_bone_costs_a_bone() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, -420.);
        for _ in 0..80 {
            app.update();
            if count::<Bone>(&mut app) > 0 {
                break;
            }
        }
        assert_eq!(count::<Bone>(&mut app), 1, "lanzó un hueso");
        assert_eq!(bones_of(&mut app), SKELETON_BONES - 1, "y le costó uno");
    }

    #[test]
    fn a_bone_that_misses_stays_on_the_floor_to_be_picked_up() {
        let (mut app, _) = with_skeleton(400.);
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::new(0., 100.),
                quarters: 1,
            },
            Transform::from_xyz(300., FLOOR_TOP + 40., 2.),
        ));
        run(&mut app, 60);
        assert_eq!(count::<Bone>(&mut app), 0, "ya no vuela");
        assert_eq!(count::<LooseBone>(&mut app), 1, "quedó en el suelo");
    }

    #[test]
    fn a_bone_that_hurts_the_player_is_spent_and_does_not_stay() {
        let (mut app, player) = with_skeleton(400.);
        let at = app.world().get::<Transform>(player).unwrap().translation;
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::ZERO,
                quarters: 1,
            },
            Transform::from_translation(at),
        ));
        run(&mut app, 3);
        assert_eq!(count::<LooseBone>(&mut app), 0);
    }

    #[test]
    fn it_picks_up_a_loose_bone_it_touches() {
        let (mut app, player) = with_skeleton(400.);
        put_player(&mut app, player, -420.);
        set_bones(&mut app, 3);
        drop_loose_bone(&mut app, 400.);
        run(&mut app, 2);
        assert_eq!(bones_of(&mut app), 4);
        assert_eq!(count::<LooseBone>(&mut app), 0, "lo recogió");
    }

    #[test]
    fn with_all_its_bones_it_leaves_a_loose_one_alone() {
        let (mut app, player) = with_skeleton(400.);
        put_player(&mut app, player, -420.);
        drop_loose_bone(&mut app, 400.);
        run(&mut app, 5);
        assert_eq!(bones_of(&mut app), SKELETON_BONES);
        assert_eq!(count::<LooseBone>(&mut app), 1);
    }

    #[test]
    fn it_does_not_pick_up_bones_while_it_is_a_pile() {
        let (mut app, player) = with_skeleton(400.);
        put_player(&mut app, player, -420.);
        set_bones(&mut app, 3);
        set_pose(&mut app, Pose::Crumbled(3.));
        drop_loose_bone(&mut app, 400.);
        run(&mut app, 2);
        assert_eq!(bones_of(&mut app), 3);
        assert_eq!(count::<LooseBone>(&mut app), 1);
    }

    #[test]
    fn coming_back_it_goes_to_get_a_bone_it_threw_and_then_home() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, 420.);
        set_bones(&mut app, 3);
        set_pose(&mut app, Pose::Return);
        drop_still_bone(&mut app, -260.);
        let start = skeleton(&mut app).1;
        run(&mut app, 60);
        assert!(skeleton(&mut app).1 < start - 20., "va hacia el hueso");
        run(&mut app, 400);
        assert_eq!(bones_of(&mut app), 4, "lo recogió");
        assert!(
            (skeleton(&mut app).1 - -140.).abs() < 6.,
            "y volvió a su puesto: {}",
            skeleton(&mut app).1
        );
    }

    #[test]
    fn coming_back_it_ignores_a_bone_that_is_too_far() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, 420.);
        set_bones(&mut app, 3);
        set_pose(&mut app, Pose::Return);
        drop_loose_bone(&mut app, -140. - FETCH_RANGE - 60.);
        run(&mut app, 120);
        assert_eq!(bones_of(&mut app), 3);
        assert!(
            (skeleton(&mut app).1 - -140.).abs() < 6.,
            "se quedó en su puesto"
        );
    }

    #[test]
    fn throwing_the_last_bone_makes_it_fall_apart() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, -420.);
        set_bones(&mut app, 1);
        let mut crumbled = false;
        for _ in 0..80 {
            app.update();
            crumbled |= matches!(skeleton(&mut app).0, Pose::Crumbled(_));
        }
        assert!(crumbled, "sin huesos tenía que desarmarse");
        assert_eq!(bones_of(&mut app), 0);
    }

    #[test]
    fn without_bones_it_does_not_throw_anything() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, -420.);
        set_bones(&mut app, 0);
        set_pose(&mut app, Pose::Chase);
        let mut thrown = 0;
        for _ in 0..60 {
            app.update();
            thrown += count::<Bone>(&mut app);
        }
        assert_eq!(thrown, 0);
    }

    #[test]
    fn rearming_gives_it_all_its_bones_back() {
        let (mut app, player) = with_skeleton(0.);
        put_player(&mut app, player, -420.);
        set_bones(&mut app, 0);
        set_pose(&mut app, Pose::Rearm(0.1));
        run(&mut app, 6);
        assert_eq!(bones_of(&mut app), SKELETON_BONES);
        assert!(!matches!(skeleton(&mut app).0, Pose::Rearm(_)));
    }

    #[test]
    fn a_skeleton_running_low_on_bones_limps() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, 420.);
        set_pose(&mut app, Pose::Return);
        set_bones(&mut app, 2);
        let e = skeleton_entity(&mut app);
        app.world_mut().get_mut::<Skeleton>(e).unwrap().home = -300.;
        let limping = frames_seen(&mut app, 30, |s| &s.limping);
        assert!(!limping.is_empty(), "no cojeó");
    }

    #[test]
    fn with_enough_bones_it_walks_normally() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, 420.);
        set_pose(&mut app, Pose::Return);
        let e = skeleton_entity(&mut app);
        app.world_mut().get_mut::<Skeleton>(e).unwrap().home = -300.;
        assert!(frames_seen(&mut app, 30, |s| &s.limping).is_empty());
    }

    /// Prueba del contrato (D-179): omite lo que no tiene y usa lo compartido.
    #[test]
    fn sand_ash_and_walls_stop_the_bone_but_water_does_not() {
        for (cell, stops) in [
            (codex_sim::Cell::Sand, true),
            (codex_sim::Cell::Ash, true),
            (codex_sim::Cell::Wall, true),
            (codex_sim::Cell::Water, false),
        ] {
            let mut grid = codex_sim::Grid::new(320, 180);
            grid.fill_rect(160, 80, 164, 100, cell);
            let hit = blocked_by_material(&grid, Vec2::new(-60., 0.), Vec2::new(60., 0.));
            assert_eq!(hit, stops, "{cell:?}");
        }
    }

    #[test]
    fn it_omits_the_capabilities_a_skeleton_does_not_have() {
        let (mut app, _) = with_skeleton(0.);
        let e = skeleton_entity(&mut app);
        assert!(app.world().get::<Air>(e).is_none(), "no respira");
        assert_eq!(
            app.world().get::<Locomotion>(e).unwrap().hop_speed,
            None,
            "no salta"
        );
    }

    /// La percepción compartida lo hace ver al jugador de frente y lo persigue caminando.
    #[test]
    fn it_sees_the_player_in_front_and_walks_toward_them() {
        let (mut app, player) = with_skeleton(-200.);
        put_player(&mut app, player, -380.);
        run(&mut app, 4);
        assert!(!matches!(skeleton(&mut app).0, Pose::Idle), "no lo vio");
        let x0 = skeleton(&mut app).1;
        run(&mut app, 30);
        assert!(skeleton(&mut app).1 < x0 - 20., "no se acercó");
    }

    /// A media distancia avisa y lanza un hueso que sale en arco (D-180).
    #[test]
    fn it_throws_a_bone_from_mid_distance_after_a_warning() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, -420.);
        let mut seen_throw = false;
        let mut bones = 0;
        for _ in 0..80 {
            app.update();
            seen_throw |= matches!(skeleton(&mut app).0, Pose::Throw(_));
            let world = app.world_mut();
            bones = bones.max(world.query::<&Bone>().iter(world).count());
        }
        assert!(seen_throw, "no avisó antes de lanzar");
        assert!(bones > 0, "no lanzó ningún hueso");
    }

    /// Un hueso que llega al jugador le saca vida y desaparece.
    #[test]
    fn a_bone_that_reaches_the_player_hurts_and_disappears() {
        let (mut app, player) = with_skeleton(400.);
        let at = app.world().get::<Transform>(player).unwrap().translation;
        let before = quarters(&mut app, player);
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::ZERO,
                quarters: 1,
            },
            Transform::from_translation(at),
        ));
        run(&mut app, 3);
        assert_eq!(quarters(&mut app, player), before - 1);
        let world = app.world_mut();
        assert_eq!(
            world.query::<&Bone>().iter(world).count(),
            0,
            "sigue en el aire"
        );
    }

    /// Un hueso sin objetivo cae al piso y se pierde.
    #[test]
    fn a_bone_that_misses_falls_to_the_floor_and_is_gone() {
        let (mut app, _) = with_skeleton(400.);
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::new(0., 100.),
                quarters: 1,
            },
            Transform::from_xyz(300., FLOOR_TOP + 40., 2.),
        ));
        run(&mut app, 60);
        let world = app.world_mut();
        assert_eq!(world.query::<&Bone>().iter(world).count(), 0);
    }

    /// Tocarlo no lastima (D-188): su único ataque es el hueso, como Naranjoso con los suyos.
    #[test]
    fn touching_it_does_not_hurt_the_player() {
        let (mut app, player) = with_skeleton(-200.);
        // Sin hueso posible: lo único que queda es el contacto.
        let e = skeleton_entity(&mut app);
        app.world_mut().entity_mut(e).insert(Attacks::default());
        put_player(&mut app, player, -190.);
        let before = quarters(&mut app, player);
        run(&mut app, 40);
        assert_eq!(quarters(&mut app, player), before);
    }

    /// El hueso sale de la mano a mitad de la animación, mientras el brazo sigue en movimiento.
    #[test]
    fn the_bone_leaves_the_hand_in_the_middle_of_the_animation() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, -420.);
        let mut bone_while_throwing = false;
        let mut throwing = false;
        for _ in 0..80 {
            app.update();
            let pose = skeleton(&mut app).0;
            let world = app.world_mut();
            let bones = world.query::<&Bone>().iter(world).count();
            throwing |= matches!(pose, Pose::Throw(_));
            if matches!(pose, Pose::Throw(_)) && bones > 0 {
                bone_while_throwing = true;
            }
        }
        assert!(throwing);
        assert!(
            bone_while_throwing,
            "el hueso salió recién al terminar la animación"
        );
    }

    /// Tapado por la arena hecho pila de huesos, se queda donde está hasta renacer.
    #[test]
    fn a_pile_of_bones_buried_by_sand_stays_put() {
        let (mut app, _) = with_skeleton(-200.);
        let e = skeleton_entity(&mut app);
        app.world_mut().write_message(Damage {
            target: e,
            quarters: 1,
        });
        run(&mut app, 2);
        let y0 = app.world().get::<Transform>(e).unwrap().translation.y;
        bury(&mut app, -200.);
        run(&mut app, 60); // 3 s, todavía desarmado
        assert!(matches!(skeleton(&mut app).0, Pose::Crumbled(_)));
        let y = app.world().get::<Transform>(e).unwrap().translation.y;
        assert!((y - y0).abs() < 4., "se movió: de {y0} a {y}");
    }

    /// Una pila de arena que lo cubre hasta la cabeza, alrededor de `x`.
    fn bury(app: &mut App, x: f32) {
        let mut grid = app.world_mut().resource_mut::<crate::SimGrid>();
        let (w, h) = (grid.0.width(), grid.0.height());
        let floor = h * 366 / 540;
        let col = w * (480. + x) as usize / 960;
        grid.0.fill_rect(
            col.saturating_sub(12),
            floor.saturating_sub(40),
            col + 12,
            floor,
            codex_sim::Cell::Sand,
        );
    }

    /// Armado y enterrado, cava a saltitos hasta salir, sin trasladarse hacia arriba de golpe.
    #[test]
    fn an_armed_skeleton_buried_in_sand_digs_out_in_hops() {
        let (mut app, _) = with_skeleton(-200.);
        let e = skeleton_entity(&mut app);
        bury(&mut app, -200.);
        let mut last = app.world().get::<Transform>(e).unwrap().translation.y;
        let mut max_rise = 0_f32;
        let mut highest = last;
        for _ in 0..200 {
            app.update();
            let y = app.world().get::<Transform>(e).unwrap().translation.y;
            max_rise = max_rise.max(y - last);
            highest = highest.max(y);
            last = y;
        }
        // Sale de la pila (que mide unas 40 celdas, 120 px) y nunca sube de golpe.
        assert!(
            highest > FLOOR_TOP + HALF.y + 60.,
            "no salió: llegó a y = {highest}"
        );
        assert!(max_rise < 20., "subió de golpe: {max_rise} px en un cuadro");
    }

    /// Al golpearlo se desarma, queda hecho una pila un rato y se rearma.
    #[test]
    fn it_crumbles_when_hit_and_puts_itself_back_together() {
        let (mut app, _) = with_skeleton(-200.);
        let e = skeleton_entity(&mut app);
        run(&mut app, 2);
        app.world_mut().write_message(Damage {
            target: e,
            quarters: 1,
        });
        run(&mut app, 3);
        assert!(
            matches!(skeleton(&mut app).0, Pose::Crumbled(_)),
            "no se desarmó"
        );
        // 0,5 s de caída + 4 s en la pila + 0,7 s rearmándose (cuadros de 50 ms).
        run(&mut app, 110);
        assert!(
            !matches!(skeleton(&mut app).0, Pose::Crumbled(_) | Pose::Rearm(_)),
            "no se rearmó"
        );
    }

    /// Pisarlo (caerle encima) lo desarma, no le hace daño al jugador y lo hace rebotar.
    #[test]
    fn stomping_it_crumbles_it_and_does_not_hurt_the_player() {
        let (mut app, player) = with_skeleton(-200.);
        let before = quarters(&mut app, player);
        drop_player_onto(&mut app, player, -200., 140.);
        let mut bounced = false;
        for _ in 0..40 {
            app.update();
            bounced |= app.world().get::<Velocity>(player).unwrap().0.y > 100.;
        }
        assert!(
            matches!(skeleton(&mut app).0, Pose::Crumbled(_)),
            "no se desarmó"
        );
        assert_eq!(
            quarters(&mut app, player),
            before,
            "el pisotón lastimó al jugador"
        );
        assert!(bounced, "no rebotó");
    }

    /// Caminar contra él (sin caerle encima) no lo desarma: lo lastima a uno.
    #[test]
    fn walking_into_it_is_not_a_stomp() {
        let (mut app, player) = with_skeleton(-200.);
        put_player(&mut app, player, -190.);
        run(&mut app, 6);
        assert!(!matches!(skeleton(&mut app).0, Pose::Crumbled(_)));
    }

    /// Renace si pasa un rato sin que lo pisen; mientras uno se queda sobre la pila, sigue desarmado.
    #[test]
    fn it_comes_back_only_after_a_while_without_being_stepped_on() {
        let (mut app, player) = with_skeleton(-200.);
        drop_player_onto(&mut app, player, -200., 140.);
        run(&mut app, 30);
        assert!(matches!(skeleton(&mut app).0, Pose::Crumbled(_)));
        // Se queda sobre la pila mucho más que el tiempo de desarme: sigue en el suelo.
        for _ in 0..140 {
            put_player(&mut app, player, -200.);
            app.update();
        }
        assert!(
            matches!(skeleton(&mut app).0, Pose::Crumbled(_)),
            "renació con el jugador encima"
        );
        // Se va: pasa el rato y renace.
        put_player(&mut app, player, -420.);
        run(&mut app, 120);
        assert!(
            !matches!(skeleton(&mut app).0, Pose::Crumbled(_) | Pose::Rearm(_)),
            "no renació"
        );
    }

    /// La arena frena el hueso, como a la caja del medio: no pasa del otro lado.
    /// La caja grande de la sala: lo alto de su cara de arriba.
    fn room_crate_top(app: &mut App) -> (f32, f32) {
        let world = app.world_mut();
        let (t, c) = world
            .query_filtered::<(&Transform, &Collider), (With<Solid>, With<crate::Inspectable>)>()
            .iter(world)
            .find(|(t, c)| c.half == Vec2::splat(48.) && t.translation.x.abs() < 1.)
            .expect("la sala trae la caja grande");
        (t.translation.x, t.translation.y + c.half.y)
    }

    fn loose_bone_at(app: &mut App) -> Vec2 {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<LooseBone>>()
            .single(world)
            .unwrap()
            .translation
            .truncate()
    }

    /// Visto jugando: un hueso que cae sobre la caja grande se apoya **arriba** de ella, no
    /// atraviesa hasta el piso.
    #[test]
    fn a_bone_landing_on_the_room_crate_rests_on_top_of_it() {
        let (mut app, _) = with_skeleton(400.);
        let (x, top) = room_crate_top(&mut app);
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::new(0., -60.),
                quarters: 1,
            },
            Transform::from_xyz(x + 10., top + 70., 2.),
        ));
        run(&mut app, 60);
        assert_eq!(count::<Bone>(&mut app), 0);
        let at = loose_bone_at(&mut app);
        assert!(
            (at.y - (top + BONE_REST_LIFT)).abs() < 1.,
            "tenía que quedar sobre la caja (y = {}), está en y = {}",
            top + BONE_REST_LIFT,
            at.y
        );
    }

    /// Sobre el piso libre, un hueso cae hasta el piso.
    #[test]
    fn a_bone_over_the_open_floor_falls_to_the_floor() {
        let (mut app, _) = with_skeleton(400.);
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(-250., FLOOR_TOP + 200., 2.),
        ));
        run(&mut app, 60);
        let at = loose_bone_at(&mut app);
        assert!(
            (at.y - (FLOOR_TOP + BONE_REST_LIFT)).abs() < 1.,
            "y = {}",
            at.y
        );
    }

    /// Visto jugando: un hueso que pega en la parte de arriba de la caja y queda metido un poco
    /// dentro no la atraviesa hasta el piso: sube y queda sobre ella.
    #[test]
    fn a_bone_sunk_a_little_into_the_top_of_the_crate_ends_up_on_top() {
        let (mut app, _) = with_skeleton(400.);
        let (x, top) = room_crate_top(&mut app);
        for depth in [2., 8., 14.] {
            app.world_mut().spawn((
                RoomObject,
                LooseBone::default(),
                Transform::from_xyz(x + 10., top - depth + BONE_HALF.y, 2.),
            ));
            run(&mut app, 60);
            let at = loose_bone_at(&mut app);
            assert!(
                (at.y - (top + BONE_REST_LIFT)).abs() < 1.,
                "metido {depth} px: quedó en y = {} en vez de sobre la caja (y = {})",
                at.y,
                top + BONE_REST_LIFT
            );
            let world = app.world_mut();
            let e = world
                .query_filtered::<Entity, With<LooseBone>>()
                .single(world)
                .unwrap();
            world.entity_mut(e).despawn();
        }
    }

    /// Un hueso metido hondo en la caja sale por el costado más cercano y cae al piso, no queda
    /// trabado adentro.
    #[test]
    fn a_bone_deep_inside_the_crate_is_pushed_out_to_the_side() {
        let (mut app, _) = with_skeleton(400.);
        let (x, _) = room_crate_top(&mut app);
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(x - 20., FLOOR_TOP + 40., 2.),
        ));
        run(&mut app, 60);
        let at = loose_bone_at(&mut app);
        assert!(
            at.x < x - 48.,
            "tenía que salir por la izquierda: x = {}",
            at.x
        );
        // Fuera de la caja, pero todavía sobre el pedestal que tiene debajo.
        assert!(
            (at.y - (crate::PEDESTAL_TOP + BONE_REST_LIFT)).abs() < 1.,
            "y = {}",
            at.y
        );
    }

    /// Un montón de `rows` filas de `cell` (arena o ceniza) parado en el piso, centrado en
    /// `x = -300`. Devuelve la altura de su superficie en el mundo y el rectángulo (para vaciarlo).
    fn pile(
        app: &mut App,
        cell: codex_sim::Cell,
        rows: usize,
    ) -> (f32, (usize, usize, usize, usize)) {
        let mut grid = app.world_mut().resource_mut::<crate::SimGrid>();
        let (w, h) = (grid.0.width(), grid.0.height());
        let floor = h * 366 / 540;
        let col = w * 180 / 960; // x = -300
        let rect = (col - 10, floor - rows, col + 10, floor);
        grid.0.fill_rect(rect.0, rect.1, rect.2, rect.3, cell);
        (FLOOR_TOP + rows as f32 * 960. / w as f32, rect)
    }

    /// La altura real, en el mundo, de la superficie de arena o ceniza en la columna de `x`: la
    /// simulación desmorona los montones, así que no se puede suponer la que se dibujó.
    fn heap_surface_at(app: &mut App, x: f32) -> f32 {
        let grid = &app.world().resource::<crate::SimGrid>().0;
        let (w, h) = (grid.width(), grid.height());
        let col = ((x + SCENE.x / 2.) / SCENE.x * w as f32) as usize;
        let row = (0..h)
            .find(|&r| {
                matches!(
                    grid.get(col, r),
                    codex_sim::Cell::Sand | codex_sim::Cell::Ash
                )
            })
            .expect("había un montón");
        SCENE.y / 2. - row as f32 * SCENE.y / h as f32
    }

    /// Visto jugando (K-06): el hueso que cae sobre un montón de arena se apoya en su superficie,
    /// no lo atraviesa hasta el piso.
    #[test]
    fn a_bone_falling_on_a_sand_pile_rests_on_top_of_it() {
        let (mut app, _) = with_skeleton(400.);
        let (top, _) = pile(&mut app, codex_sim::Cell::Sand, 10);
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(-300., top + 120., 2.),
        ));
        let mut lowest = f32::MAX;
        for _ in 0..90 {
            app.update();
            lowest = lowest.min(loose_bone_at(&mut app).y);
        }
        let surface = heap_surface_at(&mut app, -300.);
        let at = loose_bone_at(&mut app);
        assert!(
            (at.y - (surface + BONE_REST_LIFT)).abs() < 4.,
            "tenía que quedar sobre la arena (y = {}), está en y = {}",
            surface + BONE_REST_LIFT,
            at.y
        );
        assert!(
            lowest > surface + BONE_REST_LIFT - 4.,
            "se hundió en la arena antes de apoyarse: llegó a y = {lowest}"
        );
    }

    /// Lo que dura un cuadro en estos tests: 50 ms.
    const TEST_FRAME_SECS: f32 = 0.05;

    /// Un Esqueleto con menos huesos, lejos del jugador, a la izquierda de la sala libre.
    fn skeleton_missing_a_bone(x: f32) -> App {
        let (mut app, player) = with_skeleton(x);
        put_player(&mut app, player, 420.);
        set_bones(&mut app, 3);
        app
    }

    /// Con las pausas, el hueso tiene que llegar desde el borde del alcance en unos 3 segundos
    /// (provisorio, lo que pidió Arturo): se recoge y lo cuenta el Esqueleto.
    #[test]
    fn a_loose_bone_hops_back_to_the_body_in_about_three_seconds() {
        let mut app = skeleton_missing_a_bone(-140.);
        drop_loose_bone(&mut app, -140. - FETCH_RANGE + 10.);
        let mut seconds = None;
        for frame in 0..600 {
            app.update();
            if count::<LooseBone>(&mut app) == 0 {
                seconds = Some(frame as f32 * TEST_FRAME_SECS);
                break;
            }
        }
        let seconds = seconds.expect("el hueso no llegó nunca");
        assert!((2.8..=4.5).contains(&seconds), "tardó {seconds} s");
        assert_eq!(bones_of(&mut app), 4, "y el Esqueleto lo recuperó");
    }

    /// Avanza dando saltitos: se despega del suelo, no se desliza.
    #[test]
    fn the_bone_leaves_the_floor_on_each_hop() {
        let mut app = skeleton_missing_a_bone(-140.);
        drop_loose_bone(&mut app, -300.);
        let mut airborne = 0;
        let mut landed = 0;
        let mut was_up = false;
        for _ in 0..90 {
            app.update();
            if count::<LooseBone>(&mut app) == 0 {
                break;
            }
            let up = loose_bone_at(&mut app).y > FLOOR_TOP + BONE_REST_LIFT + 3.;
            airborne += up as u32;
            landed += (was_up && !up) as u32;
            was_up = up;
        }
        assert!(airborne > 10, "no se despegó del suelo");
        assert!(landed >= 2, "tenía que dar más de un saltito: {landed}");
    }

    /// Salta hacia el lado del cuerpo, venga de donde venga.
    #[test]
    fn the_bone_hops_toward_the_body_from_either_side() {
        for side in [-1., 1.] {
            let mut app = calm_skeleton();
            set_bones(&mut app, 3);
            let body = skeleton(&mut app).1;
            drop_loose_bone(&mut app, body + side * 80.);
            let before = (loose_bone_at(&mut app).x - body).abs();
            run(&mut app, 10);
            let after = (loose_bone_at(&mut app).x - skeleton(&mut app).1).abs();
            assert!(after < before - 10., "lado {side}: {before} -> {after}");
        }
    }

    /// Con dos Esqueletos a los que les falta un hueso, va al más cercano.
    #[test]
    fn the_bone_hops_to_the_nearest_of_two_skeletons() {
        let mut app = calm_skeleton();
        let first = skeleton(&mut app).1;
        spawn_skeleton(&mut app.world_mut().commands(), first + 190.);
        run(&mut app, 2);
        {
            let world = app.world_mut();
            for mut s in world.query::<&mut Skeleton>().iter_mut(world) {
                s.bones = 3;
            }
        }
        // Más cerca del de la izquierda.
        drop_loose_bone(&mut app, first + 70.);
        let x = loose_bone_at(&mut app).x;
        run(&mut app, 8);
        assert!(
            loose_bone_at(&mut app).x < x - 10.,
            "fue hacia el lejano: {x} -> {}",
            loose_bone_at(&mut app).x
        );
    }

    /// Con todos los huesos puestos, el Esqueleto no necesita el suelto: queda donde está.
    #[test]
    fn a_bone_stays_put_if_the_skeleton_has_all_its_bones() {
        let (mut app, player) = with_skeleton(-140.);
        put_player(&mut app, player, 420.);
        drop_loose_bone(&mut app, -300.);
        run(&mut app, 120);
        assert_eq!(loose_bone_at(&mut app).x, -300.);
    }

    /// Un hueso más lejos que el alcance no va.
    #[test]
    fn a_bone_out_of_range_does_not_hop() {
        let mut app = skeleton_missing_a_bone(-140.);
        drop_loose_bone(&mut app, -140. - FETCH_RANGE - 50.);
        let x = loose_bone_at(&mut app).x;
        run(&mut app, 120);
        assert_eq!(loose_bone_at(&mut app).x, x);
    }

    /// Un hueso que ya está al alcance de la mano no sigue saltando en el lugar.
    #[test]
    fn a_bone_next_to_the_body_does_not_keep_hopping() {
        let mut app = skeleton_missing_a_bone(-140.);
        set_pose(&mut app, Pose::Crumbled(30.));
        drop_loose_bone(&mut app, -140. + 3.);
        run(&mut app, 60);
        assert!(loose_bone_at(&mut app).y <= FLOOR_TOP + BONE_REST_LIFT + 0.5);
    }

    /// Un hueso que cae muy rápido no se clava en el montón: se apoya en la superficie, sin pasar de
    /// largo aunque en un cuadro avance más que una celda.
    #[test]
    fn a_fast_falling_bone_does_not_dig_into_the_sand() {
        let (mut app, _) = with_skeleton(400.);
        let (top, _) = pile(&mut app, codex_sim::Cell::Sand, 14);
        app.world_mut().spawn((
            RoomObject,
            LooseBone {
                vy: -4000.,
                ..default()
            },
            Transform::from_xyz(-300., top + 200., 2.),
        ));
        let mut lowest = f32::MAX;
        for _ in 0..60 {
            app.update();
            lowest = lowest.min(loose_bone_at(&mut app).y);
        }
        let surface = heap_surface_at(&mut app, -300.);
        assert!(
            lowest > surface + BONE_REST_LIFT - 4.,
            "se clavó en la arena: llegó a y = {lowest}, la superficie pide y = {}",
            surface + BONE_REST_LIFT
        );
    }

    /// Lo mismo con ceniza.
    #[test]
    fn a_bone_falling_on_an_ash_pile_rests_on_top_of_it() {
        let (mut app, _) = with_skeleton(400.);
        let (top, _) = pile(&mut app, codex_sim::Cell::Ash, 6);
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(-300., top + 80., 2.),
        ));
        run(&mut app, 90);
        let at = loose_bone_at(&mut app);
        assert!((at.y - (top + BONE_REST_LIFT)).abs() < 4., "y = {}", at.y);
    }

    /// Un hueso que queda metido en la arena (lo frenó un montón) sube a la superficie.
    #[test]
    fn a_bone_buried_in_sand_comes_up_to_the_surface() {
        let (mut app, _) = with_skeleton(400.);
        let (top, _) = pile(&mut app, codex_sim::Cell::Sand, 12);
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(-300., top - 15., 2.),
        ));
        run(&mut app, 60);
        let surface = heap_surface_at(&mut app, -300.);
        let at = loose_bone_at(&mut app);
        assert!(
            at.y > FLOOR_TOP + BONE_REST_LIFT + 6.,
            "seguía enterrado en el montón: y = {}",
            at.y
        );
        assert!(
            (at.y - (surface + BONE_REST_LIFT)).abs() < 4.,
            "tenía que salir a la superficie (y = {}), está en y = {}",
            surface + BONE_REST_LIFT,
            at.y
        );
    }

    /// Si se va la arena que lo sostenía, el hueso vuelve a caer hasta el piso.
    #[test]
    fn a_bone_on_sand_falls_again_if_the_sand_goes() {
        let (mut app, _) = with_skeleton(400.);
        let (top, rect) = pile(&mut app, codex_sim::Cell::Sand, 10);
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(-300., top + 60., 2.),
        ));
        run(&mut app, 90);
        app.world_mut()
            .resource_mut::<crate::SimGrid>()
            .0
            .fill_rect(rect.0, rect.1, rect.2, rect.3, codex_sim::Cell::Empty);
        run(&mut app, 90);
        let at = loose_bone_at(&mut app);
        assert!(
            (at.y - (FLOOR_TOP + BONE_REST_LIFT)).abs() < 4.,
            "y = {}",
            at.y
        );
    }

    /// A un costado del montón no hay nada que lo sostenga: cae al piso.
    #[test]
    fn a_bone_beside_a_sand_pile_falls_to_the_floor() {
        let (mut app, _) = with_skeleton(400.);
        pile(&mut app, codex_sim::Cell::Sand, 10);
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(-200., FLOOR_TOP + 120., 2.),
        ));
        run(&mut app, 90);
        let at = loose_bone_at(&mut app);
        assert!(
            (at.y - (FLOOR_TOP + BONE_REST_LIFT)).abs() < 4.,
            "y = {}",
            at.y
        );
    }

    /// El hueso cae, no aparece de golpe en el suelo: al primer cuadro sigue en el aire.
    #[test]
    fn a_loose_bone_falls_instead_of_jumping_to_the_floor() {
        let (mut app, _) = with_skeleton(400.);
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(-250., FLOOR_TOP + 200., 2.),
        ));
        app.update();
        let at = loose_bone_at(&mut app);
        assert!(at.y > FLOOR_TOP + BONE_REST_LIFT + 20., "y = {}", at.y);
    }

    /// Sobre el pedestal, se apoya en el pedestal y no baja hasta el piso.
    #[test]
    fn a_bone_over_the_pedestal_rests_on_the_pedestal() {
        let (mut app, _) = with_skeleton(400.);
        let x = crate::PEDESTAL_SPAN.1 - 10.;
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(x, FLOOR_TOP + 200., 2.),
        ));
        run(&mut app, 60);
        let at = loose_bone_at(&mut app);
        assert!(
            (at.y - (crate::PEDESTAL_TOP + BONE_REST_LIFT)).abs() < 1.,
            "y = {}",
            at.y
        );
    }

    /// Si lo que sostiene al hueso desaparece (una caja que se rompe), vuelve a caer.
    #[test]
    fn a_bone_resting_on_a_crate_falls_again_if_the_crate_disappears() {
        let (mut app, _) = with_skeleton(400.);
        let crate_ = app
            .world_mut()
            .spawn((
                Solid,
                Collider {
                    half: Vec2::splat(30.),
                },
                Transform::from_xyz(-250., FLOOR_TOP + 30., 1.),
            ))
            .id();
        app.world_mut().spawn((
            RoomObject,
            LooseBone::default(),
            Transform::from_xyz(-250., FLOOR_TOP + 120., 2.),
        ));
        run(&mut app, 60);
        let on_top = loose_bone_at(&mut app).y;
        assert!(
            (on_top - (FLOOR_TOP + 60. + BONE_REST_LIFT)).abs() < 1.,
            "{on_top}"
        );
        app.world_mut().entity_mut(crate_).despawn();
        run(&mut app, 60);
        let fallen = loose_bone_at(&mut app).y;
        assert!(
            (fallen - (FLOOR_TOP + BONE_REST_LIFT)).abs() < 1.,
            "{fallen}"
        );
    }

    /// Un hueso frenado por la arena queda en el suelo, del lado de donde venía.
    #[test]
    fn a_bone_stopped_by_sand_stays_on_the_floor_before_it() {
        let (mut app, _) = with_skeleton(400.);
        {
            let mut grid = app.world_mut().resource_mut::<crate::SimGrid>();
            let (w, h) = (grid.0.width(), grid.0.height());
            let floor = h * 366 / 540;
            let col = w * 180 / 960; // x = -300
            grid.0.fill_rect(
                col,
                floor.saturating_sub(40),
                col + 3,
                floor,
                codex_sim::Cell::Sand,
            );
        }
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::new(-300., 0.),
                quarters: 1,
            },
            Transform::from_xyz(-250., FLOOR_TOP + 60., 2.),
        ));
        run(&mut app, 40);
        assert_eq!(count::<Bone>(&mut app), 0);
        assert_eq!(count::<LooseBone>(&mut app), 1, "quedó suelto");
        let world = app.world_mut();
        let x = world
            .query_filtered::<&Transform, With<LooseBone>>()
            .single(world)
            .unwrap()
            .translation
            .x;
        assert!(x > -300., "del lado de donde venía, no del otro: {x}");
    }

    /// Un hueso que choca con un sólido queda suelto, no dentro de él.
    #[test]
    fn a_bone_that_hits_a_solid_drops_beside_it() {
        let (mut app, _) = with_skeleton(400.);
        app.world_mut().spawn((
            Solid,
            Collider {
                half: Vec2::new(20., 60.),
            },
            Transform::from_xyz(-250., FLOOR_TOP + 60., 1.),
        ));
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::new(-300., 0.),
                quarters: 1,
            },
            Transform::from_xyz(-150., FLOOR_TOP + 60., 2.),
        ));
        run(&mut app, 40);
        assert_eq!(count::<LooseBone>(&mut app), 1);
        let world = app.world_mut();
        let x = world
            .query_filtered::<&Transform, With<LooseBone>>()
            .single(world)
            .unwrap()
            .translation
            .x;
        assert!(x > -230., "no quedó metido en el sólido: {x}");
    }

    #[test]
    fn a_wall_of_sand_stops_the_bone() {
        let (mut app, _) = with_skeleton(400.);
        {
            let mut grid = app.world_mut().resource_mut::<crate::SimGrid>();
            let (w, h) = (grid.0.width(), grid.0.height());
            let floor = h * 366 / 540;
            let col = w * 180 / 960; // x = -300
            grid.0.fill_rect(
                col,
                floor.saturating_sub(40),
                col + 3,
                floor,
                codex_sim::Cell::Sand,
            );
        }
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::new(-300., 0.),
                quarters: 1,
            },
            Transform::from_xyz(-250., FLOOR_TOP + 60., 2.),
        ));
        let mut leftmost = f32::MAX;
        for _ in 0..40 {
            app.update();
            let world = app.world_mut();
            for t in world.query_filtered::<&Transform, With<Bone>>().iter(world) {
                leftmost = leftmost.min(t.translation.x);
            }
        }
        assert!(leftmost > -310., "pasó la arena: llegó a x = {leftmost}");
        let world = app.world_mut();
        assert_eq!(
            world.query::<&Bone>().iter(world).count(),
            0,
            "sigue en el aire"
        );
    }

    /// Bajo el agua el hueso pierde velocidad lateral sin invertirla y cae más rápido que en el aire.
    #[test]
    fn under_water_the_bone_is_slow_and_heavy() {
        let mut vel = Vec2::new(-260., 200.);
        for _ in 0..30 {
            vel = water_step(vel, 1. / 60.);
        }
        assert!(vel.x < 0. && vel.x.abs() < 260. * 0.2, "x = {}", vel.x);
        assert!(vel.y < 0., "no cae: y = {}", vel.y);
        assert!(vel.y >= -BONE_SINK, "cae sin tope: y = {}", vel.y);
    }

    /// Entrando al agua desde afuera, el hueso se frena y no cruza el estanque.
    #[test]
    fn water_slows_the_bone_down_and_sinks_it() {
        let (mut app, _) = with_skeleton(400.);
        {
            let mut grid = app.world_mut().resource_mut::<crate::SimGrid>();
            let (w, h) = (grid.0.width(), grid.0.height());
            let floor = h * 366 / 540;
            // Un estanque de unos 60 px de ancho entre x = -330 y x = -270.
            let (x0, x1) = (w * 150 / 960, w * 210 / 960);
            grid.0.fill_rect(
                x0,
                floor.saturating_sub(40),
                x1,
                floor,
                codex_sim::Cell::Water,
            );
        }
        app.world_mut().spawn((
            RoomObject,
            Bone {
                vel: Vec2::new(-300., 0.),
                quarters: 1,
            },
            Transform::from_xyz(-250., FLOOR_TOP + 60., 2.),
        ));
        let mut leftmost = f32::MAX;
        for _ in 0..60 {
            app.update();
            let world = app.world_mut();
            for t in world.query_filtered::<&Transform, With<Bone>>().iter(world) {
                leftmost = leftmost.min(t.translation.x);
            }
        }
        // Sin agua llega a x = -340 o más; con agua se frena dentro del estanque (-330 a -270).
        assert!(
            leftmost > -335.,
            "el agua no lo frenó: llegó a x = {leftmost}"
        );
    }

    /// F8 no apila los esqueletos: cada uno aparece más lejos que el anterior.
    #[test]
    fn the_test_key_spreads_the_skeletons_out() {
        let spots: Vec<f32> = (0..4).map(|n| test_spot(-400., n)).collect();
        for pair in spots.windows(2) {
            assert!((pair[1] - pair[0]).abs() >= 60., "apilados: {spots:?}");
        }
    }

    /// Cada esqueleto lanza su hueso: con dos, hay dos huesos en el aire a la vez. (Que al jugador
    /// le llegue un solo golpe por vez es el período sin daño, no un descuido del Esqueleto.)
    #[test]
    fn every_skeleton_throws_its_own_bone() {
        let (mut app, player) = with_skeleton(-140.);
        {
            let world = app.world_mut();
            let mut commands = world.commands();
            spawn_skeleton(&mut commands, -190.);
            world.flush();
        }
        put_player(&mut app, player, -440.);
        let mut most = 0;
        for _ in 0..80 {
            app.update();
            let world = app.world_mut();
            most = most.max(world.query::<&Bone>().iter(world).count());
        }
        assert!(most >= 2, "solo hubo {most} hueso(s) a la vez");
    }

    /// D-189: una patada lo desarma, sin quitarle vida; a la pila ya desarmada no le hace nada.
    #[test]
    fn a_kick_crumbles_it_without_hurting_it() {
        let (mut app, player) = with_skeleton(-200.);
        put_player(&mut app, player, -440.);
        let e = skeleton_entity(&mut app);
        let before = quarters(&mut app, e);
        assert!(matches!(skeleton(&mut app).0, Pose::Idle));
        app.world_mut().write_message(crate::kick::PlayerKick {
            from: Vec2::new(-200. - 18. - 20., FLOOR_TOP + 43.5),
            dir: 1.,
            charged: false,
        });
        run(&mut app, 3);
        assert!(
            matches!(skeleton(&mut app).0, Pose::Crumbled(_)),
            "no se desarmó"
        );
        assert_eq!(quarters(&mut app, e), before, "le quitó vida");
    }

    /// Quedarse parado sobre la pila la deja en la pila (no clavada en el primer cuadro de la caída
    /// hasta salir de encima), y al salir cuenta el descanso completo antes de rearmarse.
    #[test]
    fn standing_on_the_pile_keeps_it_a_pile_not_the_first_falling_frame() {
        let (mut app, player) = with_skeleton(-200.);
        drop_player_onto(&mut app, player, -200., 140.);
        run(&mut app, 40);
        assert!(matches!(skeleton(&mut app).0, Pose::Crumbled(_)));
        // Parado sobre la pila, un buen rato.
        for _ in 0..200 {
            put_player(&mut app, player, -200.);
            app.world_mut().get_mut::<Velocity>(player).unwrap().0 = Vec2::ZERO;
            app.update();
            match skeleton(&mut app).0 {
                Pose::Crumbled(left) => assert!(
                    left <= CRUMBLE_SECS + 1e-3,
                    "volvió a la caída: le quedan {left}"
                ),
                other => panic!("dejó de ser pila: {other:?}"),
            }
        }
        // Al salir de encima rearma después del descanso, no antes.
        put_player(&mut app, player, -440.);
        run(&mut app, ((CRUMBLE_SECS - 1.) / 0.05) as usize);
        assert!(
            matches!(skeleton(&mut app).0, Pose::Crumbled(_)),
            "se rearmó antes de tiempo"
        );
        run(&mut app, (2. / 0.05) as usize);
        assert!(
            !matches!(skeleton(&mut app).0, Pose::Crumbled(_)),
            "no se rearmó"
        );
    }

    /// En el aire (cada impulso al cavar, un escalón, una caída) muestra el dibujo del salto; en el
    /// piso, no.
    #[test]
    fn it_shows_the_jumping_drawing_only_while_airborne() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<TextureAtlasLayout>>()
            .add_systems(Startup, load_sheets)
            .add_systems(Update, show);
        app.update();
        let jumping = app
            .world()
            .resource::<SkeletonSheets>()
            .jumping
            .image
            .clone();
        let mut seen: Vec<Entity> = Vec::new();
        let mut spawn = |grounded: bool| {
            let mut commands = app.world_mut().commands();
            spawn_skeleton(&mut commands, 0.);
            app.world_mut().flush();
            let world = app.world_mut();
            let e = world
                .query_filtered::<Entity, With<Skeleton>>()
                .iter(world)
                .find(|e| !seen.contains(e))
                .expect("un Esqueleto nuevo");
            seen.push(e);
            world.entity_mut(e).insert(Grounded(grounded));
            e
        };
        let (in_air, on_floor) = (spawn(false), spawn(true));
        app.update();
        assert_eq!(app.world().get::<Sprite>(in_air).unwrap().image, jumping);
        assert_ne!(app.world().get::<Sprite>(on_floor).unwrap().image, jumping);
    }
}
