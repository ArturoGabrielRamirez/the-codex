//! Revelar lo que `/scan` ubicó: `E` cerca de un objeto ubicado lo hace aparecer (D-153).
//!
//! La aparición es una materialización digital: el cuerpo parpadea hasta quedar firme y su
//! contorno hace un destello breve. Si hay un botón creado al alcance, `E` lo pulsa a él.

use crate::{
    HackMode,
    button::{PRESS_RADIUS, nearest_pressable},
    editor::Created,
    scanner::{Flash, Located},
};
use bevy::prelude::*;
use codex_core::{Player, Unscanned};

/// Cuánto dura cada paso del parpadeo, en segundos.
const STEP_SECONDS: f32 = 0.08;

/// Opacidad en cada paso: el cuerpo se prende y se apaga hasta quedar firme (0,48 s en total).
const FLICKER: [f32; 6] = [0., 0.7, 0.15, 0.9, 0.35, 1.];

/// Lo que dura el destello de contorno al aparecer, en segundos.
const REVEAL_FLASH_SECONDS: f32 = 0.5;

/// Lo que `/scan` ubicó y todavía no se reveló.
type LocatedAndHidden = (With<Unscanned>, With<Located>);

/// Objeto que está materializándose. Guarda su color de verdad para devolvérselo al final.
#[derive(Component)]
struct Materializing {
    age: f32,
    color: Color,
}

pub(crate) struct RevealPlugin;

impl Plugin for RevealPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                reveal_located.run_if(|mode: Res<HackMode>, sim: Res<codex_core::Simulation>| {
                    *mode == HackMode::Closed && *sim == codex_core::Simulation::Running
                }),
                materialize,
            )
                .chain(),
        );
    }
}

/// El objeto ubicado más cercano a `PRESS_RADIUS` o menos del jugador. A igual distancia gana
/// la entidad de menor índice, así el resultado no depende del orden de la consulta.
fn nearest_located(player: Vec2, candidates: &[(Entity, Vec2)]) -> Option<Entity> {
    candidates
        .iter()
        .map(|(entity, position)| (player.distance(*position), *entity))
        .filter(|(distance, _)| *distance <= PRESS_RADIUS)
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.index().cmp(&b.1.index())))
        .map(|(_, entity)| entity)
}

/// Con `E` y el modo cerrado, revela el objeto ubicado más cercano. Si un botón creado está al
/// alcance, `E` es suyo (`button.rs`) y esto no hace nada.
fn reveal_located(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    player: Query<&Transform, With<Player>>,
    located: Query<(Entity, &Transform, &Sprite), LocatedAndHidden>,
    buttons: Query<(Entity, &Transform, &Created)>,
) {
    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    let origin = player.translation.truncate();
    let pressable: Vec<(Entity, Vec2, u32)> = buttons
        .iter()
        .filter(|(.., created)| created.kind.pressable())
        .map(|(entity, transform, created)| {
            (entity, transform.translation.truncate(), created.serial)
        })
        .collect();
    if nearest_pressable(origin, &pressable).is_some() {
        return;
    }
    let candidates: Vec<(Entity, Vec2)> = located
        .iter()
        .map(|(entity, transform, _)| (entity, transform.translation.truncate()))
        .collect();
    let Some(target) = nearest_located(origin, &candidates) else {
        return;
    };
    let Ok((_, _, sprite)) = located.get(target) else {
        return;
    };
    reveal(&mut commands, target, sprite.color);
    commands.entity(target).insert(Flash(REVEAL_FLASH_SECONDS));
}

/// Hace aparecer un objeto oculto: deja de estar oculto y se materializa. Lo usan `E` sobre lo
/// ubicado y el pulso que llega a un mecanismo oculto (D-172). `color` es el de su cuerpo.
pub(crate) fn reveal(commands: &mut Commands, target: Entity, color: Color) {
    commands
        .entity(target)
        .remove::<(Unscanned, Located)>()
        .insert((Visibility::Inherited, Materializing { age: 0., color }));
}

