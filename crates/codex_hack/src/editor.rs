//! Editor de HTML del Hacker Mode: con `Ctrl+Enter` se aplica la línea de entrada a la sala.
//!
//! El orden es siempre **validar, cobrar, crear**: [`decide`] valida y calcula el costo sin
//! tocar el mundo, y `apply_code` cobra y crea un elemento nuevo (D-139): nada se reemplaza.

use std::borrow::Cow;

use crate::{
    HackMode,
    panel::{Caret, InputLine},
};
use bevy::prelude::*;
use codex_core::{
    CodeResult, Collider, DIV_DROPS, Fill, Hand, Happened, HtmlReveal, HtmlSource, Inspectable,
    Inspected, Inventory, Material, PhysicalBody, Player, PourMaterial, Solid, SpawnMaterial,
};
use codex_html::{CodeError, parse};

/// Energy provisional del jugador: base 10, sin recarga. Privada de `codex_hack`.
#[derive(Resource, Debug, PartialEq, Eq)]
pub(crate) struct Energy(pub u32);

impl Default for Energy {
    fn default() -> Self {
        Energy(10)
    }
}

/// Costo de crear un botón. Cada creación cuesta, también la que corrige un `id` equivocado.
pub(crate) const APPLY_COST: u32 = 1;

/// Energy que cuesta derramar un material con un `div` (`data-material`). Provisional (Q-126):
/// un `div` de 48×48 px llena unas 250 celdas de la grilla, y el material no sale de la nada.
pub(crate) const MATERIAL_COST: u32 = 3;

/// Tamaño del `div` en el mundo. Valor provisional, igual de alto que de ancho.
pub(crate) const DIV_SIZE: Vec2 = Vec2::new(48., 48.);

/// Cuerpo del `div` sin material: casi transparente, para que se note que no tiene cuerpo.
pub(crate) const DIV_COLOR: Color = Color::srgba_u8(60, 200, 140, 14);

/// Borde del `div` sin material: menta más brillante que el del Scanner, translúcido.
pub(crate) const EDGE_COLOR: Color = Color::srgba_u8(120, 240, 180, 150);

/// Borde del `div` cuando es el objeto marcado por el Scanner.
pub(crate) const EDGE_SELECTED_COLOR: Color = Color::srgba_u8(120, 240, 180, 255);

/// Grosor del borde del `div`, en píxeles de mundo.
const EDGE_PX: f32 = 2.;

/// Elemento sin cuerpo (un `div` sin material): se dibuja solo con su borde y el Scanner no
/// le pone su contorno de relleno.
#[derive(Component)]
pub(crate) struct Hollow;

/// Uno de los cuatro lados del borde de un elemento `Hollow`.
#[derive(Component)]
struct Edge;

/// Los cuatro lados del borde de una caja de tamaño `size`: (tamaño, posición local).
pub(crate) fn frame_edges(size: Vec2) -> [(Vec2, Vec2); 4] {
    let (w, h, t) = (size.x, size.y, EDGE_PX);
    [
        (Vec2::new(w, t), Vec2::new(0., (h - t) / 2.)),
        (Vec2::new(w, t), Vec2::new(0., -(h - t) / 2.)),
        (Vec2::new(t, h - 2. * t), Vec2::new(-(w - t) / 2., 0.)),
        (Vec2::new(t, h - 2. * t), Vec2::new((w - t) / 2., 0.)),
    ]
}

/// Qué tipo de elemento creó el jugador. Cada etiqueta nueva es una fila de esta tabla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Button,
    Div,
}

impl Kind {
    pub(crate) fn from_tag(tag: &str) -> Option<Kind> {
        match tag {
            "button" => Some(Kind::Button),
            "div" => Some(Kind::Div),
            _ => None,
        }
    }

    pub(crate) fn size(self) -> Vec2 {
        match self {
            Kind::Button => BUTTON_SIZE,
            Kind::Div => DIV_SIZE,
        }
    }

    pub(crate) fn color(self) -> Color {
        match self {
            Kind::Button => BUTTON_COLOR,
            Kind::Div => DIV_COLOR,
        }
    }

    /// Energy que cuesta crearlo. Un `div` sin material no cuesta nada (D-139).
    pub(crate) fn cost(self) -> u32 {
        match self {
            Kind::Button => APPLY_COST,
            Kind::Div => 0,
        }
    }

    /// Si el jugador choca con él ([D-156](../../../docs/07-audit/decision-log.md)): el botón sí,
    /// el marco hueco del `div` no.
    fn solid(self) -> bool {
        matches!(self, Kind::Button)
    }

    /// Solo un botón se puede pulsar con `E`.
    pub(crate) fn pressable(self) -> bool {
        matches!(self, Kind::Button)
    }

    /// Densidad respecto del agua ([D-156](../../../docs/07-audit/decision-log.md)): provisoria. El
    /// botón pesa más que el agua y se hunde; el `div`, un marco hueco, flota.
    fn density(self) -> f32 {
        match self {
            Kind::Button => 1.5,
            Kind::Div => 0.5,
        }
    }

    /// Lo que muestra el Scanner como material.
    fn material(self) -> &'static str {
        match self {
            Kind::Button => "Interfaz",
            Kind::Div => "Estructura",
        }
    }
}

/// Energy que costó el último intento de aplicar. Solo se muestra junto a `Applied`.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct LastCost(pub u32);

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
    pub element: Option<NewElement>,
    pub cost: u32,
    /// Explicación del rechazo, si la hay.
    pub message: Option<String>,
}

/// El elemento que hay que crear.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct NewElement {
    pub kind: Kind,
    pub id: String,
    /// El elemento escrito de nuevo como HTML, para la fila `html:` del panel.
    pub html: String,
    /// El material rígido de que está hecho el `div` (`data-material="wood"`, [D-175]): queda en
    /// el mundo como un objeto sólido, a diferencia del que se derrama.
    ///
    /// [D-175]: ../../../docs/07-audit/decision-log.md
    pub body: Option<Material>,
    /// El material que el `div` derrama (`data-material`). Con material no queda ningún
    /// elemento en el mundo: el `div` se disuelve en la simulación (I-23).
    pub material: Option<PourMaterial>,
    /// Cuántas gotas pedirle al mundo que derrame: lo que tiene el recipiente de la mano, como
    /// mucho `DIV_DROPS` ([D-181]). 0 si no derrama.
    ///
    /// [D-181]: ../../../docs/07-audit/decision-log.md
    pub pour_drops: u16,
    // Todavía no se dibuja en el mundo; queda para cuando el botón muestre su texto.
    #[allow(dead_code)]
    pub text: String,
}

/// Lo que el jugador tiene para fabricar, sin componentes de Bevy, así `decide` sigue siendo pura.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Stock {
    /// Las unidades del inventario (madera, piedra).
    pub units: Vec<(Material, u16)>,
    /// Lo que lleva el recipiente equipado en la mano (`Hand::Equipped`); `None` con cualquier
    /// otra mano o con el recipiente vacío. Las gotas salen solo de ahí ([D-181]).
    ///
    /// [D-181]: ../../../docs/07-audit/decision-log.md
    pub hand: Option<Fill>,
}

impl Stock {
    /// Arma el `Stock` desde la mano y el inventario del jugador.
    pub(crate) fn of(hand: &Hand, inventory: &Inventory) -> Stock {
        Stock {
            units: inventory.units.clone(),
            hand: match hand {
                Hand::Equipped(container) => container.fill,
                _ => None,
            },
        }
    }

    fn has_unit(&self, material: Material) -> bool {
        self.units.iter().any(|(m, n)| *m == material && *n > 0)
    }
}

/// Por qué no se puede fabricar `body` o derramar `material` con lo que hay, si falta algo.
fn missing_material(
    body: Option<Material>,
    material: Option<PourMaterial>,
    stock: &Stock,
) -> Option<String> {
    if let Some(body) = body
        && !stock.has_unit(body)
    {
        return Some(format!("No tenés {}.", body.props().name.to_lowercase()));
    }
    if let Some(material) = material
        && !stock
            .hand
            .is_some_and(|f| f.material == material && f.drops > 0)
    {
        return Some(
            match material {
                PourMaterial::Water => "Necesitás agua en el frasco.",
                PourMaterial::Sand => "Necesitás arena en la bolsa.",
                PourMaterial::Ash => "Necesitás ceniza en la bolsa.",
            }
            .to_string(),
        );
    }
    None
}

