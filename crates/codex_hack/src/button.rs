//! Pulsar el botón del jugador con `E` y mostrar qué pasó.
//!
//! `E` emite `ControlPressed { id }`. Si algo del mundo responde con `ControlHandled` del
//! mismo `id`, el botón parpadea en menta; si no, el resultado es `NoEffect`: parpadea en el
//! color de fallo y la pista muestra `<id>: NoEffect` unos segundos.

use crate::{
    HackMode,
    editor::{BUTTON_COLOR, Created, LastMessage, LastResult, shown_id},
    pulse::{spawn_pulse, surface_path},
};
use bevy::{ecs::system::SystemParam, prelude::*};
use codex_core::{
    CodeResult, Collider, ControlHandled, ControlPressed, Happened, Inspectable, Listens, Player,
    Solid,
};

/// Distancia máxima, en píxeles de mundo, del jugador al botón para pulsarlo. Valor provisional.
pub(crate) const PRESS_RADIUS: f32 = 80.;

/// Fotogramas que se espera la respuesta antes de decidir. El sistema del mundo puede leer
/// el `ControlPressed` un fotograma después de escrito y responder recién ahí.
const PRESS_RESOLVE_FRAMES: u32 = 2;

/// Duración del parpadeo del botón, en segundos.
const FLASH_SECS: f32 = 0.25;

/// Duración del aviso en la pista, en segundos.
const NOTICE_SECS: f32 = 2.;

/// Parpadeo de éxito: menta `#b8e3cb`.
pub(crate) const SUCCESS_COLOR: Color = Color::srgb_u8(0xb8, 0xe3, 0xcb);

/// Parpadeo de fallo: `#9d4834`.
pub(crate) const FAILURE_COLOR: Color = Color::srgb_u8(0x9d, 0x48, 0x34);

/// Pulsación emitida que todavía espera respuesta.
struct PendingPress {
    /// El botón que se pulsó: es el que parpadea al resolverse.
    entity: Entity,
    id: String,
    handled: bool,
    frames: u32,
}

/// La pulsación pendiente, si hay una. Mientras exista, otra `E` no emite nada.
#[derive(Resource, Default)]
struct Pending(Option<PendingPress>);

/// Texto temporal que la pista muestra en lugar del objeto marcado.
#[derive(Resource, Default)]
pub(crate) struct Notice(pub Option<(String, Timer)>);

/// El botón está parpadeando; al terminar el `Timer` vuelve a su color.
#[derive(Component)]
struct Flash(Timer);

pub(crate) struct ButtonPlugin;

impl Plugin for ButtonPlugin {
    fn build(&self, app: &mut App) {
        // `add_message` no duplica nada si el mundo ya los registró.
        app.add_message::<ControlPressed>()
            .add_message::<ControlHandled>()
            .add_message::<Happened>()
            .init_resource::<Pending>()
            .init_resource::<Notice>()
            .add_systems(
                Update,
                (
                    tick_flash,
                    tick_notice,
                    // Primero se recoge y se resuelve lo pendiente, después se pulsa: así el
                    // fotograma de la pulsación no cuenta y la respuesta tiene dos fotogramas
                    // enteros para llegar.
                    (
                        collect_handled,
                        resolve_press,
                        press_button.run_if(
                            |mode: Res<HackMode>, sim: Res<codex_core::Simulation>| {
                                *mode == HackMode::Closed && *sim == codex_core::Simulation::Running
                            },
                        ),
                    )
                        .chain(),
                )
                    .chain(),
            );
    }
}

/// El botón al que apunta el jugador: entre los que están a `PRESS_RADIUS` o menos, el más
/// cercano en horizontal; con la misma distancia (una pila de botones), el más reciente. No se
/// mide la altura: los botones apilados quedan a distinta altura y el jugador los atraviesa.
/// `candidates` son ternas (botón, posición, número de orden de creación).
pub(crate) fn nearest_pressable(
    player: Vec2,
    candidates: &[(Entity, Vec2, u32)],
) -> Option<Entity> {
    candidates
        .iter()
        .filter(|(_, position, _)| player.distance(*position) <= PRESS_RADIUS)
        .min_by(|a, b| {
            let (dx_a, dx_b) = ((a.1.x - player.x).abs(), (b.1.x - player.x).abs());
            dx_a.total_cmp(&dx_b)
                .then(b.2.cmp(&a.2))
                .then(a.0.index().cmp(&b.0.index()))
        })
        .map(|(entity, _, _)| *entity)
}

