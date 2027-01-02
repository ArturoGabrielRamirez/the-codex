use std::borrow::Cow;

use bevy::prelude::*;

mod hand;
mod health;
mod stamina;

pub use hand::{
    COLLECT_DROPS_PER_SEC, CONTAINER_DROPS, CollectMaterial, Container, ContainerKind, DIV_DROPS,
    DropInWorld, Dropped, Fill, Hand, Inventory, LooseUnit, MaterialCollected, MaterialPoured,
    PourOrigin,
};
pub use health::{
    DAMAGE_GRACE_SECS, Damage, Died, Grace, Heal, Health, PLAYER_START_HEARTS, QUARTERS_PER_HEART,
};
pub use stamina::{
    CHARGED_KICK_COST, RECOVER_DELAY_SECS, RECOVER_MOVING, RECOVER_STILL, STAMINA_MAX, Stamina,
};

/// La identidad de diseño no depende del Entity que asigne Bevy al crear la sala.
#[derive(Component)]
pub struct Inspectable {
    pub id: Cow<'static, str>,
    pub material: &'static str,
    pub hardness: u8,
}

/// El elemento HTML que forma el objeto, tal como se escribiría. El panel del Hacker Mode lo
/// muestra en la fila `html:`. Es opcional: sin él la fila no aparece. Todo objeto del mundo es
/// un elemento (D-010); este texto es lo que el jugador aprende a leer y a escribir.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct HtmlSource(pub Cow<'static, str>);

/// El `id` del botón que el objeto espera que el jugador cree (su listener, D-008). El panel del
/// Hacker Mode lo muestra en la fila `escucha:`. Es opcional: sin él la fila no aparece.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct Listens(pub Cow<'static, str>);

/// El evento que dispara el listener del objeto y lo que hace, en palabras: el panel del Hacker
/// Mode lo muestra en la fila `evento:` como `click → abrir` ([D-171]). `event` es el nombre real
/// del evento en la web (`click`); así el jugador lo reconoce cuando aprenda JS.
///
/// [D-171]: ../../../docs/07-audit/decision-log.md
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct ListenEvent {
    pub event: &'static str,
    pub action: Cow<'static, str>,
}

/// El script del listener, en JS. En la slice el panel lo muestra siempre como `???`: el texto
/// queda para cuando el jugador aprenda JS y vuelva a leerlo ([D-008], [D-171]).
///
/// [D-008]: ../../../docs/07-audit/decision-log.md
/// [D-171]: ../../../docs/07-audit/decision-log.md
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct ListenerScript(pub Cow<'static, str>);

/// El `HtmlSource` de un objeto se completa cuando el jugador crea un botón con ese `id`: hasta
/// entonces muestra lo que tenga (por ejemplo `???`). Al cumplirse, el texto pasa a `then` y este
/// componente se quita: lo descubierto queda descubierto.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct HtmlReveal {
    pub when_button_id: &'static str,
    pub then: Cow<'static, str>,
}

/// Marca al personaje controlado por el teclado. Siempre tiene mano e inventario.
#[derive(Component)]
#[require(Hand, Inventory, Stamina)]
pub struct Player;

/// Caja de colisión, centrada en el `Transform` de la entidad.
#[derive(Component, Clone, Copy, Debug)]
pub struct Collider {
    /// Mitad del ancho y del alto.
    pub half: Vec2,
}

/// Marca a las entidades con `Collider` que el jugador no puede atravesar.
#[derive(Component)]
pub struct Solid;

/// Los ids de `Discovered` que el objeto enseña al jugador la primera vez que el panel del Hacker
/// Mode lo muestra con el modo abierto. Sirve para cualquier secreto: la entrada del Codex es dato
/// del objeto y el Hacker Mode no sabe de qué se trata (D-158).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiscoversOnInspect(pub &'static [&'static str]);

/// Un objeto con cuerpo físico ([D-156], [D-157]): cae por su peso, se apoya en lo que tenga debajo
/// (piso, otro objeto o arena) y en el agua flota o se hunde según su `density`. Hace falta un
/// `Collider`; con `Solid` además el material no lo atraviesa. Quien lo crea (el editor) solo lo
/// coloca; `codex_world` lo asienta.
///
/// [D-156]: ../../../docs/07-audit/decision-log.md
/// [D-157]: ../../../docs/07-audit/decision-log.md
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct PhysicalBody {
    /// Densidad respecto del agua (1,0): menos flota, más se hunde. Provisoria por material.
    pub density: f32,
}

/// Marca al `Inspectable` que muestra el panel del Hacker Mode.
///
/// Hay un solo objeto marcado a la vez. La selección de S3 mueve la marca de uno a otro.
#[derive(Component)]
pub struct Inspected;

/// Objeto oculto: no se ve y el Scanner no lo elige (D-153). Quien lo crea le pone también
/// `Visibility::Hidden`. El comando `/scan` lo revela si está al alcance del Scanner; el mundo
/// puede revelarlo antes por su causa (la luz, para el panel). Al revelarse se quitan los dos.
#[derive(Component)]
pub struct Unscanned;