/// Valida `source`, después calcula el costo y por último qué crear. No entra en pánico
/// con ninguna entrada: todo lo que no es un `button` o un `div` válido termina en un resultado.
pub(crate) fn decide(source: &str, energy: u32, stock: &Stock) -> Decision {
    let refuse = |result, message: Option<String>| Decision {
        result: Some(result),
        element: None,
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
                element: None,
                cost: 0,
                message: None,
            };
        }
        [element] => element,
        _ => {
            return refuse(
                CodeResult::Unsupported,
                Some("Solo se puede crear un elemento por vez.".to_string()),
            );
        }
    };
    let Some(kind) = Kind::from_tag(&element.tag) else {
        return refuse(
            CodeResult::Unsupported,
            Some(format!("la etiqueta <{}> no está habilitada", element.tag)),
        );
    };
    // `data-material` solo tiene efecto en un `div`; en un botón se ignora como cualquier
    // otro `data-*`.
    let (material, body) = match (kind, element.attr("data-material")) {
        (Kind::Div, Some(value)) => match (pour_material(value), solid_material(value)) {
            (Some(material), _) => (Some(material), None),
            (None, Some(body)) => (None, Some(body)),
            (None, None) => {
                return refuse(
                    CodeResult::Unsupported,
                    Some(format!(
                        "el material \"{value}\" no está habilitado: por ahora water, sand, ash, wood o stone"
                    )),
                );
            }
        },
        _ => (None, None),
    };
    let cost = if material.is_some() || body.is_some() {
        MATERIAL_COST
    } else {
        kind.cost()
    };
    if energy < cost {
        let what = if material.is_some() || body.is_some() {
            "el material"
        } else {
            "el botón"
        };
        return refuse(
            CodeResult::Denied,
            Some(format!("No alcanza la Energy para crear {what}.")),
        );
    }
    if let Some(message) = missing_material(body, material, stock) {
        return refuse(CodeResult::Denied, Some(message));
    }
    let pour_drops = match (material, stock.hand) {
        (Some(_), Some(fill)) => fill.drops.min(DIV_DROPS),
        _ => 0,
    };
    Decision {
        result: Some(CodeResult::Applied),
        element: Some(NewElement {
            kind,
            id: element.attr("id").unwrap_or_default().to_string(),
            html: element.to_html(),
            body,
            material,
            pour_drops,
            text: element.text.clone(),
        }),
        cost,
        message: None,
    }
}

/// El material de la simulación que nombra el valor de `data-material`, si está habilitado.
fn pour_material(value: &str) -> Option<PourMaterial> {
    match value {
        "water" => Some(PourMaterial::Water),
        "sand" => Some(PourMaterial::Sand),
        "ash" => Some(PourMaterial::Ash),
        _ => None,
    }
}

/// El material rígido que nombra el valor de `data-material`, si está habilitado: por ahora solo la
/// madera ([D-175]); el resto de la tabla `Material` espera su comportamiento.
///
/// [D-175]: ../../../docs/07-audit/decision-log.md
fn solid_material(value: &str) -> Option<Material> {
    match value {
        "wood" => Some(Material::Wood),
        "stone" => Some(Material::Stone),
        _ => None,
    }
}

/// Color liso de la madera creada, hasta que haya tile ([D-175]).
///
/// [D-175]: ../../../docs/07-audit/decision-log.md
pub(crate) const WOOD_COLOR: Color = Color::srgb(0.55, 0.36, 0.2);

/// Color liso de la piedra creada, hasta que haya tile ([D-183]); el mismo gris de la unidad suelta.
///
/// [D-183]: ../../../docs/07-audit/decision-log.md
pub(crate) const STONE_COLOR: Color = Color::srgb_u8(130, 130, 140);

/// Densidad respecto del agua de lo creado con un material sin densidad de objeto hueco (la piedra):
/// mayor que la del agua, así se hunde. Provisoria.
pub(crate) const SINKING_DENSITY: f32 = 2.5;

/// Color liso del objeto rígido creado de `body`.
fn body_color(body: Material) -> Color {
    match body {
        Material::Stone => STONE_COLOR,
        _ => WOOD_COLOR,
    }
}

/// El `id` tal como se muestra al jugador: uno vacío se ve como `(sin id)`.
pub(crate) fn shown_id(id: &str) -> &str {
    if id.is_empty() { "(sin id)" } else { id }
}

/// Marca un elemento que el jugador creó con HTML. Puede haber tantos como quiera (D-139).
#[derive(Component)]
pub(crate) struct Created {
    pub kind: Kind,
    /// Orden de creación: el elemento más nuevo tiene el número más alto.
    pub serial: u32,
}

/// Al descansar en un santuario la Energy vuelve a su valor base (`docs/03-systems/resources.md`).
pub(crate) fn restore_energy_on_rest(
    mut rested: MessageReader<codex_core::Rested>,
    mut energy: ResMut<Energy>,
) {
    if rested.read().count() > 0 {
        *energy = Energy::default();
    }
}

/// Al reiniciarse la sala (el jugador murió, D-151) los elementos que creó desaparecen y la Energy
/// vuelve a su valor base.
pub(crate) fn clear_on_room_reset(
    mut commands: Commands,
    mut reset: MessageReader<codex_core::RoomReset>,
    created: Query<Entity, With<Created>>,
    mut energy: ResMut<Energy>,
) {
    if reset.read().count() == 0 {
        return;
    }
    for entity in &created {
        commands.entity(entity).despawn();
    }
    *energy = Energy::default();
}

/// Número de orden que le toca al próximo elemento creado.
#[derive(Resource, Default)]
pub(crate) struct NextSerial(u32);

/// Distancia horizontal del centro del jugador al centro del botón. Valor provisional.
pub(crate) const BUTTON_DISTANCE: f32 = 48.;

/// Tamaño del botón en el mundo.
pub(crate) const BUTTON_SIZE: Vec2 = Vec2::new(40., 20.);

/// Color del botón: acento cálido `#ee9d53`.
pub(crate) const BUTTON_COLOR: Color = Color::srgb_u8(0xee, 0x9d, 0x53);

/// Altura de los elementos creados sobre el resto de la sala.
const CREATED_Z: f32 = 0.5;

/// Cuánto más arriba que su apoyo se crea un elemento, para que la física lo asiente.
const CREATED_DROP: f32 = 6.;

/// Altura de la base donde se apoya un elemento de media anchura `half_width` centrado en
/// `x`. Primero, la cara superior más alta entre los sólidos bajo su ancho que no pase de los
/// pies del jugador (`feet`; sin ninguno, los pies). Después sube sobre los elementos creados
/// que ya estén apoyados en esa base (o la atraviesen), de a uno, hasta que no haya más. Los
/// elementos creados no son sólidos, pero sí se apilan. Los pares son (centro, mitad de la caja).
pub(crate) fn stack_base(
    feet: f32,
    x: f32,
    half_width: f32,
    solids: &[(Vec2, Vec2)],
    created: &[(Vec2, Vec2)],
) -> f32 {
    let overlaps = |center: &Vec2, half: &Vec2| (center.x - x).abs() < half.x + half_width;
    let mut base = solids
        .iter()
        .filter(|(center, half)| overlaps(center, half))
        .map(|(center, half)| center.y + half.y)
        .filter(|top| *top <= feet + 0.001)
        .reduce(f32::max)
        .unwrap_or(feet);
    // Cada vuelta sube al menos a una cara de un elemento distinto: nunca pasa de `created.len()`.
    for _ in 0..created.len() {
        let next = created
            .iter()
            .filter(|(center, half)| {
                overlaps(center, half)
                    && center.y - half.y <= base + CREATED_DROP + 0.001
                    && center.y + half.y > base + 0.001
            })
            .map(|(center, half)| center.y + half.y)
            .reduce(f32::max);
        match next {
            Some(top) => base = top,
            None => break,
        }
    }
    base
}