/// Con `E` recién pulsada y sin otra pulsación pendiente, emite `ControlPressed` con el `id`
/// del botón más cercano a `PRESS_RADIUS` o menos y la guarda como pendiente. Un `div` no se
/// pulsa.
fn press_button(
    keys: Res<ButtonInput<KeyCode>>,
    mut pending: ResMut<Pending>,
    player: Query<&Transform, With<Player>>,
    created: Query<(Entity, &Transform, &Inspectable, &Created)>,
    mut pressed: MessageWriter<ControlPressed>,
) {
    if !keys.just_pressed(KeyCode::KeyE) || pending.0.is_some() {
        return;
    }
    let Ok(player) = player.single() else {
        return;
    };
    let candidates: Vec<(Entity, Vec2, u32)> = created
        .iter()
        .filter(|(_, _, _, created)| created.kind.pressable())
        .map(|(entity, transform, _, created)| {
            (entity, transform.translation.truncate(), created.serial)
        })
        .collect();
    let Some(entity) = nearest_pressable(player.translation.truncate(), &candidates) else {
        return;
    };
    let Ok((_, _, object, _)) = created.get(entity) else {
        return;
    };
    let id = object.id.to_string();
    pressed.write(ControlPressed { id: id.clone() });
    pending.0 = Some(PendingPress {
        entity,
        id,
        handled: false,
        frames: 0,
    });
}

/// Corre todos los fotogramas: un `Message` vive solo dos, así que la respuesta se acumula en
/// `Pending` en lugar de buscarla al final.
fn collect_handled(mut handled: MessageReader<ControlHandled>, mut pending: ResMut<Pending>) {
    for message in handled.read() {
        if let Some(press) = &mut pending.0
            && press.id == message.id
        {
            press.handled = true;
        }
    }
}

/// Cuenta los fotogramas de la pulsación pendiente y, al llegar a `PRESS_RESOLVE_FRAMES`,
/// aplica el resultado: parpadeo menta si alguien respondió; si no, `NoEffect`.
#[allow(clippy::too_many_arguments)]
fn resolve_press(
    mut commands: Commands,
    mut pending: ResMut<Pending>,
    mut last: ResMut<LastResult>,
    mut message: ResMut<LastMessage>,
    mut notice: ResMut<Notice>,
    mut happened: MessageWriter<Happened>,
    mut button: Query<(&mut Sprite, &Transform), With<Created>>,
    world: PulseWorld,
) {
    let Some(press) = &mut pending.0 else {
        return;
    };
    press.frames += 1;
    if press.frames < PRESS_RESOLVE_FRAMES {
        return;
    }
    let Some(press) = pending.0.take() else {
        return;
    };
    let color = if press.handled {
        // Un `NoEffect` viejo (aviso y resultado) ya no describe lo último que pasó.
        if notice.0.is_some() {
            notice.0 = None;
        }
        if last.0 == Some(CodeResult::NoEffect) {
            last.0 = None;
        }
        SUCCESS_COLOR
    } else {
        last.0 = Some(CodeResult::NoEffect);
        // El resultado nuevo ya no es el del intento que falló.
        message.0 = None;
        notice.0 = Some((
            format!("{}: NoEffect", shown_id(&press.id)),
            Timer::from_seconds(NOTICE_SECS, TimerMode::Once),
        ));
        happened.write(Happened::ButtonWithoutEffect {
            button: press.entity,
            id: press.id.clone(),
        });
        FAILURE_COLOR
    };
    // Si el botón desapareció mientras esperaba, el resultado vale igual, sin parpadeo ni pulso.
    if let Ok((mut sprite, transform)) = button.get_mut(press.entity) {
        sprite.color = color;
        let from = bottom(transform, Some(&*sprite));
        // El pulso recorre el piso hasta quien escucha ese id, aunque esté oculto (D-174). Si
        // alguien respondió pero ningún objeto dice escucharlo, no hay a dónde ir.
        if !press.handled {
            spawn_pulse(&mut commands, vec![from], color, None);
        } else if let Some((target, _, at, body)) =
            world.listeners.iter().find(|(_, l, ..)| l.0 == press.id)
        {
            // Ni el botón ni el destino son piso: el pulso sale de uno y llega al otro.
            let floor: Vec<Rect> = world
                .solids
                .iter()
                .filter(|(e, ..)| *e != press.entity && *e != target)
                .map(|(_, t, c)| Rect::from_center_half_size(t.translation.truncate(), c.half))
                .collect();
            let path = surface_path(from, bottom(at, body), &floor);
            spawn_pulse(&mut commands, path, color, Some(target));
        }
        commands
            .entity(press.entity)
            .insert(Flash(Timer::from_seconds(FLASH_SECS, TimerMode::Once)));
    }
}