/// Hace parpadear el cuerpo hasta que queda firme y le devuelve su color.
fn materialize(
    mut commands: Commands,
    time: Res<Time>,
    mut objects: Query<(Entity, &mut Materializing, &mut Sprite)>,
) {
    for (entity, mut body, mut sprite) in &mut objects {
        body.age += time.delta_secs();
        let step = (body.age / STEP_SECONDS) as usize;
        match FLICKER.get(step) {
            Some(opacity) => sprite.color = body.color.with_alpha(body.color.alpha() * opacity),
            None => {
                sprite.color = body.color;
                commands.entity(entity).remove::<Materializing>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_located_picks_the_closest_within_reach() {
        let a = Entity::from_raw_u32(1).unwrap();
        let b = Entity::from_raw_u32(2).unwrap();
        let items = [(a, Vec2::new(60., 0.)), (b, Vec2::new(30., 0.))];
        assert_eq!(nearest_located(Vec2::ZERO, &items), Some(b));
    }

    #[test]
    fn nearest_located_ignores_what_is_out_of_reach_and_keeps_the_boundary() {
        let a = Entity::from_raw_u32(1).unwrap();
        let b = Entity::from_raw_u32(2).unwrap();
        let items = [
            (a, Vec2::new(PRESS_RADIUS, 0.)),
            (b, Vec2::new(PRESS_RADIUS + 1., 0.)),
        ];
        assert_eq!(nearest_located(Vec2::ZERO, &items), Some(a));
        assert_eq!(nearest_located(Vec2::ZERO, &items[1..]), None);
    }

    #[test]
    fn nearest_located_on_a_tie_picks_the_lowest_entity() {
        let a = Entity::from_raw_u32(1).unwrap();
        let b = Entity::from_raw_u32(2).unwrap();
        let items = [(b, Vec2::new(40., 0.)), (a, Vec2::new(-40., 0.))];
        assert_eq!(nearest_located(Vec2::ZERO, &items), Some(a));
    }

    #[test]
    fn the_flicker_starts_dark_and_ends_solid() {
        assert_eq!(FLICKER.first(), Some(&0.));
        assert_eq!(FLICKER.last(), Some(&1.));
        assert!(FLICKER.iter().all(|o| (0. ..=1.).contains(o)));
    }

    mod running {
        use super::*;
        use crate::{
            HackPlugin,
            editor::{BUTTON_COLOR, Kind},
        };
        use bevy::time::TimeUpdateStrategy;
        use codex_core::{Inspectable, Inspected, Simulation};
        use std::time::Duration;

        const BODY: Color = Color::srgb(0.2, 0.4, 0.6);

        fn app() -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<Simulation>()
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                    100,
                )))
                .add_plugins(HackPlugin);
            app.world_mut().spawn((Player, Transform::default()));
            app.update();
            app
        }

        /// Un objeto oculto; con `located` ya lo ubicó un `/scan`.
        fn hidden(app: &mut App, x: f32, located: bool) -> Entity {
            let entity = app
                .world_mut()
                .spawn((
                    Inspectable {
                        id: "HIDDEN".into(),
                        material: "Circuito",
                        hardness: 10,
                    },
                    Unscanned,
                    Visibility::Hidden,
                    Sprite::from_color(BODY, Vec2::new(36., 54.)),
                    Transform::from_xyz(x, 0., 3.),
                ))
                .id();
            if located {
                app.world_mut().entity_mut(entity).insert(Located);
            }
            entity
        }

        fn tap(app: &mut App, key: KeyCode) {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(key);
            keys.clear();
        }

        fn run(app: &mut App, frames: usize) {
            for _ in 0..frames {
                app.update();
            }
        }

        fn revealed(app: &App, entity: Entity) -> bool {
            app.world().get::<Unscanned>(entity).is_none()
                && app.world().get::<Located>(entity).is_none()
                && app.world().get::<Visibility>(entity) == Some(&Visibility::Inherited)
        }

        #[test]
        fn e_near_a_located_object_reveals_it() {
            let mut app = app();
            let object = hidden(&mut app, 50., true);
            tap(&mut app, KeyCode::KeyE);
            assert!(revealed(&app, object));
        }

        #[test]
        fn e_does_not_reveal_while_the_world_is_paused() {
            let mut app = app();
            let object = hidden(&mut app, 50., true);
            *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
            tap(&mut app, KeyCode::KeyE);
            assert!(!revealed(&app, object));
        }

        #[test]
        fn e_near_an_object_nobody_scanned_does_nothing() {
            let mut app = app();
            let object = hidden(&mut app, 50., false);
            tap(&mut app, KeyCode::KeyE);
            assert!(!revealed(&app, object));
            assert!(app.world().get::<Unscanned>(object).is_some());
        }

        #[test]
        fn e_far_from_a_located_object_does_nothing() {
            let mut app = app();
            let object = hidden(&mut app, PRESS_RADIUS + 20., true);
            tap(&mut app, KeyCode::KeyE);
            assert!(!revealed(&app, object));
        }

        #[test]
        fn e_with_the_hacker_mode_open_does_not_reveal() {
            let mut app = app();
            let object = hidden(&mut app, 50., true);
            tap(&mut app, KeyCode::Tab);
            tap(&mut app, KeyCode::KeyE);
            assert!(!revealed(&app, object));
        }

        #[test]
        fn a_pressable_button_in_reach_gets_the_e_not_the_hidden_object() {
            let mut app = app();
            let object = hidden(&mut app, 50., true);
            app.world_mut().spawn((
                Created {
                    kind: Kind::Button,
                    serial: 1,
                },
                Inspectable {
                    id: "light-btn".into(),
                    material: "Interfaz",
                    hardness: 0,
                },
                Sprite::from_color(BUTTON_COLOR, Vec2::new(40., 20.)),
                Transform::from_xyz(-30., 0., 0.5),
            ));
            tap(&mut app, KeyCode::KeyE);
            assert!(!revealed(&app, object));
        }

        #[test]
        fn a_div_in_reach_does_not_take_the_e() {
            let mut app = app();
            let object = hidden(&mut app, 50., true);
            app.world_mut().spawn((
                Created {
                    kind: Kind::Div,
                    serial: 1,
                },
                Inspectable {
                    id: "box".into(),
                    material: "Estructura",
                    hardness: 0,
                },
                Sprite::from_color(BUTTON_COLOR, Vec2::new(48., 48.)),
                Transform::from_xyz(-30., 0., 0.5),
            ));
            tap(&mut app, KeyCode::KeyE);
            assert!(revealed(&app, object));
        }

        #[test]
        fn one_press_reveals_only_the_nearest() {
            let mut app = app();
            let near = hidden(&mut app, 30., true);
            let other = hidden(&mut app, 70., true);
            tap(&mut app, KeyCode::KeyE);
            assert!(revealed(&app, near));
            assert!(!revealed(&app, other));
        }

        #[test]
        fn the_body_flickers_in_and_ends_with_its_own_color() {
            let mut app = app();
            let object = hidden(&mut app, 50., true);
            tap(&mut app, KeyCode::KeyE);
            // Arranca apagado.
            let first = app.world().get::<Sprite>(object).unwrap().color.alpha();
            assert!(first < 1., "{first}");
            run(&mut app, 12);
            assert_eq!(app.world().get::<Sprite>(object).unwrap().color, BODY);
            assert!(app.world().get::<Materializing>(object).is_none());
        }

        #[test]
        fn the_reveal_flashes_the_outline_and_it_goes_out() {
            let mut app = app();
            let object = hidden(&mut app, 50., true);
            tap(&mut app, KeyCode::KeyE);
            run(&mut app, 2);
            assert!(app.world().get::<Flash>(object).is_some());
            run(&mut app, 12);
            assert!(app.world().get::<Flash>(object).is_none());
        }

        #[test]
        fn once_revealed_the_object_can_be_picked_by_the_scanner() {
            let mut app = app();
            let object = hidden(&mut app, 50., true);
            tap(&mut app, KeyCode::KeyE);
            run(&mut app, 3);
            assert!(app.world().get::<Inspected>(object).is_some());
        }
    }
}