/// Centro del elemento: delante del jugador según `facing`, apoyado en lo primero que hay
/// debajo (sólido o elemento creado) o a la altura de los pies. No depende de si el jugador
/// está saltando.
pub(crate) fn element_position(
    player_x: f32,
    feet: f32,
    facing: f32,
    size: Vec2,
    solids: &[(Vec2, Vec2)],
    created: &[(Vec2, Vec2)],
) -> Vec2 {
    let side = if facing < 0. { -1. } else { 1. };
    let x = player_x + side * BUTTON_DISTANCE;
    Vec2::new(
        x,
        stack_base(feet, x, size.x / 2., solids, created) + size.y / 2.,
    )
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
        // `add_message` no duplica nada si el mundo ya lo registró.
        app.add_message::<SpawnMaterial>()
            .add_message::<Happened>()
            .add_message::<codex_core::Discovered>()
            .add_message::<codex_core::RoomReset>()
            .add_message::<codex_core::Rested>()
            .init_resource::<Energy>()
            .init_resource::<LastResult>()
            .init_resource::<LastCost>()
            .init_resource::<LastMessage>()
            .init_resource::<Facing>()
            .init_resource::<NextSerial>()
            .add_systems(
                Update,
                (
                    forget_on_close.run_if(resource_changed::<HackMode>),
                    highlight_hollow,
                    track_facing,
                    apply_code.run_if(|mode: Res<HackMode>| *mode == HackMode::Open),
                    reveal_html,
                    clear_on_room_reset,
                    restore_energy_on_rest,
                )
                    .chain(),
            );
    }
}

/// Al cerrar el Hacker Mode se olvida el último resultado y su mensaje: no describen lo que
/// se vaya a inspeccionar después. Un `NoEffect` posterior llega con el modo ya cerrado y
/// se ve al reabrir.
fn forget_on_close(
    mode: Res<HackMode>,
    mut last: ResMut<LastResult>,
    mut message: ResMut<LastMessage>,
) {
    if *mode != HackMode::Closed {
        return;
    }
    if last.0.is_some() {
        last.0 = None;
    }
    if message.0.is_some() {
        message.0 = None;
    }
}

/// Completa el `HtmlSource` de los objetos con `HtmlReveal` cuando existe un botón creado con
/// el `id` que esperan. Solo cuenta un botón: un `div` con ese `id` no revela nada.
fn reveal_html(
    mut commands: Commands,
    waiting: Query<(Entity, &HtmlReveal)>,
    created: Query<(&Created, &Inspectable)>,
) {
    for (entity, reveal) in &waiting {
        let found = created
            .iter()
            .any(|(c, i)| c.kind == Kind::Button && i.id == reveal.when_button_id);
        if found {
            commands
                .entity(entity)
                .insert(HtmlSource(reveal.then.clone()))
                .remove::<HtmlReveal>();
        }
    }
}