/// Quien dice escuchar un `id`, con su posición y su cuerpo, si tiene.
type Listener = (
    Entity,
    &'static Listens,
    &'static Transform,
    Option<&'static Sprite>,
);

/// Lo sólido por donde camina el pulso: piso, pedestal, caja, botones creados.
type Walkable = (Entity, &'static Transform, &'static Collider);

/// Lo que el pulso necesita del mundo: quién escucha y por dónde se camina.
#[derive(SystemParam)]
struct PulseWorld<'w, 's> {
    listeners: Query<'w, 's, Listener, Without<Created>>,
    solids: Query<'w, 's, Walkable, (With<Solid>, Without<Player>)>,
}

/// El punto medio del borde de abajo de un objeto: según su sprite, o su centro si no tiene tamaño.
fn bottom(transform: &Transform, sprite: Option<&Sprite>) -> Vec2 {
    let half = sprite
        .and_then(|s| s.custom_size)
        .map_or(0., |size| size.y * transform.scale.y / 2.);
    transform.translation.truncate() - Vec2::new(0., half)
}

/// Al terminar el parpadeo, el botón vuelve a su color.
fn tick_flash(
    mut commands: Commands,
    time: Res<Time>,
    mut flashing: Query<(Entity, &mut Flash, &mut Sprite)>,
) {
    for (entity, mut flash, mut sprite) in &mut flashing {
        if flash.0.tick(time.delta()).is_finished() {
            sprite.color = BUTTON_COLOR;
            commands.entity(entity).remove::<Flash>();
        }
    }
}