/// Un dibujo que el Hacker Mode no convierte en código: el fondo, los velos, lo que lleva el
/// jugador y lo que dibuja el propio modo.
#[derive(Component)]
pub struct NoCode;

/// El dibujo de los materiales de la simulación: en Hacker Mode son letras de su propio color.
#[derive(Component)]
pub struct MaterialView;

#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub enum Simulation {
    #[default]
    Running,
    Paused,
}

/// La sala se reinició porque el jugador murió (D-151): `codex_world` ya devolvió al jugador a su
/// lugar, rehízo la grilla de materiales y la caja de madera. Quien tenga estado propio de la sala
/// (los elementos que el jugador creó, la Energy) lo reinicia al leer este mensaje.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoomReset;

/// El jugador descansó en un santuario ([D-151], `PROPUESTA` H5): quien tenga estado propio que se
/// recupera al descansar (la Energy) lo restaura al leer este mensaje.
///
/// [D-151]: ../../../docs/07-audit/decision-log.md
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rested;

/// Id del control que el panel de luz espera (spec de la slice, D-114 y D-125).
pub const LIGHT_BUTTON_ID: &str = "light-btn";

/// Id del control que la compuerta espera (spec de la slice, R-S1, [D-170]).
///
/// [D-170]: ../../../docs/07-audit/decision-log.md
pub const GATE_BUTTON_ID: &str = "gate-btn";

/// El jugador pulsó en el mundo un control creado por HTML.
///
/// Lo emite el frente de código (S3); el mundo solo lo lee.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct ControlPressed {
    pub id: String,
}

/// El mundo reaccionó a un `ControlPressed`: había algo que respondiera a ese id.
///
/// Lo emite el sistema que maneja el control; el frente de código lo usa para dar feedback.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct ControlHandled {
    pub id: String,
}

/// Resultado de aplicar código o de pulsar un control creado con código ([D-084]).
///
/// [D-084]: ../../../docs/07-audit/decision-log.md
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeResult {
    Applied,
    /// Lo produce la pulsación de un botón cuando nadie la escucha.
    NoEffect,
    Unsupported,
    SyntaxError,
    Denied,
}

impl CodeResult {
    /// Nombre en inglés, tal cual, como se muestra en el panel.
    pub fn label(self) -> &'static str {
        match self {
            CodeResult::Applied => "Applied",
            CodeResult::NoEffect => "NoEffect",
            CodeResult::Unsupported => "Unsupported",
            CodeResult::SyntaxError => "SyntaxError",
            CodeResult::Denied => "Denied",
        }
    }
}

/// Algo que pasó en la sala y a lo que alguien puede querer reaccionar (hoy, NAVI). Quien lo
/// emite no sabe quién escucha. El santuario ya avisa con [`Rested`].
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum Happened {
    /// El jugador saltó desde el suelo.
    PlayerJumped,
    /// El Mímico mordió al jugador y le hizo daño.
    MimicBit,
    /// Naranjoso vio al jugador y se puso en alerta.
    NaranjosoSpotted,
    /// La patada de Naranjoso le hizo daño al jugador.
    NaranjosoKicked,
    /// El jugador creó un `button`.
    ButtonCreated,
    /// El jugador creó un `div` sin material.
    BareDivCreated,
    /// Se pulsó un botón creado y nada del mundo respondió.
    ButtonWithoutEffect { button: Entity, id: String },
    /// El jugador aplicó una línea de HTML y dio este resultado. Nunca es `NoEffect`, que sale
    /// de pulsar un botón ([`Happened::ButtonWithoutEffect`]). Los comandos no avisan.
    CodeRun(CodeResult),
}

/// Algo del juego le enseñó al jugador un concepto o un hallazgo. El Codex lo escucha y
/// desbloquea la entrada con ese `id`. Quien lo emite no sabe nada del Codex (D-155).
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Discovered {
    pub id: Cow<'static, str>,
}

impl Discovered {
    pub fn new(id: &'static str) -> Self {
        Self {
            id: Cow::Borrowed(id),
        }
    }
}

/// De qué material rígido está hecho un objeto ([D-175]): la tabla única de la
/// [matriz de materiales]. Hoy solo la madera tiene comportamiento (arde, flota y se moja); el resto
/// de la tabla ya tiene sus números para cuando haga falta, sin repetirlos en cada objeto.
///
/// [D-175]: ../../../docs/07-audit/decision-log.md
/// [matriz de materiales]: ../../../docs/03-systems/materials-matrix.md
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Stone,
    Wood,
    Metal,
    Glass,
    Ice,
    /// Bloque débil: se rompe con patadas.
    Weak,
}

/// Qué tan pesado es, en la escala de la matriz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mass {
    Low,
    Medium,
    High,
}