/// Los bordes de un `div` sin material se encienden cuando el Scanner lo marca.
fn highlight_hollow(
    hollow: Query<(&Children, Has<Inspected>), With<Hollow>>,
    mut edges: Query<&mut Sprite, With<Edge>>,
) {
    for (children, selected) in &hollow {
        let color = if selected {
            EDGE_SELECTED_COLOR
        } else {
            EDGE_COLOR
        };
        for child in children {
            if let Ok(mut sprite) = edges.get_mut(*child)
                && sprite.color != color
            {
                sprite.color = color;
            }
        }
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

type WorldSolids = (With<Solid>, Without<Player>, Without<Created>);

/// Con `Ctrl+Enter` aplica la línea de entrada a la sala y crea un elemento nuevo. Sin
/// jugador no hace nada.
/// La línea no se vacía, así se puede corregir y volver a aplicar.
#[allow(clippy::too_many_arguments)]
pub(crate) fn apply_code(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut line: ResMut<InputLine>,
    mut caret: ResMut<Caret>,
    facing: Res<Facing>,
    mut energy: ResMut<Energy>,
    mut last: ResMut<LastResult>,
    mut last_cost: ResMut<LastCost>,
    mut message: ResMut<LastMessage>,
    mut next_serial: ResMut<NextSerial>,
    mut pour: MessageWriter<SpawnMaterial>,
    mut discovered: MessageWriter<codex_core::Discovered>,
    mut happened: MessageWriter<Happened>,
    mut player: Query<(&Transform, &Sprite, &Hand, &mut Inventory), With<Player>>,
    solids: Query<(&Transform, &Collider), WorldSolids>,
    existing: Query<(&Transform, &Created), Without<Player>>,
) {
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if !(ctrl && keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])) {
        return;
    }
    // Una línea que empieza con `/` es un comando, no HTML: la atiende `scan_command`.
    if crate::scan_command::is_command(&line.0) {
        return;
    }
    let Ok((transform, sprite, hand, mut inventory)) = player.single_mut() else {
        return;
    };
    let decision = decide(&line.0, energy.0, &Stock::of(hand, &inventory));
    let Some(result) = decision.result else {
        return;
    };
    // Cobrar: la Energy y la unidad ahora; las gotas, cuando el mundo responda cuántas derramó.
    energy.0 = energy.0.saturating_sub(decision.cost);
    if let Some(body) = decision.element.as_ref().and_then(|e| e.body) {
        inventory.take_unit(body);
    }
    last.0 = Some(result);
    last_cost.0 = decision.cost;
    message.0 = decision.message;
    // Antes que el aviso de lo creado: quien escucha cierra primero lo que quedó del error.
    happened.write(Happened::CodeRun(result));
    // Crear.
    let Some(new) = decision.element else {
        return;
    };
    let kind = new.kind;
    // Escribir un elemento le enseña al jugador ese concepto (Codex).
    discovered.write(codex_core::Discovered::new(match kind {
        Kind::Button => "html.button",
        Kind::Div => "html.div",
    }));
    let bare = new.material.is_none() && new.body.is_none();
    if !bare {
        discovered.write(codex_core::Discovered::new("html.data-attribute"));
    }
    match kind {
        Kind::Button => {
            happened.write(Happened::ButtonCreated);
        }
        Kind::Div if bare => {
            happened.write(Happened::BareDivCreated);
        }
        Kind::Div => {}
    }
    // Sin `custom_size` (imagen sin tamaño fijo) los pies quedan a la altura del centro.
    let half_height = sprite
        .custom_size
        .map_or(0., |size| size.y * transform.scale.y / 2.);
    let feet = transform.translation.y - half_height;
    let solids: Vec<(Vec2, Vec2)> = solids
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.half))
        .collect();
    let created: Vec<(Vec2, Vec2)> = existing
        .iter()
        .map(|(t, c)| (t.translation.truncate(), c.kind.size() / 2.))
        .collect();
    let position = element_position(
        transform.translation.x,
        feet,
        facing.0,
        kind.size(),
        &solids,
        &created,
    );
    // Lo escrito ya cumplió su función: la línea queda libre para lo siguiente. Si hubo un
    // error se conserva, así se corrige sin reescribir.
    line.0.clear();
    caret.0 = 0;
    // Un `div` con material no crea ningún elemento: se disuelve en la simulación.
    if let Some(material) = new.material {
        pour.write(SpawnMaterial {
            center: position,
            size: kind.size(),
            material,
            max_drops: new.pour_drops,
            origin: codex_core::PourOrigin::Div,
            velocity: Vec2::ZERO,
        });
        return;
    }
    next_serial.0 += 1;
    let mut element = commands.spawn((
        Created {
            kind,
            serial: next_serial.0,
        },
        Inspectable {
            id: Cow::Owned(new.id),
            material: new.body.map_or(kind.material(), |m| m.props().name),
            hardness: new.body.map_or(0, |m| m.props().hardness),
        },
        HtmlSource(Cow::Owned(new.html)),
        Sprite::from_color(new.body.map_or(kind.color(), body_color), kind.size()),
        // Se crea un poco más arriba y la física del mundo lo asienta ([D-157]).
        Transform::from_translation((position + Vec2::new(0., CREATED_DROP)).extend(CREATED_Z)),
        // Un cuerpo físico y sólido ([D-156]): cae, se apoya, flota y el material no lo atraviesa.
        Collider {
            half: kind.size() / 2.,
        },
        PhysicalBody {
            density: new
                .body
                .map(|m| m.props().hollow_density.unwrap_or(SINKING_DENSITY))
                .unwrap_or_else(|| kind.density()),
        },
    ));
    // El jugador solo choca con el botón. El `div` es un marco hueco: cae, flota y el material no
    // entra en su caja, pero se lo atraviesa (no bloquea, D-139).
    if kind.solid() {
        element.insert(Solid);
    }
    if let Some(body) = new.body {
        // Un objeto rígido de un material ([D-175]): sólido, se pisa y se apila, y arde si es madera.
        element.insert((Solid, body));
    } else if kind == Kind::Div {
        element.insert(Hollow).with_children(|parent| {
            for (size, offset) in frame_edges(kind.size()) {
                parent.spawn((
                    Edge,
                    Sprite::from_color(EDGE_COLOR, size),
                    Transform::from_translation(offset.extend(0.1)),
                ));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HackPlugin;
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };
    use codex_core::{
        Collider, Container, ContainerKind, Fill, Hand, Inspectable, Inventory, MaterialPoured,
        Player, PourOrigin, Simulation, Solid,
    };
    use std::{any::TypeId, collections::HashSet};

    const SPEC_EXAMPLE: &str = "<button id=\"light-btn\">Luz</button>";

    // --- Pruebas puras ---

    #[test]
    fn decide_button_costs_one_every_time() {
        for _ in 0..2 {
            let decision = decide(SPEC_EXAMPLE, 10, &rich());
            assert_eq!(decision.result, Some(CodeResult::Applied));
            assert_eq!(decision.cost, 1);
            let element = decision.element.unwrap();
            assert_eq!(element.kind, Kind::Button);
            assert_eq!(element.id, "light-btn");
            assert_eq!(element.text, "Luz");
        }
    }

    #[test]
    fn decide_div_is_free() {
        for energy in [10, 0] {
            let decision = decide("<div></div>", energy, &rich());
            assert_eq!(decision.result, Some(CodeResult::Applied));
            assert_eq!(decision.cost, 0);
            assert_eq!(decision.element.unwrap().kind, Kind::Div);
        }
    }

    #[test]
    fn decide_div_with_a_material_costs_energy_and_carries_the_material() {
        for (value, material) in [
            ("water", PourMaterial::Water),
            ("sand", PourMaterial::Sand),
            ("ash", PourMaterial::Ash),
        ] {
            let source = format!("<div data-material=\"{value}\"></div>");
            let decision = decide(&source, 10, &holding(material, 768));
            assert_eq!(decision.result, Some(CodeResult::Applied), "{value}");
            assert_eq!(decision.cost, MATERIAL_COST, "{value}");
            let element = decision.element.unwrap();
            assert_eq!(element.kind, Kind::Div);
            assert_eq!(element.material, Some(material));
        }
    }

    #[test]
    fn decide_div_with_a_material_without_energy_is_denied() {
        let decision = decide(
            "<div data-material=\"water\"></div>",
            MATERIAL_COST - 1,
            &rich(),
        );
        assert_eq!(decision.result, Some(CodeResult::Denied));
        assert_eq!(decision.cost, 0);
        assert!(decision.element.is_none());
        assert!(decision.message.unwrap().contains("material"));
    }

    #[test]
    fn decide_an_unknown_material_is_unsupported_and_free() {
        for value in ["lava", "", "WATER", "Ash"] {
            let source = format!("<div data-material=\"{value}\"></div>");
            let decision = decide(&source, 10, &rich());
            assert_eq!(decision.result, Some(CodeResult::Unsupported), "{value:?}");
            assert_eq!(decision.cost, 0, "{value:?}");
            assert!(decision.element.is_none(), "{value:?}");
            let message = decision.message.unwrap();
            assert!(
                message.contains("water, sand, ash, wood o stone"),
                "{message}"
            );
        }
    }

    #[test]
    fn decide_a_button_ignores_data_material() {
        let decision = decide("<button data-material=\"lava\">x</button>", 10, &rich());
        assert_eq!(decision.result, Some(CodeResult::Applied));
        assert_eq!(decision.element.unwrap().material, None);
    }

    #[test]
    fn decide_button_without_energy_is_denied() {
        let decision = decide(SPEC_EXAMPLE, 0, &rich());
        assert_eq!(decision.result, Some(CodeResult::Denied));
        assert_eq!(decision.cost, 0);
        assert!(decision.element.is_none());
    }

    #[test]
    fn decide_errors_never_charge() {
        for (source, expected) in [
            ("<p></p>", CodeResult::Unsupported),
            ("<button id=\"a\"", CodeResult::SyntaxError),
            ("<div>", CodeResult::SyntaxError),
        ] {
            let decision = decide(source, 10, &rich());
            assert_eq!(decision.result, Some(expected), "{source}");
            assert_eq!(decision.cost, 0, "{source}");
            assert!(decision.element.is_none(), "{source}");
        }
    }

    #[test]
    fn kind_table_matches_the_design() {
        assert_eq!(Kind::from_tag("button"), Some(Kind::Button));
        assert_eq!(Kind::from_tag("div"), Some(Kind::Div));
        assert_eq!(Kind::from_tag("p"), None);
        assert_eq!(Kind::Button.size(), Vec2::new(40., 20.));
        assert_eq!(Kind::Div.size(), Vec2::new(48., 48.));
        assert_eq!((Kind::Button.cost(), Kind::Div.cost()), (1, 0));
        assert!(Kind::Button.pressable());
        assert!(!Kind::Div.pressable());
    }

    #[test]
    fn decide_blank_is_a_no_op() {
        for source in ["", "   "] {
            let decision = decide(source, 10, &rich());
            assert_eq!(decision.result, None);
            assert_eq!(decision.cost, 0);
            assert!(decision.element.is_none());
        }
    }

    #[test]
    fn decide_two_elements_is_unsupported() {
        let decision = decide("<button>a</button><button>b</button>", 10, &rich());
        assert_eq!(decision.result, Some(CodeResult::Unsupported));
        assert_eq!(decision.cost, 0);
        assert!(decision.element.is_none());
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
            let _ = decide(source, 10, &rich());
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
    fn element_position_goes_in_front_and_on_the_floor() {
        let right = element_position(0., -33., 1., BUTTON_SIZE, &[], &[]);
        assert_eq!(right.x, 48.);
        assert_eq!(right.y, -33. + BUTTON_SIZE.y / 2.);
        let left = element_position(0., -33., -1., BUTTON_SIZE, &[], &[]);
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

    #[test]
    fn resting_in_a_sanctuary_restores_the_energy_to_its_base() {
        let mut app = app();
        app.world_mut().resource_mut::<Energy>().0 = 3;
        app.world_mut().write_message(codex_core::Rested);
        app.update();
        assert_eq!(app.world().resource::<Energy>().0, Energy::default().0);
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

    fn of_kind(app: &mut App, kind: Kind) -> Vec<(Entity, String, Vec3)> {
        let world = app.world_mut();
        world
            .query::<(Entity, &Inspectable, &Transform, &Created)>()
            .iter(world)
            .filter(|(_, _, _, created)| created.kind == kind)
            .map(|(e, i, t, _)| (e, i.id.to_string(), t.translation))
            .collect()
    }

    fn buttons(app: &mut App) -> Vec<(Entity, String, Vec3)> {
        of_kind(app, Kind::Button)
    }

    fn divs(app: &mut App) -> Vec<(Entity, String, Vec3)> {
        of_kind(app, Kind::Div)
    }

    fn energy(app: &App) -> u32 {
        app.world().resource::<Energy>().0
    }

    /// Lo que tiene el jugador para `decide`: unidades sueltas y el `fill` de la mano.
    fn stock(units: &[(Material, u16)], hand: Option<Fill>) -> Stock {
        Stock {
            units: units.to_vec(),
            hand,
        }
    }

    /// Madera y piedra de sobra, mano vacía: alcanza para todo lo que no derrama.
    fn rich() -> Stock {
        stock(&[(Material::Wood, 9), (Material::Stone, 9)], None)
    }

    /// Mano con un recipiente con `drops` gotas de `material`.
    fn holding(material: PourMaterial, drops: u16) -> Stock {
        stock(&[], Some(Fill { material, drops }))
    }

    /// Le da al jugador del `app` estas unidades y esta mano.
    fn give(app: &mut App, units: &[(Material, u16)], hand: Hand) {
        let world = app.world_mut();
        let player = world
            .query_filtered::<Entity, With<Player>>()
            .single(world)
            .unwrap();
        let mut inventory = world.get_mut::<Inventory>(player).unwrap();
        inventory.units = units.to_vec();
        *world.get_mut::<Hand>(player).unwrap() = hand;
    }

    fn jar(material: PourMaterial, drops: u16) -> Hand {
        Hand::Equipped(Container {
            kind: if material == PourMaterial::Water {
                ContainerKind::Jar
            } else {
                ContainerKind::Bag
            },
            fill: Some(Fill { material, drops }),
        })
    }

    fn hand_of(app: &mut App) -> Hand {
        let world = app.world_mut();
        *world
            .query_filtered::<&Hand, With<Player>>()
            .single(world)
            .unwrap()
    }

    fn units_of(app: &mut App) -> Vec<(Material, u16)> {
        let world = app.world_mut();
        world
            .query_filtered::<&Inventory, With<Player>>()
            .single(world)
            .unwrap()
            .units
            .clone()
    }

    #[test]
    fn decide_wood_and_stone_need_a_unit() {
        let none = Stock::default();
        let d = decide("<div data-material=\"wood\"></div>", 10, &none);
        assert_eq!(d.result, Some(CodeResult::Denied));
        assert_eq!(d.cost, 0);
        assert!(d.element.is_none());
        assert_eq!(d.message.as_deref(), Some("No tenés madera."));
        let d = decide("<div data-material=\"stone\"></div>", 10, &none);
        assert_eq!(d.message.as_deref(), Some("No tenés piedra."));
        let some = stock(&[(Material::Stone, 1)], None);
        let d = decide("<div data-material=\"stone\"></div>", 10, &some);
        assert_eq!(d.result, Some(CodeResult::Applied));
        assert_eq!(d.cost, MATERIAL_COST);
        let element = d.element.unwrap();
        assert_eq!(element.body, Some(Material::Stone));
        assert_eq!(element.pour_drops, 0);
    }

    #[test]
    fn decide_a_pour_needs_that_material_in_the_hand() {
        let water = "<div data-material=\"water\"></div>";
        let sand = "<div data-material=\"sand\"></div>";
        let ash = "<div data-material=\"ash\"></div>";
        for (source, have) in [
            (water, Stock::default()),
            (water, holding(PourMaterial::Sand, 300)),
            (sand, holding(PourMaterial::Water, 300)),
            (sand, rich()),
            (sand, holding(PourMaterial::Ash, 300)),
            (ash, holding(PourMaterial::Sand, 300)),
        ] {
            let d = decide(source, 10, &have);
            assert_eq!(d.result, Some(CodeResult::Denied), "{source} {have:?}");
            assert_eq!(d.cost, 0);
            assert!(d.element.is_none());
        }
        assert_eq!(
            decide(water, 10, &Stock::default()).message.as_deref(),
            Some("Necesitás agua en el frasco.")
        );
        assert_eq!(
            decide(sand, 10, &holding(PourMaterial::Water, 300))
                .message
                .as_deref(),
            Some("Necesitás arena en la bolsa.")
        );
        assert_eq!(
            decide(ash, 10, &Stock::default()).message.as_deref(),
            Some("Necesitás ceniza en la bolsa.")
        );
    }

    #[test]
    fn decide_a_pour_asks_for_up_to_256_drops() {
        let water = "<div data-material=\"water\"></div>";
        for (drops, asked) in [(768, 256), (100, 100)] {
            let d = decide(water, 10, &holding(PourMaterial::Water, drops));
            assert_eq!(d.result, Some(CodeResult::Applied));
            assert_eq!(d.cost, MATERIAL_COST);
            assert_eq!(d.element.unwrap().pour_drops, asked);
        }
    }

    #[test]
    fn decide_without_energy_says_energy_even_without_material() {
        let d = decide("<div data-material=\"wood\"></div>", 0, &Stock::default());
        assert_eq!(d.result, Some(CodeResult::Denied));
        assert_eq!(
            d.message.as_deref(),
            Some("No alcanza la Energy para crear el material.")
        );
    }

    #[test]
    fn applying_wood_takes_one_unit_and_denied_takes_nothing() {
        let mut app = app();
        give(&mut app, &[(Material::Wood, 1)], Hand::Empty);
        apply(&mut app, "<div data-material=\"wood\"></div>");
        assert_eq!(last(&app), Some(CodeResult::Applied));
        assert_eq!(units_of(&mut app), []);
        assert_eq!(energy(&app), 10 - MATERIAL_COST);
        apply(&mut app, "<div data-material=\"wood\"></div>");
        assert_eq!(last(&app), Some(CodeResult::Denied));
        assert_eq!(energy(&app), 10 - MATERIAL_COST);
        assert_eq!(
            app.world().resource::<InputLine>().0,
            "<div data-material=\"wood\"></div>"
        );
    }

    #[test]
    fn a_div_of_stone_sinks_and_is_solid() {
        let mut app = app();
        give(&mut app, &[(Material::Stone, 1)], Hand::Empty);
        apply(&mut app, "<div data-material=\"stone\"></div>");
        assert_eq!(last(&app), Some(CodeResult::Applied));
        let (entity, _, _) = divs(&mut app)[0].clone();
        let world = app.world();
        assert_eq!(world.get::<Material>(entity), Some(&Material::Stone));
        assert!(world.get::<Solid>(entity).is_some());
        assert_eq!(
            world.get::<PhysicalBody>(entity).unwrap().density,
            SINKING_DENSITY
        );
        assert_eq!(world.get::<Sprite>(entity).unwrap().color, STONE_COLOR);
        assert_eq!(world.get::<Inspectable>(entity).unwrap().material, "Piedra");
    }

    #[test]
    fn a_pour_asks_the_world_for_the_hand_drops_and_pays_what_it_answers() {
        let mut app = app();
        give(&mut app, &[], jar(PourMaterial::Water, 300));
        apply(&mut app, "<div data-material=\"water\"></div>");
        assert_eq!(poured(&mut app)[0].max_drops, 256);
        // Pedir no descuenta nada: descuenta la respuesta del mundo.
        assert_eq!(hand_of(&mut app), jar(PourMaterial::Water, 300));
        app.world_mut().write_message(MaterialPoured {
            material: PourMaterial::Water,
            drops: 156,
            origin: PourOrigin::Div,
        });
        app.update();
        assert_eq!(hand_of(&mut app), jar(PourMaterial::Water, 144));
    }

    #[test]
    fn a_poured_answer_for_another_material_changes_nothing() {
        let mut app = app();
        give(&mut app, &[], jar(PourMaterial::Water, 300));
        app.world_mut().write_message(MaterialPoured {
            material: PourMaterial::Sand,
            drops: 50,
            origin: PourOrigin::Div,
        });
        app.update();
        assert_eq!(hand_of(&mut app), jar(PourMaterial::Water, 300));
        give(&mut app, &[], Hand::Empty);
        app.world_mut().write_message(MaterialPoured {
            material: PourMaterial::Water,
            drops: 50,
            origin: PourOrigin::Div,
        });
        app.update();
        assert_eq!(hand_of(&mut app), Hand::Empty);
    }

    fn last(app: &App) -> Option<CodeResult> {
        app.world().resource::<LastResult>().0
    }

    /// Los tipos de componente de la entidad, sin la marca de selección ni el contorno del
    /// Scanner (lo recién creado queda seleccionado con el panel abierto).
    fn component_types(world: &World, entity: Entity) -> HashSet<TypeId> {
        let scanner = [TypeId::of::<Inspected>(), TypeId::of::<Children>()];
        world
            .inspect_entity(entity)
            .unwrap()
            .filter_map(|info| info.type_id())
            .filter(|id| !scanner.contains(id))
            .collect()
    }

    fn watch_happened(app: &mut App) {
        app.init_resource::<Told>().add_systems(Last, tell);
    }

    #[derive(Resource, Default)]
    struct Told(Vec<Happened>);

    fn tell(mut happened: MessageReader<Happened>, mut told: ResMut<Told>) {
        told.0.extend(happened.read().cloned());
    }

    fn told(app: &App) -> Vec<Happened> {
        app.world().resource::<Told>().0.clone()
    }

    #[test]
    fn creating_a_button_reports_it() {
        let mut app = app();
        watch_happened(&mut app);
        apply(&mut app, SPEC_EXAMPLE);
        // El resultado va primero: NAVI limpia la fila antes de recibir la línea del botón.
        assert_eq!(
            told(&app),
            [
                Happened::CodeRun(CodeResult::Applied),
                Happened::ButtonCreated
            ]
        );
    }

    #[test]
    fn a_div_without_material_reports_a_bare_div() {
        let mut app = app();
        watch_happened(&mut app);
        apply(&mut app, "<div></div>");
        assert_eq!(
            told(&app),
            [
                Happened::CodeRun(CodeResult::Applied),
                Happened::BareDivCreated
            ]
        );
    }

    #[test]
    fn a_div_with_material_reports_only_the_result() {
        let mut app = app();
        watch_happened(&mut app);
        give(&mut app, &[], jar(PourMaterial::Sand, 768));
        apply(&mut app, "<div data-material=\"sand\"></div>");
        assert_eq!(last(&app), Some(CodeResult::Applied));
        assert_eq!(told(&app), [Happened::CodeRun(CodeResult::Applied)]);
    }

    #[test]
    fn a_denied_line_reports_only_the_result() {
        let mut app = app();
        watch_happened(&mut app);
        apply(&mut app, "<div data-material=\"sand\"></div>");
        assert_eq!(last(&app), Some(CodeResult::Denied));
        assert_eq!(told(&app), [Happened::CodeRun(CodeResult::Denied)]);
    }

    #[test]
    fn every_applied_line_reports_its_result_once() {
        for (line, result) in [
            ("<button>Luz", CodeResult::SyntaxError),
            ("<p>Hola</p>", CodeResult::Unsupported),
            ("<div data-material=\"wood\"></div>", CodeResult::Denied),
        ] {
            let mut app = app();
            watch_happened(&mut app);
            apply(&mut app, line);
            assert_eq!(told(&app), [Happened::CodeRun(result)], "{line}");
        }
    }

    #[test]
    fn an_empty_line_and_a_command_report_nothing() {
        for line in ["", "   ", "/scna", "/scan"] {
            let mut app = app();
            watch_happened(&mut app);
            apply(&mut app, line);
            assert_eq!(told(&app), [], "{line:?}");
        }
    }

    #[test]
    fn applying_a_button_discovers_html_button() {
        let mut app = app();
        crate::seen::watch(&mut app);
        apply(&mut app, SPEC_EXAMPLE);
        assert_eq!(crate::seen::ids(&app), ["html.button"]);
    }

    #[test]
    fn applying_a_div_discovers_div_and_a_material_also_the_data_attribute() {
        let mut app = app();
        crate::seen::watch(&mut app);
        apply(&mut app, "<div></div>");
        assert_eq!(crate::seen::ids(&app), ["html.div"]);
        give(&mut app, &[], jar(PourMaterial::Sand, 768));
        apply(&mut app, "<div data-material=\"sand\"></div>");
        let ids = crate::seen::ids(&app);
        assert_eq!(ids.iter().filter(|i| *i == "html.div").count(), 2);
        assert!(ids.contains(&"html.data-attribute".to_string()));
    }

    #[test]
    fn a_syntax_error_discovers_only_its_own_entry() {
        let mut app = app();
        crate::seen::watch(&mut app);
        apply(&mut app, "<button id=\"x\"");
        // El descubrimiento puede llegar en el cuadro siguiente.
        app.update();
        assert_eq!(crate::seen::ids(&app), ["result.syntax-error"]);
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
        // Un poco más arriba que su apoyo: la física lo asienta.
        assert_eq!(pos.y, -33. + BUTTON_SIZE.y / 2. + CREATED_DROP);
        assert_eq!(pos.z, 0.5);
        assert_eq!(energy(&app), 9);
        assert_eq!(last(&app), Some(CodeResult::Applied));
        // `Collider` vive en `codex_world` y no se puede nombrar acá: se comprueba que el
        // botón no lleva nada más que lo que trae un botón recién creado, sin colisión.
        let world = app.world_mut();
        let reference = world
            .spawn((
                Created {
                    kind: Kind::Button,
                    serial: 0,
                },
                HtmlSource("".into()),
                Inspectable {
                    id: "ref".into(),
                    material: "Interfaz",
                    hardness: 0,
                },
                Sprite::from_color(BUTTON_COLOR, BUTTON_SIZE),
                Transform::default(),
                Collider {
                    half: BUTTON_SIZE / 2.,
                },
                Solid,
                PhysicalBody { density: 1.5 },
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

    fn spawn_waiting(app: &mut App) -> Entity {
        app.world_mut()
            .spawn((
                HtmlSource("???".into()),
                HtmlReveal {
                    when_button_id: "x-btn",
                    then: "listo".into(),
                },
            ))
            .id()
    }

    fn html_of(app: &App, entity: Entity) -> String {
        app.world().get::<HtmlSource>(entity).unwrap().0.to_string()
    }

    #[test]
    fn an_object_stays_unrevealed_until_its_button_is_created() {
        let mut app = app();
        let waiting = spawn_waiting(&mut app);
        app.update();
        assert_eq!(html_of(&app, waiting), "???");
        // Otro `id`, o un `div` con el `id` correcto, no lo revelan.
        apply(&mut app, "<button id=\"other\">a</button>");
        apply(&mut app, "<div id=\"x-btn\"></div>");
        assert_eq!(html_of(&app, waiting), "???");
        apply(&mut app, "<button id=\"x-btn\">a</button>");
        app.update();
        assert_eq!(html_of(&app, waiting), "listo");
        assert!(app.world().get::<HtmlReveal>(waiting).is_none());
    }

    #[test]
    fn a_revealed_object_stays_revealed() {
        let mut app = app();
        let waiting = spawn_waiting(&mut app);
        apply(&mut app, "<button id=\"x-btn\">a</button>");
        app.update();
        assert_eq!(html_of(&app, waiting), "listo");
        // Aunque después se cree otra cosa, lo descubierto no vuelve a ocultarse.
        apply(&mut app, "<div></div>");
        assert_eq!(html_of(&app, waiting), "listo");
    }

    #[test]
    fn a_created_element_carries_its_html() {
        let mut app = app();
        apply(&mut app, "<button  id='light-btn' >Luz</button>");
        apply(&mut app, "<div></div>");
        let world = app.world_mut();
        let mut found: Vec<String> = world
            .query::<&HtmlSource>()
            .iter(world)
            .map(|html| html.0.to_string())
            .collect();
        found.sort();
        assert_eq!(
            found,
            ["<button id=\"light-btn\">Luz</button>", "<div></div>"]
        );
    }

    #[test]
    fn the_last_cost_follows_every_attempt() {
        let mut app = app();
        apply(&mut app, SPEC_EXAMPLE);
        assert_eq!(app.world().resource::<LastCost>().0, 1);
        apply(&mut app, "<div></div>");
        assert_eq!(app.world().resource::<LastCost>().0, 0);
        apply(&mut app, "<p></p>");
        assert_eq!(app.world().resource::<LastCost>().0, 0);
    }

    #[test]
    fn two_applies_make_two_buttons_and_charge_twice() {
        let mut app = app();
        apply(&mut app, SPEC_EXAMPLE);
        apply(&mut app, "<button id=\"other\">Otro</button>");
        let found = buttons(&mut app);
        assert_eq!(found.len(), 2);
        assert_eq!(energy(&app), 8);
    }

    #[test]
    fn an_old_button_stays_when_a_new_one_is_made() {
        let mut app = app();
        apply(&mut app, "<button id=\"lightbtn\">Luz</button>");
        let (first, _, _) = buttons(&mut app)[0].clone();
        apply(&mut app, SPEC_EXAMPLE);
        let found = buttons(&mut app);
        assert!(
            found
                .iter()
                .any(|(e, id, _)| *e == first && id == "lightbtn")
        );
        assert!(found.iter().any(|(_, id, _)| id == "light-btn"));
    }

    #[test]
    fn div_is_created_free_and_without_solid() {
        let mut app = app();
        apply(&mut app, "<div id=\"d\"></div>");
        let found = divs(&mut app);
        assert_eq!(found.len(), 1);
        assert_eq!(energy(&app), 10);
        assert_eq!(last(&app), Some(CodeResult::Applied));
        let world = app.world();
        let types = component_types(world, found[0].0);
        assert!(!types.contains(&TypeId::of::<Solid>()));
        // Tiene cuerpo (cae, flota, el material no entra) pero no bloquea al jugador (D-156).
        assert!(types.contains(&TypeId::of::<Collider>()));
        let inspectable = world.get::<Inspectable>(found[0].0).unwrap();
        assert_eq!(inspectable.material, "Estructura");
        assert_eq!(inspectable.hardness, 0);
    }

    #[test]
    fn a_valid_creation_clears_the_line_and_an_error_keeps_it() {
        let mut app = app();
        apply(&mut app, SPEC_EXAMPLE);
        assert_eq!(app.world().resource::<InputLine>().0, "");
        apply(&mut app, "<div></div>");
        assert_eq!(app.world().resource::<InputLine>().0, "");
        apply(&mut app, "<button id=\"a\"");
        assert_eq!(app.world().resource::<InputLine>().0, "<button id=\"a\"");
        apply(&mut app, "<p></p>");
        assert_eq!(app.world().resource::<InputLine>().0, "<p></p>");
    }

    #[test]
    fn denied_keeps_the_line() {
        let mut app = app();
        app.world_mut().resource_mut::<Energy>().0 = 0;
        apply(&mut app, SPEC_EXAMPLE);
        assert_eq!(last(&app), Some(CodeResult::Denied));
        assert_eq!(app.world().resource::<InputLine>().0, SPEC_EXAMPLE);
    }

    #[test]
    fn closing_forgets_the_result_and_the_message() {
        let mut app = app();
        apply(&mut app, "<p></p>");
        assert_eq!(last(&app), Some(CodeResult::Unsupported));
        tap(&mut app, KeyCode::Escape);
        assert_eq!(last(&app), None);
        assert_eq!(app.world().resource::<LastMessage>().0, None);
        // Un resultado que llega con el panel ya cerrado (`NoEffect`) no se pierde.
        app.world_mut().resource_mut::<LastResult>().0 = Some(CodeResult::NoEffect);
        app.update();
        assert_eq!(last(&app), Some(CodeResult::NoEffect));
    }

    fn poured(app: &mut App) -> Vec<SpawnMaterial> {
        let mut cursor = app
            .world_mut()
            .resource_mut::<Messages<SpawnMaterial>>()
            .get_cursor();
        let messages = app.world().resource::<Messages<SpawnMaterial>>();
        cursor.read(messages).copied().collect()
    }

    #[test]
    fn a_div_with_material_pours_it_in_front_of_the_player_and_leaves_no_element() {
        let mut app = app();
        give(&mut app, &[], jar(PourMaterial::Water, 768));
        apply(&mut app, "<div data-material=\"water\"></div>");
        assert_eq!(last(&app), Some(CodeResult::Applied));
        assert_eq!(energy(&app), 10 - MATERIAL_COST);
        // El material se derrama: no queda ningún `div` en el mundo.
        assert!(divs(&mut app).is_empty());
        let messages = poured(&mut app);
        assert_eq!(messages.len(), 1, "{messages:?}");
        let pour = messages[0];
        assert_eq!(pour.material, PourMaterial::Water);
        assert_eq!(pour.size, DIV_SIZE);
        // Delante del jugador (mira a la derecha), a la misma distancia que un botón.
        assert_eq!(pour.center.x, BUTTON_DISTANCE);
        // La línea queda libre para lo siguiente.
        assert_eq!(app.world().resource::<InputLine>().0, "");
    }

    #[test]
    fn decide_a_div_of_wood_costs_energy_and_is_a_body_not_a_pour() {
        let decision = decide(
            "<div id=\"plank\" data-material=\"wood\"></div>",
            10,
            &rich(),
        );
        assert_eq!(decision.result, Some(CodeResult::Applied));
        assert_eq!(decision.cost, MATERIAL_COST);
        let element = decision.element.unwrap();
        assert_eq!(element.body, Some(Material::Wood));
        assert_eq!(element.material, None);
        let denied = decide(
            "<div data-material=\"wood\"></div>",
            MATERIAL_COST - 1,
            &rich(),
        );
        assert_eq!(denied.result, Some(CodeResult::Denied));
        assert_eq!(denied.cost, 0);
    }

    /// D-175: un `div` de madera es un objeto rígido y sólido que se queda en el mundo, de madera
    /// hueca (flota) y con los números de la tabla `Material`.
    #[test]
    fn a_div_of_wood_stays_in_the_world_as_a_solid_wooden_body() {
        let mut app = app();
        give(&mut app, &[(Material::Wood, 1)], Hand::Empty);
        apply(&mut app, "<div id=\"plank\" data-material=\"wood\"></div>");
        assert_eq!(last(&app), Some(CodeResult::Applied));
        assert_eq!(energy(&app), 10 - MATERIAL_COST);
        assert!(poured(&mut app).is_empty(), "no se derrama nada");
        let (entity, id, _) = divs(&mut app)[0].clone();
        assert_eq!(id, "plank");
        let world = app.world();
        assert_eq!(world.get::<Material>(entity), Some(&Material::Wood));
        assert!(world.get::<Solid>(entity).is_some(), "se pisa y se apila");
        assert!(
            world.get::<Hollow>(entity).is_none(),
            "no es un marco hueco"
        );
        assert_eq!(world.get::<PhysicalBody>(entity).unwrap().density, 0.6);
        let inspectable = world.get::<Inspectable>(entity).unwrap();
        assert_eq!(inspectable.material, "Madera");
        assert_eq!(inspectable.hardness, 25);
        assert_eq!(world.get::<Sprite>(entity).unwrap().color, WOOD_COLOR);
    }

    #[test]
    fn sand_and_a_failed_pour_do_not_confuse_each_other() {
        let mut app = app();
        give(&mut app, &[], jar(PourMaterial::Sand, 768));
        apply(&mut app, "<div data-material=\"sand\"></div>");
        assert_eq!(poured(&mut app)[0].material, PourMaterial::Sand);
        // Un material desconocido no derrama nada ni cobra, y conserva la línea.
        app.world_mut()
            .resource_mut::<Messages<SpawnMaterial>>()
            .clear();
        apply(&mut app, "<div data-material=\"lava\"></div>");
        assert_eq!(last(&app), Some(CodeResult::Unsupported));
        assert_eq!(energy(&app), 10 - MATERIAL_COST);
        assert!(poured(&mut app).is_empty());
        assert!(!app.world().resource::<InputLine>().0.is_empty());
    }

    #[test]
    fn a_div_is_drawn_as_a_bright_frame_around_an_almost_invisible_body() {
        let mut app = app();
        apply(&mut app, "<div></div>");
        let (entity, _, _) = divs(&mut app)[0].clone();
        let world = app.world();
        let body = world.get::<Sprite>(entity).unwrap().color.to_srgba();
        assert!(body.alpha < 0.1, "el cuerpo debe verse casi nada: {body:?}");
        assert!(world.get::<Hollow>(entity).is_some());
        let edges = world.get::<Children>(entity).unwrap();
        assert_eq!(edges.len(), 4);
        for edge in edges {
            assert_eq!(world.get::<Sprite>(*edge).unwrap().color, EDGE_COLOR);
        }
        // Un botón no es hueco y no lleva bordes.
        apply(&mut app, SPEC_EXAMPLE);
        let (button, _, _) = buttons(&mut app)[0].clone();
        assert!(app.world().get::<Hollow>(button).is_none());
        // Recién creado queda seleccionado y lleva el contorno del Scanner, pero ningún borde.
        let world = app.world_mut();
        let edges = world
            .query_filtered::<&ChildOf, With<Edge>>()
            .iter(world)
            .filter(|c| c.parent() == button)
            .count();
        assert_eq!(edges, 0);
    }

    #[test]
    fn frame_edges_cover_the_box_without_overlapping_the_corners() {
        let size = DIV_SIZE;
        let edges = frame_edges(size);
        let area: f32 = edges.iter().map(|(s, _)| s.x * s.y).sum();
        let inner = (size.x - 2. * EDGE_PX) * (size.y - 2. * EDGE_PX);
        assert_eq!(area, size.x * size.y - inner);
    }

    #[test]
    fn the_marked_div_lights_its_frame() {
        let mut app = app();
        apply(&mut app, "<div></div>");
        let (entity, _, _) = divs(&mut app)[0].clone();
        app.world_mut().entity_mut(entity).insert(Inspected);
        app.update();
        let world = app.world();
        for edge in world.get::<Children>(entity).unwrap() {
            assert_eq!(
                world.get::<Sprite>(*edge).unwrap().color,
                EDGE_SELECTED_COLOR
            );
        }
        app.world_mut().entity_mut(entity).remove::<Inspected>();
        app.update();
        let world = app.world();
        for edge in world.get::<Children>(entity).unwrap() {
            assert_eq!(world.get::<Sprite>(*edge).unwrap().color, EDGE_COLOR);
        }
    }

    #[test]
    fn second_div_stacks_on_the_first() {
        let mut app = app();
        apply(&mut app, "<div></div>");
        apply(&mut app, "<div></div>");
        let found = divs(&mut app);
        assert_eq!(found.len(), 2);
        let mut ys: Vec<f32> = found.iter().map(|(_, _, p)| p.y).collect();
        ys.sort_by(f32::total_cmp);
        // Cada uno nace `CREATED_DROP` sobre su apoyo; la física los asienta después.
        assert_eq!(ys[1] - ys[0], DIV_SIZE.y + CREATED_DROP);
    }

    #[test]
    fn button_stacks_on_a_div() {
        let mut app = app();
        apply(&mut app, "<div></div>");
        apply(&mut app, SPEC_EXAMPLE);
        let div_top = divs(&mut app)[0].2.y + DIV_SIZE.y / 2.;
        let button = buttons(&mut app)[0].2.y;
        assert_eq!(button, div_top + BUTTON_SIZE.y / 2. + CREATED_DROP);
    }

    #[test]
    fn created_elements_are_physical_bodies_but_only_the_button_is_solid() {
        let mut app = app();
        apply(&mut app, "<div></div>");
        apply(&mut app, SPEC_EXAMPLE);
        let world = app.world_mut();
        let all = world
            .query_filtered::<Entity, (With<Created>, With<Collider>, With<PhysicalBody>)>()
            .iter(world)
            .count();
        assert_eq!(all, 2, "los dos tienen cuerpo físico");
        let solid = world
            .query_filtered::<&Created, With<Solid>>()
            .iter(world)
            .map(|c| c.kind)
            .collect::<Vec<_>>();
        assert_eq!(
            solid,
            vec![Kind::Button],
            "el div hueco no bloquea al jugador"
        );
    }

    #[test]
    fn a_new_element_is_created_a_little_above_its_support_to_let_physics_settle_it() {
        let mut app = app();
        apply(&mut app, SPEC_EXAMPLE);
        let world = app.world_mut();
        let y = world
            .query_filtered::<&Transform, With<Created>>()
            .single(world)
            .unwrap()
            .translation
            .y;
        let support = -(66. / 2.) + BUTTON_SIZE.y / 2.; // pies del jugador de prueba: y = -33
        assert!(y > support, "{y} no está sobre {support}");
    }

    #[test]
    fn errors_keep_the_previous_button_and_the_energy() {
        let mut app = app();
        apply(&mut app, SPEC_EXAMPLE);
        for (source, expected) in [
            ("<p></p>", CodeResult::Unsupported),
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
        // Lo aplicado deja la línea libre.
        assert_eq!(app.world().resource::<InputLine>().0, "");
    }

    #[test]
    fn a_line_over_80_chars_is_cut_without_panic_and_does_not_apply() {
        let mut app = app();
        tap(&mut app, KeyCode::Tab);
        type_text(
            &mut app,
            &format!("<button id=\"{}\">Luz</button>", "a".repeat(90)),
        );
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
        assert_eq!(pos.y, -33. + BUTTON_SIZE.y / 2. + CREATED_DROP);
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
        assert_eq!(
            buttons(&mut app)[0].2.y,
            7. + BUTTON_SIZE.y / 2. + CREATED_DROP
        );
    }

    #[test]
    fn stack_base_ignores_solids_above_the_feet_or_out_of_the_span() {
        let wide = (Vec2::new(0., -43.), Vec2::new(500., 10.)); // cara superior -33
        let tall = (Vec2::new(48., 40.), Vec2::new(20., 20.)); // cara superior 60, sobre los pies
        let far = (Vec2::new(300., -20.), Vec2::new(20., 20.)); // fuera del ancho del botón
        let half = BUTTON_SIZE.x / 2.;
        assert_eq!(stack_base(0., 48., half, &[wide, tall, far], &[]), -33.);
        assert_eq!(stack_base(0., 48., half, &[], &[]), 0.);
        assert_eq!(stack_base(100., 48., half, &[tall, wide], &[]), 60.);
    }

    /// Un elemento creado como (centro, mitad) de la caja.
    fn created_box(x: f32, base: f32, size: Vec2) -> (Vec2, Vec2) {
        (Vec2::new(x, base + size.y / 2.), size / 2.)
    }

    #[test]
    fn stack_base_rests_on_a_created_element() {
        let div = created_box(48., 0., DIV_SIZE);
        assert_eq!(stack_base(0., 48., 20., &[], &[div]), 48.);
    }

    #[test]
    fn stack_base_stacks_repeatedly() {
        let pile: Vec<_> = (0..3)
            .map(|i| created_box(48., i as f32 * 48., DIV_SIZE))
            .collect();
        assert_eq!(stack_base(0., 48., 20., &[], &pile), 144.);
    }

    #[test]
    fn stack_base_ignores_created_elements_off_to_the_side() {
        let far = created_box(300., 0., DIV_SIZE);
        assert_eq!(stack_base(0., 48., 20., &[], &[far]), 0.);
    }

    #[test]
    fn stack_base_ignores_a_created_element_floating_above_the_base() {
        let floating = created_box(48., 30., DIV_SIZE);
        assert_eq!(stack_base(0., 48., 20., &[], &[floating]), 0.);
    }

    #[test]
    fn stack_base_with_many_created_terminates() {
        let pile: Vec<_> = (0..200).map(|_| created_box(48., 0., DIV_SIZE)).collect();
        assert_eq!(stack_base(0., 48., 20., &[], &pile), 48.);
    }

    #[test]
    fn decide_keeps_the_parser_message_in_spanish() {
        let broken = decide("<button id=\"a\"", 10, &rich());
        assert_eq!(broken.result, Some(CodeResult::SyntaxError));
        assert!(broken.message.as_deref().is_some_and(|m| !m.is_empty()));
        let div = decide("<p></p>", 10, &rich());
        assert_eq!(div.result, Some(CodeResult::Unsupported));
        assert!(div.message.as_deref().is_some_and(|m| !m.is_empty()));
        let two = decide("<button>a</button><button>b</button>", 10, &rich());
        assert!(two.message.is_some());
        assert_eq!(decide(SPEC_EXAMPLE, 10, &rich()).message, None);
    }

    #[test]
    fn the_message_follows_the_last_attempt_and_clears_on_success() {
        let mut app = app();
        apply(&mut app, "<p></p>");
        let message = app.world().resource::<LastMessage>().0.clone();
        assert!(message.is_some_and(|m| !m.is_empty()));
        apply(&mut app, "<button id=\"a\"");
        assert!(app.world().resource::<LastMessage>().0.is_some());
        apply(&mut app, SPEC_EXAMPLE);
        assert_eq!(app.world().resource::<LastMessage>().0, None);
        // La línea vacía no es un intento: no toca el mensaje.
        apply(&mut app, "<p></p>");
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
