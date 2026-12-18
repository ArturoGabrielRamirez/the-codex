//! Editor de HTML del Hacker Mode: con `Ctrl+Enter` se aplica la línea de entrada a la sala.
//!
//! El orden es siempre **validar, cobrar, crear**: [`decide`] valida y calcula el costo sin
//! tocar el mundo, y `apply_code` cobra y crea o reemplaza el único botón del jugador.

use std::borrow::Cow;

use crate::{HackMode, panel::InputLine};
use bevy::prelude::*;
use codex_core::{Collider, Inspectable, Player, Solid};
use codex_html::{CodeError, parse};

/// Resultado de aplicar código o de pulsar un control creado con código.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CodeResult {
    Applied,
    /// Lo produce la pulsación del botón (`button.rs`) cuando nadie la escucha.
    NoEffect,
    Unsupported,
    SyntaxError,
    Denied,
}

impl CodeResult {
    /// Nombre en inglés, tal cual, como se muestra en el panel.
    pub(crate) fn label(self) -> &'static str {
        match self {
            CodeResult::Applied => "Applied",
            CodeResult::NoEffect => "NoEffect",
            CodeResult::Unsupported => "Unsupported",
            CodeResult::SyntaxError => "SyntaxError",
            CodeResult::Denied => "Denied",
        }
    }
}

/// Energy provisional del jugador: base 10, sin recarga. Privada de `codex_hack`.
#[derive(Resource, Debug, PartialEq, Eq)]
pub(crate) struct Energy(pub u32);

impl Default for Energy {
    fn default() -> Self {
        Energy(10)
    }
}

/// Costo de crear un botón nuevo. Reemplazar el que ya existe es gratis.
pub(crate) const APPLY_COST: u32 = 1;

/// Último resultado de aplicar o pulsar. `None` hasta el primer intento.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct LastResult(pub Option<CodeResult>);

/// Por qué falló el último intento, en español (lo que dijo el parser). `None` si el
/// último intento salió bien o todavía no hubo ninguno.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct LastMessage(pub Option<String>);

/// Lo que se decidió al aplicar una línea, antes de tocar el mundo.
///
/// `result` es `None` para la línea vacía (o solo espacios): no es un error ni un éxito,
/// así que no cobra, no crea nada y deja `LastResult` como estaba.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Decision {
    pub result: Option<CodeResult>,
    pub button: Option<NewButton>,
    pub cost: u32,
    /// Explicación del rechazo, si la hay.
    pub message: Option<String>,
}

/// El botón que hay que crear o con el que hay que reemplazar el anterior.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct NewButton {
    pub id: String,
    // Todavía no se dibuja en el mundo; queda para cuando el botón muestre su texto.
    #[allow(dead_code)]
    pub text: String,
}

/// Valida `source`, después calcula el costo y por último qué crear. No entra en pánico
/// con ninguna entrada: todo lo que no es un `button` válido termina en un resultado.
pub(crate) fn decide(source: &str, energy: u32, has_button: bool) -> Decision {
    let refuse = |result, message: Option<String>| Decision {
        result: Some(result),
        button: None,
        cost: 0,
        message,
    };
    let elements = match parse(source) {
        Ok(elements) => elements,
        Err(CodeError::SyntaxError(message)) => {
            return refuse(CodeResult::SyntaxError, Some(message));
        }
        Err(CodeError::Unsupported(message)) => {
            return refuse(CodeResult::Unsupported, Some(message));
        }
    };
    // Una creación por aplicación.
    let element = match elements.as_slice() {
        [] => {
            return Decision {
                result: None,
                button: None,
                cost: 0,
                message: None,
            };
        }
        [element] if element.tag == "button" => element,
        _ => {
            return refuse(
                CodeResult::Unsupported,
                Some("Solo se puede crear un elemento por vez.".to_string()),
            );
        }
    };
    let cost = if has_button { 0 } else { APPLY_COST };
    if energy < cost {
        return refuse(
            CodeResult::Denied,
            Some("No alcanza la Energy para crear el botón.".to_string()),
        );
    }
    Decision {
        result: Some(CodeResult::Applied),
        button: Some(NewButton {
            id: element.attr("id").unwrap_or_default().to_string(),
            text: element.text.clone(),
        }),
        cost,
        message: None,
    }
}

/// El `id` tal como se muestra al jugador: uno vacío se ve como `(sin id)`.
pub(crate) fn shown_id(id: &str) -> &str {
    if id.is_empty() { "(sin id)" } else { id }
}