/// Avanza el aviso sin marcarlo como cambiado; solo lo marca al vencer, así la pista no se
/// reescribe cada fotograma.
fn tick_notice(time: Res<Time>, mut notice: ResMut<Notice>) {
    let expired = notice
        .bypass_change_detection()
        .0
        .as_mut()
        .is_some_and(|(_, timer)| timer.tick(time.delta()).is_finished());
    if expired {
        notice.0 = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        HackMode, HackPlugin,
        editor::{BUTTON_COLOR, BUTTON_SIZE, Created, Kind, LastResult},
        input::InputLine,
        panel::Hint,
    };
    use bevy::{
        input::{
            ButtonState,
            keyboard::{Key, KeyboardInput},
        },
        time::TimeUpdateStrategy,
    };
    use codex_core::{
        CodeResult, ControlHandled, ControlPressed, Inspectable, Inspected, Player, Simulation,
    };
    use std::time::Duration;

    /// Ids que llegaron en `ControlPressed`, en orden.
    #[derive(Resource, Default)]
    struct Pressed(Vec<String>);

    fn record(mut pressed: MessageReader<ControlPressed>, mut log: ResMut<Pressed>) {
        log.0
            .extend(pressed.read().map(|control| control.id.clone()));
    }

    /// Hace de panel de luz: responde a `light-btn`, siempre, también ya encendido.
    fn listen(
        mut pressed: MessageReader<ControlPressed>,
        mut handled: MessageWriter<ControlHandled>,
    ) {
        for control in pressed.read() {
            if control.id == "light-btn" {
                handled.write(ControlHandled {
                    id: control.id.clone(),
                });
            }
        }
    }

    fn base_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                1. / 60.,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .init_resource::<Pressed>()
            .add_plugins(HackPlugin)
            .add_systems(Update, record);
        app.world_mut().spawn((
            Player,
            Transform::default(),
            Sprite::from_color(Color::WHITE, Vec2::new(36., 66.)),
        ));
        app.world_mut().spawn((
            Inspectable {
                id: "TEST_001".into(),
                material: "Madera",
                hardness: 25,
            },
            Inspected,
            Transform::from_xyz(100., 0., 0.),
        ));
        app
    }

    /// App con el botón del jugador a `position`. Con `listener`, algo del mundo responde a
    /// `light-btn`; se lo ordena en el peor caso: un fotograma tarde y después de
    /// `collect_handled`, así la respuesta recién se ve dos fotogramas después de pulsar.
    fn app_with_button(id: &str, position: Vec2, listener: bool) -> App {
        let mut app = base_app();
        if listener {
            app.add_systems(Update, listen.after(collect_handled).before(press_button));
        }
        app.world_mut().spawn((
            Created {
                kind: Kind::Button,
                serial: 0,
            },
            Inspectable {
                id: id.to_string().into(),
                material: "Interfaz",
                hardness: 0,
            },
            Sprite::from_color(BUTTON_COLOR, BUTTON_SIZE),
            Transform::from_translation(position.extend(0.5)),
        ));
        app.update();
        app
    }

    /// Un botón a la distancia a la que lo crea el editor.
    fn near() -> Vec2 {
        Vec2::new(48., -23.)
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

    fn updates(app: &mut App, frames: u32) {
        for _ in 0..frames {
            app.update();
        }
    }

    /// Pulsa `E` y deja pasar los fotogramas hasta que se resuelve.
    fn press_and_resolve(app: &mut App) {
        tap(app, KeyCode::KeyE);
        updates(app, PRESS_RESOLVE_FRAMES);
    }

    fn pressed(app: &App) -> Vec<String> {
        app.world().resource::<Pressed>().0.clone()
    }

    fn last(app: &App) -> Option<CodeResult> {
        app.world().resource::<LastResult>().0
    }

    fn notice(app: &App) -> Option<String> {
        app.world()
            .resource::<Notice>()
            .0
            .as_ref()
            .map(|(text, _)| text.clone())
    }

    fn button_color(app: &mut App) -> Color {
        let world = app.world_mut();
        world
            .query_filtered::<&Sprite, With<Created>>()
            .single(world)
            .unwrap()
            .color
    }

    fn is_flashing(app: &mut App) -> bool {
        let world = app.world_mut();
        world
            .query_filtered::<(), (With<Created>, With<Flash>)>()
            .single(world)
            .is_ok()
    }

    fn spawn_created(app: &mut App, kind: Kind, id: &str, position: Vec2) -> Entity {
        let size = kind.size();
        let serial = app.world().entities().len();
        app.world_mut()
            .spawn((
                Created { kind, serial },
                Inspectable {
                    id: id.to_string().into(),
                    material: "Interfaz",
                    hardness: 0,
                },
                Sprite::from_color(kind.color(), size),
                Transform::from_translation(position.extend(0.5)),
            ))
            .id()
    }

    fn color_of(app: &App, entity: Entity) -> Color {
        app.world().get::<Sprite>(entity).unwrap().color
    }

    fn hint(app: &mut App) -> String {
        let world = app.world_mut();
        world
            .query_filtered::<&Text, With<Hint>>()
            .single(world)
            .unwrap()
            .0
            .clone()
    }

    #[test]
    fn nearest_pressable_picks_the_closest_horizontally() {
        let near = Entity::from_raw_u32(1).unwrap();
        let far = Entity::from_raw_u32(2).unwrap();
        let candidates = [(far, Vec2::new(60., 0.), 5), (near, Vec2::new(10., 0.), 1)];
        assert_eq!(nearest_pressable(Vec2::ZERO, &candidates), Some(near));
    }

    #[test]
    fn nearest_pressable_ignores_out_of_range() {
        let e = Entity::from_raw_u32(1).unwrap();
        assert_eq!(
            nearest_pressable(Vec2::ZERO, &[(e, Vec2::new(PRESS_RADIUS + 1., 0.), 0)]),
            None
        );
        assert_eq!(
            nearest_pressable(Vec2::ZERO, &[(e, Vec2::new(PRESS_RADIUS, 0.), 0)]),
            Some(e)
        );
    }

    #[test]
    fn nearest_pressable_a_stack_picks_the_newest_not_the_closest_in_height() {
        // Tres botones en la misma x, a distinta altura; el jugador queda más cerca del
        // del medio. Gana el más reciente.
        let a = Entity::from_raw_u32(1).unwrap();
        let b = Entity::from_raw_u32(2).unwrap();
        let c = Entity::from_raw_u32(3).unwrap();
        let candidates = [
            (a, Vec2::new(48., -23.), 0),
            (b, Vec2::new(48., -3.), 1),
            (c, Vec2::new(48., 17.), 2),
        ];
        assert_eq!(nearest_pressable(Vec2::ZERO, &candidates), Some(c));
    }

    #[test]
    fn nearest_pressable_equal_serials_pick_the_lowest_entity() {
        let low = Entity::from_raw_u32(1).unwrap();
        let high = Entity::from_raw_u32(2).unwrap();
        let candidates = [(high, Vec2::new(0., 20.), 3), (low, Vec2::new(0., -20.), 3)];
        assert_eq!(nearest_pressable(Vec2::ZERO, &candidates), Some(low));
    }

    #[test]
    fn nearest_pressable_empty_is_none() {
        assert_eq!(nearest_pressable(Vec2::ZERO, &[]), None);
    }

    #[test]
    fn e_near_a_div_does_nothing() {
        let mut app = base_app();
        spawn_created(&mut app, Kind::Div, "d", Vec2::new(10., 0.));
        app.update();
        press_and_resolve(&mut app);
        assert!(pressed(&app).is_empty());
        assert_eq!(last(&app), None);
    }

    #[test]
    fn e_picks_the_closest_of_two_buttons() {
        let mut app = base_app();
        spawn_created(&mut app, Kind::Button, "far", Vec2::new(60., 0.));
        spawn_created(&mut app, Kind::Button, "near", Vec2::new(30., 0.));
        app.update();
        press_and_resolve(&mut app);
        assert_eq!(pressed(&app), ["near"]);
    }

    #[test]
    fn only_the_pressed_button_flashes() {
        let mut app = base_app();
        app.add_systems(Update, listen.after(collect_handled).before(press_button));
        let right = spawn_created(&mut app, Kind::Button, "light-btn", Vec2::new(30., 0.));
        let other = spawn_created(&mut app, Kind::Button, "other", Vec2::new(60., 0.));
        app.update();
        press_and_resolve(&mut app);
        assert_eq!(color_of(&app, right), SUCCESS_COLOR);
        assert_eq!(color_of(&app, other), BUTTON_COLOR);
    }

    #[derive(Resource, Default)]
    struct Told(Vec<Happened>);

    fn tell(mut happened: MessageReader<Happened>, mut told: ResMut<Told>) {
        told.0.extend(happened.read().cloned());
    }

    #[test]
    fn an_unanswered_press_reports_the_button_and_its_id() {
        let mut app = base_app();
        app.init_resource::<Told>().add_systems(Last, tell);
        let button = spawn_created(&mut app, Kind::Button, "lightbtn", Vec2::new(30., 0.));
        app.update();
        press_and_resolve(&mut app);
        assert_eq!(
            app.world().resource::<Told>().0,
            [Happened::ButtonWithoutEffect {
                button,
                id: "lightbtn".into()
            }]
        );
    }

    #[test]
    fn a_handled_press_reports_nothing() {
        let mut app = base_app();
        app.add_systems(Update, listen.after(collect_handled).before(press_button));
        app.init_resource::<Told>().add_systems(Last, tell);
        spawn_created(&mut app, Kind::Button, "light-btn", Vec2::new(30., 0.));
        app.update();
        press_and_resolve(&mut app);
        assert_eq!(app.world().resource::<Told>().0, []);
    }

    #[test]
    fn no_effect_flashes_the_pressed_button_not_another() {
        let mut app = base_app();
        let wrong = spawn_created(&mut app, Kind::Button, "lightbtn", Vec2::new(30., 0.));
        let other = spawn_created(&mut app, Kind::Button, "light-btn", Vec2::new(60., 0.));
        app.update();
        press_and_resolve(&mut app);
        assert_eq!(last(&app), Some(CodeResult::NoEffect));
        assert_eq!(color_of(&app, wrong), FAILURE_COLOR);
        assert_eq!(color_of(&app, other), BUTTON_COLOR);
    }

    #[test]
    fn a_successful_press_replaces_an_old_no_effect() {
        let mut app = base_app();
        app.add_systems(Update, listen.after(collect_handled).before(press_button));
        let wrong = spawn_created(&mut app, Kind::Button, "lightbtn", Vec2::new(30., 0.));
        spawn_created(&mut app, Kind::Button, "light-btn", Vec2::new(70., 0.));
        app.update();
        press_and_resolve(&mut app);
        assert_eq!(last(&app), Some(CodeResult::NoEffect));
        // Sin abrir el panel, se pulsa el botón correcto (el equivocado ya no está cerca).
        app.world_mut().despawn(wrong);
        press_and_resolve(&mut app);
        assert_eq!(pressed(&app), ["lightbtn", "light-btn"]);
        assert_eq!(last(&app), None, "el NoEffect viejo no describe lo último");
        assert_eq!(notice(&app), None);
    }

    #[test]
    fn same_id_buttons_both_work() {
        let mut app = base_app();
        app.add_systems(Update, listen.after(collect_handled).before(press_button));
        let first = spawn_created(&mut app, Kind::Button, "light-btn", Vec2::new(70., 0.));
        let second = spawn_created(&mut app, Kind::Button, "light-btn", Vec2::new(30., 0.));
        app.update();
        press_and_resolve(&mut app);
        assert_eq!(pressed(&app), ["light-btn"]);
        assert_eq!(color_of(&app, second), SUCCESS_COLOR);
        assert_eq!(color_of(&app, first), BUTTON_COLOR);
    }

    #[test]
    fn e_near_the_button_emits_control_pressed_with_its_id() {
        let mut app = app_with_button("light-btn", near(), true);
        tap(&mut app, KeyCode::KeyE);
        // `record` no está ordenado respecto de `press_button`: puede leer en el fotograma siguiente.
        app.update();
        assert_eq!(pressed(&app), ["light-btn"]);
    }

    #[test]
    fn e_does_nothing_while_the_world_is_paused() {
        let mut app = app_with_button("light-btn", near(), true);
        *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
        tap(&mut app, KeyCode::KeyE);
        app.update();
        assert!(pressed(&app).is_empty());
    }

    #[test]
    fn e_far_from_the_button_does_nothing() {
        let mut app = app_with_button("light-btn", Vec2::new(PRESS_RADIUS + 1., 0.), true);
        press_and_resolve(&mut app);
        assert!(pressed(&app).is_empty());
        assert_eq!(last(&app), None);
        assert_eq!(notice(&app), None);
        assert!(!is_flashing(&mut app));
        assert_eq!(button_color(&mut app), BUTTON_COLOR);
    }

    #[test]
    fn e_with_the_panel_open_types_and_does_not_press() {
        let mut app = app_with_button("light-btn", near(), true);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(*app.world().resource::<HackMode>(), HackMode::Open);
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyE,
            logical_key: Key::Character("e".into()),
            state: ButtonState::Pressed,
            text: Some("e".into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        press_and_resolve(&mut app);
        assert_eq!(app.world().resource::<InputLine>().0, "e");
        assert!(pressed(&app).is_empty());
        assert_eq!(last(&app), None);
        assert!(!is_flashing(&mut app));
    }

    #[test]
    fn a_handled_id_resolves_without_no_effect() {
        let mut app = app_with_button("light-btn", near(), true);
        app.world_mut().resource_mut::<LastResult>().0 = Some(CodeResult::Applied);
        tap(&mut app, KeyCode::KeyE);
        // Hasta `PRESS_RESOLVE_FRAMES` no se decide nada: la respuesta puede llegar tarde.
        updates(&mut app, PRESS_RESOLVE_FRAMES - 1);
        assert!(!is_flashing(&mut app));
        app.update();
        assert!(is_flashing(&mut app));
        assert_eq!(button_color(&mut app), SUCCESS_COLOR);
        assert_eq!(last(&app), Some(CodeResult::Applied));
        assert_eq!(notice(&app), None);
    }

    #[test]
    fn an_unhandled_id_resolves_to_no_effect() {
        let mut app = app_with_button("lightbtn", near(), false);
        press_and_resolve(&mut app);
        assert_eq!(pressed(&app), ["lightbtn"]);
        assert_eq!(last(&app), Some(CodeResult::NoEffect));
        assert!(is_flashing(&mut app));
        assert_eq!(button_color(&mut app), FAILURE_COLOR);
        assert_eq!(notice(&app).as_deref(), Some("lightbtn: NoEffect"));
        app.update();
        assert_eq!(hint(&mut app), "lightbtn: NoEffect");
    }

    #[test]
    fn no_effect_replaces_an_old_parser_message() {
        let mut app = app_with_button("lightbtn", near(), false);
        app.world_mut()
            .resource_mut::<crate::editor::LastMessage>()
            .0 = Some("HTML roto".to_string());
        press_and_resolve(&mut app);
        assert_eq!(last(&app), Some(CodeResult::NoEffect));
        assert_eq!(app.world().resource::<crate::editor::LastMessage>().0, None);
    }

    #[test]
    fn a_second_e_while_pending_is_ignored() {
        let mut app = app_with_button("lightbtn", near(), false);
        tap(&mut app, KeyCode::KeyE);
        tap(&mut app, KeyCode::KeyE);
        updates(&mut app, PRESS_RESOLVE_FRAMES);
        assert_eq!(pressed(&app), ["lightbtn"]);
        assert_eq!(last(&app), Some(CodeResult::NoEffect));
        // El segundo `E` no dejó una pulsación guardada que se resuelva después.
        app.world_mut().resource_mut::<LastResult>().0 = None;
        updates(&mut app, PRESS_RESOLVE_FRAMES + 1);
        assert_eq!(last(&app), None);
        assert_eq!(pressed(&app), ["lightbtn"]);
    }

    #[test]
    fn an_empty_or_spaced_id_gives_no_effect_without_panic() {
        for id in ["", "light btn", "  "] {
            let mut app = app_with_button(id, near(), true);
            press_and_resolve(&mut app);
            assert_eq!(pressed(&app), [id], "{id:?}");
            assert_eq!(last(&app), Some(CodeResult::NoEffect), "{id:?}");
            let shown = if id.is_empty() { "(sin id)" } else { id };
            assert_eq!(notice(&app), Some(format!("{shown}: NoEffect")), "{id:?}");
        }
    }

    #[test]
    fn the_notice_expires_and_the_hint_recovers() {
        let mut app = app_with_button("lightbtn", near(), false);
        let normal = hint(&mut app);
        assert!(normal.ends_with("    [TAB] Inspeccionar"), "{normal}");
        press_and_resolve(&mut app);
        app.update();
        assert_eq!(hint(&mut app), "lightbtn: NoEffect");
        // `Time<Virtual>` recorta cada paso a 0.25 s: se avanza de a 0.25 s.
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            250,
        )));
        updates(&mut app, 4);
        assert!(notice(&app).is_some());
        updates(&mut app, 6);
        assert_eq!(notice(&app), None);
        app.update();
        let world = app.world_mut();
        let marked = world
            .query_filtered::<&Inspectable, With<Inspected>>()
            .single(world)
            .unwrap()
            .id
            .to_string();
        assert_eq!(hint(&mut app), format!("{marked}    [TAB] Inspeccionar"));
        // El parpadeo también terminó y el botón recuperó su color.
        assert!(!is_flashing(&mut app));
        assert_eq!(button_color(&mut app), BUTTON_COLOR);
    }

    #[test]
    fn pressing_again_after_being_on_still_resolves_as_handled() {
        let mut app = app_with_button("light-btn", near(), true);
        for round in 0..3 {
            press_and_resolve(&mut app);
            assert_ne!(last(&app), Some(CodeResult::NoEffect), "pulsación {round}");
            assert_eq!(button_color(&mut app), SUCCESS_COLOR, "pulsación {round}");
            assert_eq!(notice(&app), None, "pulsación {round}");
        }
        assert_eq!(pressed(&app).len(), 3);
    }

    /// Algo del mundo que escucha `light-btn`, en `at`.
    /// Algo que escucha `light-btn`, de 20 × 40 con la base en `at`.
    fn listener_at(app: &mut App, at: Vec2) -> Entity {
        app.world_mut()
            .spawn((
                codex_core::Listens("light-btn".into()),
                Sprite::from_color(Color::WHITE, Vec2::new(20., 40.)),
                Transform::from_translation((at + Vec2::new(0., 20.)).extend(0.)),
            ))
            .id()
    }

    fn pulses(app: &mut App) -> Vec<crate::pulse::Pulse> {
        let world = app.world_mut();
        world
            .query::<&crate::pulse::Pulse>()
            .iter(world)
            .cloned()
            .collect()
    }

    /// El borde de abajo del botón de prueba.
    fn button_bottom() -> Vec2 {
        near() - Vec2::new(0., BUTTON_SIZE.y / 2.)
    }

    /// Fotogramas (a 1/60 s) para que el pulso que acaba de salir llegue.
    fn until_it_arrives(app: &mut App) {
        let pulse = &pulses(app)[0];
        updates(app, (pulse.duration() * 60.) as u32 + 3);
    }

    #[test]
    fn a_handled_press_sends_a_pulse_from_the_button_bottom_to_the_listener_base() {
        let mut app = app_with_button("light-btn", near(), true);
        let target = listener_at(&mut app, Vec2::new(-200., 0.));
        press_and_resolve(&mut app);
        let found = pulses(&mut app);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path.first(), Some(&button_bottom()));
        assert_eq!(found[0].path.last(), Some(&Vec2::new(-200., 0.)));
        assert_eq!(found[0].color, SUCCESS_COLOR);
        assert_eq!(found[0].target, Some(target));
    }

    #[test]
    fn the_pulse_follows_the_floor_over_a_solid_in_the_way() {
        let mut app = app_with_button("light-btn", near(), true);
        app.world_mut().spawn((
            codex_core::Solid,
            codex_core::Collider {
                half: Vec2::new(10., 20.),
            },
            Transform::from_xyz(-100., button_bottom().y + 20., 0.),
        ));
        listener_at(&mut app, Vec2::new(-200., button_bottom().y));
        press_and_resolve(&mut app);
        let path = &pulses(&mut app)[0].path;
        let top = button_bottom().y + 40.;
        assert!(path.iter().any(|p| p.y == top), "{path:?}");
    }

    #[test]
    fn a_wrong_id_pulse_fades_at_the_button() {
        let mut app = app_with_button("lightbtn", near(), true);
        listener_at(&mut app, Vec2::new(-200., 0.));
        press_and_resolve(&mut app);
        let found = pulses(&mut app);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].path, vec![button_bottom()]);
        assert_eq!(found[0].color, FAILURE_COLOR);
        assert_eq!(found[0].target, None);
    }

    #[test]
    fn handled_without_a_visible_listener_component_sends_no_pulse() {
        // Algo respondió, pero no hay ningún objeto con `Listens`: no hay a dónde ir.
        let mut app = app_with_button("light-btn", near(), true);
        press_and_resolve(&mut app);
        assert!(pulses(&mut app).is_empty());
    }

    #[test]
    fn the_pulse_disappears_when_it_arrives_and_lights_half_an_outline() {
        let mut app = app_with_button("light-btn", near(), true);
        let target = listener_at(&mut app, Vec2::new(-200., 0.));
        press_and_resolve(&mut app);
        assert_eq!(crate::scanner::half_ghosts_of(&mut app, target), 0);
        until_it_arrives(&mut app);
        assert!(pulses(&mut app).is_empty());
        assert_eq!(crate::scanner::half_ghosts_of(&mut app, target), 1);
    }

    #[test]
    fn a_wrong_id_lights_nothing() {
        let mut app = app_with_button("lightbtn", near(), true);
        let target = listener_at(&mut app, Vec2::new(-200., 0.));
        press_and_resolve(&mut app);
        updates(&mut app, (crate::pulse::PULSE_SECS * 60.) as u32 + 3);
        assert!(pulses(&mut app).is_empty());
        assert_eq!(crate::scanner::half_ghosts_of(&mut app, target), 0);
    }

    #[test]
    fn a_hidden_listener_stays_hidden_until_the_pulse_arrives_and_then_appears() {
        let mut app = app_with_button("light-btn", near(), true);
        let hidden = listener_at(&mut app, Vec2::new(-200., 0.));
        app.world_mut()
            .entity_mut(hidden)
            .insert((codex_core::Unscanned, Visibility::Hidden));
        press_and_resolve(&mut app);
        assert!(
            app.world()
                .entity(hidden)
                .contains::<codex_core::Unscanned>()
        );
        until_it_arrives(&mut app);
        let entity = app.world().entity(hidden);
        assert!(!entity.contains::<codex_core::Unscanned>());
        assert_eq!(entity.get::<Visibility>(), Some(&Visibility::Inherited));
    }

    #[test]
    fn a_listener_that_vanishes_mid_flight_is_harmless() {
        let mut app = app_with_button("light-btn", near(), true);
        let target = listener_at(&mut app, Vec2::new(-200., 0.));
        press_and_resolve(&mut app);
        let duration = pulses(&mut app)[0].duration();
        app.world_mut().entity_mut(target).despawn();
        updates(&mut app, (duration * 60.) as u32 + 3);
        assert!(pulses(&mut app).is_empty());
    }

    #[test]
    fn no_pulse_if_the_button_is_gone() {
        let mut app = app_with_button("light-btn", near(), true);
        listener_at(&mut app, Vec2::new(-200., 0.));
        tap(&mut app, KeyCode::KeyE);
        let world = app.world_mut();
        let button = world
            .query_filtered::<Entity, With<Created>>()
            .single(world)
            .unwrap();
        app.world_mut().entity_mut(button).despawn();
        updates(&mut app, PRESS_RESOLVE_FRAMES + 1);
        assert!(pulses(&mut app).is_empty());
    }
}