/// Los números de un [`Material`], tal cual la matriz (se ajustan jugando).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialProps {
    /// Cómo lo muestra el Scanner.
    pub name: &'static str,
    /// De 0 (se rompe con la patada básica) a 100 (irrompible por medios físicos).
    pub hardness: u8,
    pub mass: Mass,
    /// Temperatura a la que se enciende, si arde.
    pub ignition: Option<f32>,
    /// Temperatura a la que se funde, si lo hace.
    pub melts_at: Option<f32>,
    pub conductivity: f32,
    pub acid_resistance: f32,
    /// Densidad respecto del agua del objeto **hueco** que se crea por defecto
    /// ([D-176]); la maciza (un tronco) se hunde y todavía no existe. `None`: sin definir.
    ///
    /// [D-176]: ../../../docs/07-audit/decision-log.md
    pub hollow_density: Option<f32>,
}

impl Material {
    pub fn props(self) -> MaterialProps {
        let (name, hardness, mass, ignition, melts_at, conductivity, acid_resistance, density) =
            match self {
                Material::Stone => ("Piedra", 60, Mass::High, None, Some(1200.), 0., 0.4, None),
                Material::Wood => (
                    "Madera",
                    25,
                    Mass::Medium,
                    Some(300.),
                    None,
                    0.,
                    0.2,
                    Some(0.6),
                ),
                Material::Metal => ("Metal", 80, Mass::High, None, Some(1500.), 1., 0.7, None),
                Material::Glass => ("Vidrio", 30, Mass::Medium, None, Some(1400.), 0., 1., None),
                Material::Ice => ("Hielo", 20, Mass::Medium, None, Some(0.), 0.3, 0.5, None),
                Material::Weak => ("Bloque débil", 5, Mass::Low, None, None, 0., 0.1, None),
            };
        MaterialProps {
            name,
            hardness,
            mass,
            ignition,
            melts_at,
            conductivity,
            acid_resistance,
            hollow_density: density,
        }
    }
}

/// Material de la simulación que el jugador puede derramar escribiendo un `div` con
/// `data-material` (I-23). Es el nombre del material, no una celda: `codex_world` lo traduce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PourMaterial {
    Water,
    Sand,
    /// Ceniza: granular como la arena, pero flota en el agua ([D-182]).
    ///
    /// [D-182]: ../../../docs/07-audit/decision-log.md
    Ash,
}

/// El jugador pidió derramar un material en una zona del mundo: la grilla de simulación se
/// llena con él en las celdas libres de esa zona y, desde ahí, el material se comporta como
/// cualquier otro (D-004: solo la simulación mueve el material).
///
/// Lo emite el frente de código (el `div` con material y volcar el recipiente); el mundo lo
/// atiende y responde con [`MaterialPoured`]. `center` y `size` están en píxeles de mundo, como el
/// `Transform` y el `Collider` de un objeto.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct SpawnMaterial {
    pub center: Vec2,
    pub size: Vec2,
    pub material: PourMaterial,
    /// Tope de gotas: el mundo llena como mucho esta cantidad de celdas libres. Es lo que tiene el
    /// recipiente, así el material no se crea ([D-181]).
    ///
    /// [D-181]: ../../../docs/07-audit/decision-log.md
    pub max_drops: u16,
    /// Quién lo pidió. El mundo lo devuelve igual en la respuesta.
    pub origin: PourOrigin,
    /// En píxeles por segundo. Con `Vec2::ZERO` (el `div`) llena la caja de una vez; con velocidad
    /// (volcar) el mundo larga gotas en vuelo que se vuelven celdas al tocar algo.
    pub velocity: Vec2,
}

/// Estado del panel de luz. Una vez `On`, no vuelve a `Off`.
#[derive(Component, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightPanelState {
    #[default]
    Off,
    On,
}

/// Estado de la compuerta ([D-170]). Una vez `Open`, no vuelve a `Closed`: ni al morir.
///
/// [D-170]: ../../../docs/07-audit/decision-log.md
#[derive(Component, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateState {
    #[default]
    Closed,
    Open,
}

#[cfg(test)]
mod material_tests {
    use super::*;

    #[test]
    fn the_wood_row_matches_the_materials_matrix() {
        let wood = Material::Wood.props();
        assert_eq!(wood.name, "Madera");
        assert_eq!(wood.hardness, 25);
        assert_eq!(wood.mass, Mass::Medium);
        assert_eq!(wood.ignition, Some(300.));
        assert_eq!(wood.hollow_density, Some(0.6));
        // Hueca flota: menos que el agua.
        assert!(wood.hollow_density.unwrap() < 1.);
    }

    #[test]
    fn every_material_has_a_name_and_only_wood_burns() {
        for material in [
            Material::Stone,
            Material::Wood,
            Material::Metal,
            Material::Glass,
            Material::Ice,
            Material::Weak,
        ] {
            let props = material.props();
            assert!(!props.name.is_empty());
            assert_eq!(props.ignition.is_some(), material == Material::Wood);
        }
    }
}