/// Marca el botón que el jugador creó con HTML. Hay uno solo por sala.
#[derive(Component)]
pub(crate) struct CreatedButton;

/// Distancia horizontal del centro del jugador al centro del botón. Valor provisional.
pub(crate) const BUTTON_DISTANCE: f32 = 48.;

/// Tamaño del botón en el mundo.
pub(crate) const BUTTON_SIZE: Vec2 = Vec2::new(40., 20.);

/// Color del botón: acento cálido `#ee9d53`.
pub(crate) const BUTTON_COLOR: Color = Color::srgb_u8(0xee, 0x9d, 0x53);

/// Altura del botón sobre el resto de la sala.
const BUTTON_Z: f32 = 0.5;

/// Altura de la base donde se apoya un botón centrado en `x`: la cara superior más alta,
/// entre las cajas sólidas bajo su ancho, que no pase de los pies del jugador (`feet`). Sin
/// ninguna, los pies. `solids` son pares (centro, mitad de la caja).
pub(crate) fn drop_base(feet: f32, x: f32, solids: &[(Vec2, Vec2)]) -> f32 {
    solids
        .iter()
        .filter(|(center, half)| (center.x - x).abs() < half.x + BUTTON_SIZE.x / 2.)
        .map(|(center, half)| center.y + half.y)
        .filter(|top| *top <= feet + 0.001)
        .reduce(f32::max)
        .unwrap_or(feet)
}

/// Centro del botón: delante del jugador según `facing`, apoyado en lo primero sólido que hay
/// debajo (o a la altura de los pies). No depende de si el jugador está saltando.
pub(crate) fn button_position(
    player_x: f32,
    feet: f32,
    facing: f32,
    solids: &[(Vec2, Vec2)],
) -> Vec2 {
    let side = if facing < 0. { -1. } else { 1. };
    let x = player_x + side * BUTTON_DISTANCE;
    Vec2::new(x, drop_base(feet, x, solids) + BUTTON_SIZE.y / 2.)
}

/// Hacia dónde mira el jugador: `1.` derecha, `-1.` izquierda. Sale del último movimiento horizontal.
#[derive(Resource, Debug, PartialEq)]
pub(crate) struct Facing(pub f32);

impl Default for Facing {
    fn default() -> Self {
        Facing(1.)
    }
}

pub(crate) struct EditorPlugin;

impl Plugin for EditorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Energy>()
            .init_resource::<LastResult>()
            .init_resource::<LastMessage>()
            .init_resource::<Facing>()
            .add_systems(
                Update,
                (
                    track_facing,
                    apply_code.run_if(|mode: Res<HackMode>| *mode == HackMode::Open),
                )
                    .chain(),
            );
    }
}

/// Compara la `x` del jugador con la del fotograma anterior. Quieto, conserva la dirección.
fn track_facing(
    player: Query<&Transform, With<Player>>,
    mut previous: Local<Option<f32>>,
    mut facing: ResMut<Facing>,
) {
    let Ok(transform) = player.single() else {
        *previous = None;
        return;
    };
    let x = transform.translation.x;
    if let Some(before) = previous.replace(x) {
        let next = if x > before {
            1.
        } else if x < before {
            -1.
        } else {
            return;
        };
        if facing.0 != next {
            facing.0 = next;
        }
    }
}

type WorldSolids = (With<Solid>, Without<Player>);
type ExistingButton = (With<CreatedButton>, Without<Player>, Without<Solid>);

/// Con `Ctrl+Enter` aplica la línea de entrada a la sala. Sin jugador no hace nada.
/// La línea no se vacía, así se puede corregir y volver a aplicar.
#[allow(clippy::too_many_arguments)]
fn apply_code(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    line: Res<InputLine>,
    facing: Res<Facing>,
    mut energy: ResMut<Energy>,
    mut last: ResMut<LastResult>,
    mut message: ResMut<LastMessage>,
    player: Query<(&Transform, &Sprite), With<Player>>,
    solids: Query<(&Transform, &Collider), WorldSolids>,
    mut buttons: Query<(&mut Inspectable, &mut Transform), ExistingButton>,
) {
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if !(ctrl && keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])) {
        return;
    }
    let Ok((transform, sprite)) = player.single() else {
        return;
    };
    let decision = decide(&line.0, energy.0, !buttons.is_empty());
    let Some(result) = decision.result else {
        return;
    };
    // Cobrar.
    energy.0 = energy.0.saturating_sub(decision.cost);
    last.0 = Some(result);
    message.0 = decision.message;
    // Crear o reemplazar.
    let Some(button) = decision.button else {
        return;
    };
    let id = Cow::Owned(button.id);
    // Sin `custom_size` (imagen sin tamaño fijo) los pies quedan a la altura del centro.
    let half_height = sprite
        .custom_size
        .map_or(0., |size| size.y * transform.scale.y / 2.);
    let feet = transform.translation.y - half_height;
    let solids: Vec<(Vec2, Vec2)> = solids
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.half))
        .collect();
    let position = button_position(transform.translation.x, feet, facing.0, &solids);
    if let Some((mut existing, mut at)) = buttons.iter_mut().next() {
        existing.id = id;
        at.translation.x = position.x;
        at.translation.y = position.y;
        return;
    }
    commands.spawn((
        CreatedButton,
        Inspectable {
            id,
            material: "Interfaz",
            hardness: 0,
        },
        Sprite::from_color(BUTTON_COLOR, BUTTON_SIZE),
        Transform::from_translation(position.extend(BUTTON_Z)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HackPlugin;
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };
    use codex_core::{Collider, Inspectable, Player, Simulation, Solid};
    use std::{any::TypeId, collections::HashSet};

    const SPEC_EXAMPLE: &str = "<button id=\"light-btn\">Luz</button>";

    // --- Pruebas puras ---

    #[test]
    fn decide_applies_a_valid_button_and_charges() {
        let decision = decide(SPEC_EXAMPLE, 10, false);
        assert_eq!(decision.result, Some(CodeResult::Applied));
        assert_eq!(decision.cost, 1);
        let button = decision.button.unwrap();
        assert_eq!(button.id, "light-btn");
        assert_eq!(button.text, "Luz");
    }

    #[test]
    fn decide_replacing_is_free() {
        let decision = decide(SPEC_EXAMPLE, 10, true);
        assert_eq!(decision.result, Some(CodeResult::Applied));
        assert_eq!(decision.cost, 0);
        assert!(decision.button.is_some());
    }

    #[test]
    fn decide_errors_never_charge() {
        for (source, expected) in [
            ("<div></div>", CodeResult::Unsupported),
            ("<button id=\"a\"", CodeResult::SyntaxError),
        ] {
            for has_button in [false, true] {
                let decision = decide(source, 10, has_button);
                assert_eq!(decision.result, Some(expected), "{source}");
                assert_eq!(decision.cost, 0, "{source}");
                assert!(decision.button.is_none(), "{source}");
            }
        }
    }

    #[test]
    fn decide_without_energy_is_denied() {
        let decision = decide(SPEC_EXAMPLE, 0, false);
        assert_eq!(decision.result, Some(CodeResult::Denied));
        assert_eq!(decision.cost, 0);
        assert!(decision.button.is_none());

        let decision = decide(SPEC_EXAMPLE, 0, true);
        assert_eq!(decision.result, Some(CodeResult::Applied));
        assert_eq!(decision.cost, 0);
        assert!(decision.button.is_some());
    }

    #[test]
    fn decide_blank_is_a_no_op() {
        for source in ["", "   "] {
            let decision = decide(source, 10, false);
            assert_eq!(decision.result, None);
            assert_eq!(decision.cost, 0);
            assert!(decision.button.is_none());
        }
    }

    #[test]
    fn decide_two_elements_is_unsupported() {
        let decision = decide("<button>a</button><button>b</button>", 10, false);
        assert_eq!(decision.result, Some(CodeResult::Unsupported));
        assert_eq!(decision.cost, 0);
        assert!(decision.button.is_none());
    }

    #[test]
    fn decide_does_not_panic_with_odd_input() {
        for source in [
            "<",
            ">",
            "</button>",
            "<button",
            "\"",
            "ñ<button>á</button>",
            "<!-- x -->",
        ] {
            let _ = decide(source, 10, false);
        }
    }

    #[test]
    fn labels_are_the_english_names() {
        assert_eq!(CodeResult::Applied.label(), "Applied");
        assert_eq!(CodeResult::NoEffect.label(), "NoEffect");
        assert_eq!(CodeResult::Unsupported.label(), "Unsupported");
        assert_eq!(CodeResult::SyntaxError.label(), "SyntaxError");
        assert_eq!(CodeResult::Denied.label(), "Denied");
    }

    #[test]
    fn button_position_goes_in_front_and_on_the_floor() {
        let right = button_position(0., -33., 1., &[]);
        assert_eq!(right.x, 48.);
        assert_eq!(right.y, -33. + BUTTON_SIZE.y / 2.);
        let left = button_position(0., -33., -1., &[]);
        assert_eq!(left.x, -48.);
        assert_eq!(left.y, right.y);
    }

    // --- Pruebas de ECS ---

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Simulation>()
            .add_plugins(HackPlugin);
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
            Transform::from_xyz(100., 0., 0.),
        ));
        app.update();
        app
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

    fn ctrl_enter(app: &mut App) {
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::ControlLeft);
            keys.press(KeyCode::Enter);
        }
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::ControlLeft);
        keys.release(KeyCode::Enter);
        keys.clear();
    }

    fn write_line(app: &mut App, text: &str) {
        app.world_mut().resource_mut::<InputLine>().0 = text.to_string();
    }

    /// Abre el panel, escribe la línea y la aplica con `Ctrl+Enter`.
    fn apply(app: &mut App, text: &str) {
        if *app.world().resource::<HackMode>() != HackMode::Open {
            tap(app, KeyCode::Tab);
        }
        write_line(app, text);
        ctrl_enter(app);
    }

    fn buttons(app: &mut App) -> Vec<(Entity, String, Vec3)> {
        let world = app.world_mut();
        world
            .query_filtered::<(Entity, &Inspectable, &Transform), With<CreatedButton>>()
            .iter(world)
            .map(|(e, i, t)| (e, i.id.to_string(), t.translation))
            .collect()
    }

    fn energy(app: &App) -> u32 {
        app.world().resource::<Energy>().0
    }

    fn last(app: &App) -> Option<CodeResult> {
        app.world().resource::<LastResult>().0
    }

    fn component_types(world: &World, entity: Entity) -> HashSet<TypeId> {
        world
            .inspect_entity(entity)
            .unwrap()
            .filter_map(|info| info.type_id())
            .collect()
    }

    #[test]
    fn ctrl_enter_creates_one_button_in_front_of_the_player() {
        let mut app = app();
        apply(&mut app, SPEC_EXAMPLE);
        let found = buttons(&mut app);
        assert_eq!(found.len(), 1);
        let (entity, id, pos) = &found[0];
        assert_eq!(id, "light-btn");
        assert_eq!(pos.x, 48.);
        assert_eq!(pos.y, -33. + BUTTON_SIZE.y / 2.);
        assert_eq!(pos.z, 0.5);
        assert_eq!(energy(&app), 9);
        assert_eq!(last(&app), Some(CodeResult::Applied));
        // `Collider` vive en `codex_world` y no se puede nombrar acá: se comprueba que el
        // botón no lleva nada más que lo que trae un botón recién creado, sin colisión.
        let world = app.world_mut();
        let reference = world
            .spawn((
                CreatedButton,
                Inspectable {
                    id: "ref".into(),
                    material: "Interfaz",
                    hardness: 0,
                },
                Sprite::from_color(BUTTON_COLOR, BUTTON_SIZE),
                Transform::default(),
            ))
            .id();
        assert_eq!(
            component_types(world, *entity),
            component_types(world, reference)
        );
        let inspectable = world.get::<Inspectable>(*entity).unwrap();
        assert_eq!(inspectable.material, "Interfaz");
        assert_eq!(inspectable.hardness, 0);
    }

    #[test]
    fn enter_alone_does_nothing() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        write_line(&mut app, SPEC_EXAMPLE);
        tap(&mut app, KeyCode::Enter);
        assert!(buttons(&mut app).is_empty());
        assert_eq!(energy(&app), 10);
        assert_eq!(last(&app), None);
    }

    #[test]
    fn applying_again_replaces_the_button_in_place_without_charging() {
        let mut app = app();
        apply(&mut app, SPEC_EXAMPLE);
        let (first, _, pos) = buttons(&mut app)[0].clone();
        apply(&mut app, "<button id=\"other\">Otro</button>");
        let found = buttons(&mut app);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, first);
        assert_eq!(found[0].1, "other");
        assert_eq!(found[0].2, pos);
        assert_eq!(energy(&app), 9);
    }

    #[test]
    fn errors_keep_the_previous_button_and_the_energy() {
        let mut app = app();
        apply(&mut app, SPEC_EXAMPLE);
        for (source, expected) in [
            ("<div></div>", CodeResult::Unsupported),
            ("<button id=\"a\"", CodeResult::SyntaxError),
        ] {
            apply(&mut app, source);
            assert_eq!(last(&app), Some(expected));
            let found = buttons(&mut app);
            assert_eq!(found.len(), 1);
            assert_eq!(found[0].1, "light-btn");
            assert_eq!(energy(&app), 9);
        }
        // La línea vacía no cambia nada, ni siquiera el último resultado.
        apply(&mut app, "");
        assert_eq!(last(&app), Some(CodeResult::SyntaxError));
        assert_eq!(buttons(&mut app)[0].1, "light-btn");
        assert_eq!(energy(&app), 9);
    }

    #[test]
    fn without_energy_creating_is_denied() {
        let mut app = app();
        app.world_mut().resource_mut::<Energy>().0 = 0;
        apply(&mut app, SPEC_EXAMPLE);
        assert_eq!(last(&app), Some(CodeResult::Denied));
        assert!(buttons(&mut app).is_empty());
        assert_eq!(energy(&app), 0);
    }

    #[test]
    fn facing_follows_the_last_horizontal_move() {
        let mut app = app();
        let world = app.world_mut();
        world
            .query_filtered::<&mut Transform, With<Player>>()
            .single_mut(world)
            .unwrap()
            .translation
            .x = -10.;
        app.update();
        apply(&mut app, SPEC_EXAMPLE);
        let found = buttons(&mut app);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].2.x, -10. - 48.);
    }

    #[test]
    fn applying_without_a_player_does_nothing() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        let world = app.world_mut();
        let player = world
            .query_filtered::<Entity, With<Player>>()
            .single(world)
            .unwrap();
        world.despawn(player);
        write_line(&mut app, SPEC_EXAMPLE);
        ctrl_enter(&mut app);
        assert!(buttons(&mut app).is_empty());
        assert_eq!(energy(&app), 10);
        assert_eq!(last(&app), None);
    }

    fn type_text(app: &mut App, text: &str) {
        for ch in text.chars() {
            let s = ch.to_string();
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::KeyA,
                logical_key: Key::Character(s.as_str().into()),
                state: ButtonState::Pressed,
                text: Some(s.as_str().into()),
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
        }
        app.update();
    }

    #[test]
    fn a_49_char_button_applies_fully() {
        const LONG: &str = "<button id=\"light-btn\" type=\"button\">Luz</button>";
        assert_eq!(LONG.chars().count(), 49);
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, LONG);
        assert_eq!(app.world().resource::<InputLine>().0, LONG);
        ctrl_enter(&mut app);
        assert_eq!(last(&app), Some(CodeResult::Applied));
        assert_eq!(buttons(&mut app)[0].1, "light-btn");
        assert_eq!(energy(&app), 9);
        // Aplicar no vacía la línea.
        assert_eq!(app.world().resource::<InputLine>().0, LONG);
    }

    #[test]
    fn a_line_over_80_chars_is_cut_without_panic_and_does_not_apply() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        type_text(&mut app, &format!("<button id=\"{}\">Luz</button>", "a".repeat(90)));
        assert_eq!(app.world().resource::<InputLine>().0.chars().count(), 80);
        ctrl_enter(&mut app);
        assert!(matches!(
            last(&app),
            Some(CodeResult::SyntaxError | CodeResult::Unsupported)
        ));
        assert!(buttons(&mut app).is_empty());
        assert_eq!(energy(&app), 10);
    }

    #[test]
    fn ctrl_enter_does_nothing_while_closed() {
        let mut app = app();
        // Se escribe la línea justo antes de `apply_code`, así lo único que lo frena es que el modo
        // esté cerrado.
        app.add_systems(
            Update,
            (|mut line: ResMut<InputLine>| line.0 = SPEC_EXAMPLE.to_string()).before(apply_code),
        );
        ctrl_enter(&mut app);
        assert_eq!(app.world().resource::<InputLine>().0, SPEC_EXAMPLE);
        assert!(buttons(&mut app).is_empty());
        assert_eq!(energy(&app), 10);
        assert_eq!(last(&app), None);
    }

    fn spawn_solid(app: &mut App, center: Vec2, half: Vec2) {
        app.world_mut().spawn((
            Solid,
            Collider { half },
            Transform::from_translation(center.extend(0.)),
        ));
    }

    fn move_player(app: &mut App, position: Vec2) {
        let world = app.world_mut();
        let mut transform = world
            .query_filtered::<&mut Transform, With<Player>>()
            .single_mut(world)
            .unwrap();
        transform.translation.x = position.x;
        transform.translation.y = position.y;
    }

    #[test]
    fn a_button_made_in_mid_air_drops_to_the_floor() {
        let mut app = app();
        // Piso con la cara superior en y = -33.
        spawn_solid(&mut app, Vec2::new(0., -43.), Vec2::new(500., 10.));
        move_player(&mut app, Vec2::new(0., 150.));
        app.update();
        apply(&mut app, SPEC_EXAMPLE);
        let pos = buttons(&mut app)[0].2;
        assert_eq!(pos.x, 48.);
        assert_eq!(pos.y, -33. + BUTTON_SIZE.y / 2.);
    }

    #[test]
    fn a_button_made_over_a_box_rests_on_the_box() {
        let mut app = app();
        spawn_solid(&mut app, Vec2::new(0., -43.), Vec2::new(500., 10.));
        // Caja con la cara superior en y = 7, justo donde cae el botón.
        spawn_solid(&mut app, Vec2::new(48., -13.), Vec2::new(20., 20.));
        move_player(&mut app, Vec2::new(0., 100.));
        app.update();
        apply(&mut app, SPEC_EXAMPLE);
        assert_eq!(buttons(&mut app)[0].2.y, 7. + BUTTON_SIZE.y / 2.);
    }

    #[test]
    fn replacing_moves_the_button_in_front_of_the_player_again() {
        let mut app = app();
        spawn_solid(&mut app, Vec2::new(0., -43.), Vec2::new(500., 10.));
        apply(&mut app, SPEC_EXAMPLE);
        let (first, _, _) = buttons(&mut app)[0].clone();
        move_player(&mut app, Vec2::new(-200., 150.));
        app.update();
        apply(&mut app, "<button id=\"other\">Otro</button>");
        let found = buttons(&mut app);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, first);
        assert_eq!(found[0].2.x, -200. - 48.);
        assert_eq!(found[0].2.y, -33. + BUTTON_SIZE.y / 2.);
        assert_eq!(energy(&app), 9);
    }

    #[test]
    fn drop_base_ignores_solids_above_the_feet_or_out_of_the_span() {
        let wide = (Vec2::new(0., -43.), Vec2::new(500., 10.)); // cara superior -33
        let tall = (Vec2::new(48., 40.), Vec2::new(20., 20.)); // cara superior 60, sobre los pies
        let far = (Vec2::new(300., -20.), Vec2::new(20., 20.)); // fuera del ancho del botón
        assert_eq!(drop_base(0., 48., &[wide, tall, far]), -33.);
        assert_eq!(drop_base(0., 48., &[]), 0.);
        assert_eq!(drop_base(100., 48., &[tall, wide]), 60.);
    }

    #[test]
    fn decide_keeps_the_parser_message_in_spanish() {
        let broken = decide("<button id=\"a\"", 10, false);
        assert_eq!(broken.result, Some(CodeResult::SyntaxError));
        assert!(broken.message.as_deref().is_some_and(|m| !m.is_empty()));
        let div = decide("<div></div>", 10, false);
        assert_eq!(div.result, Some(CodeResult::Unsupported));
        assert!(div.message.as_deref().is_some_and(|m| !m.is_empty()));
        let two = decide("<button>a</button><button>b</button>", 10, false);
        assert!(two.message.is_some());
        assert_eq!(decide(SPEC_EXAMPLE, 10, false).message, None);
    }

    #[test]
    fn the_message_follows_the_last_attempt_and_clears_on_success() {
        let mut app = app();
        apply(&mut app, "<div></div>");
        let message = app.world().resource::<LastMessage>().0.clone();
        assert!(message.is_some_and(|m| !m.is_empty()));
        apply(&mut app, "<button id=\"a\"");
        assert!(app.world().resource::<LastMessage>().0.is_some());
        apply(&mut app, SPEC_EXAMPLE);
        assert_eq!(app.world().resource::<LastMessage>().0, None);
        // La línea vacía no es un intento: no toca el mensaje.
        apply(&mut app, "<div></div>");
        apply(&mut app, "");
        assert!(app.world().resource::<LastMessage>().0.is_some());
    }

    #[test]
    fn numpad_enter_also_applies_with_ctrl() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        write_line(&mut app, SPEC_EXAMPLE);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::ControlLeft);
            keys.press(KeyCode::NumpadEnter);
        }
        app.update();
        assert_eq!(last(&app), Some(CodeResult::Applied));
        assert_eq!(buttons(&mut app).len(), 1);
    }
}
