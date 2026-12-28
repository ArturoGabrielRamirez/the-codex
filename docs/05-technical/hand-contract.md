# Contrato de la mano

> **Estado:** `FIRME` desde [D-185](../07-audit/decision-log.md#d-185), que lo acuerdan Horacio y Arturo. Las reglas de juego vienen de [D-181](../07-audit/decision-log.md#d-181), [D-184](../07-audit/decision-log.md#d-184) y [D-194](../07-audit/decision-log.md#d-194): qué se recoge, con qué tecla, cuánto lleva un recipiente y a qué velocidad junta.
>
> **Revisión de Arturo (2026-12-23):** acepta la ampliación del contrato que trae el PR #86: `SpawnMaterial` con `max_drops`, `origin` y `velocity`, `MaterialPoured`, `PourOrigin`, `Container::remove` y `DIV_DROPS`. Las tres observaciones que hizo quedaron así: el comentario de `MaterialPoured` se corrigió y las otras dos están en la [deuda](#6-deuda).
>
> **Resumen:** un módulo `hand` en `codex_core` con los tipos que comparten los dos frentes (la mano, el recipiente, la unidad suelta y el inventario mínimo) y los mensajes para juntar gotas, derramarlas con confirmación y dejar cosas en el mundo. La grilla de la simulación sigue siendo del mundo: el frente de código pide y el mundo responde, igual que derramar con `SpawnMaterial` ([D-004](../07-audit/decision-log.md#d-004)).

## 1. Dónde estamos

| Pieza | Estado |
|---|---|
| Tipos y mensajes | El módulo `hand` de `codex_core` tiene los de la [sección 3](#3-diseño). `Player` trae siempre `Hand` e `Inventory`. |
| Simulación | `codex_sim::Grid::take_in` saca celdas de una zona empezando por arriba. En `codex_world`, `pour.rs` atiende `SpawnMaterial`, que derrama hasta un tope de gotas, y `CollectMaterial`, y responde con `MaterialPoured` y `MaterialCollected`; `drops.rs` atiende `DropInWorld`. |
| Recoger, juntar y volcar | `codex_hack` lee `G` para recoger, hace juntar solo al recipiente en la mano y lo vuelca mientras se mantiene el click izquierdo, hacia el cursor. |
| Inventario | Pestaña del Codex en `codex_book`: `I` la abre, `Enter` equipa o guarda y `G` tira. |
| Energy | Privada de `codex_hack` (`Energy`, base 10). El HUD (`hud.rs`) la muestra como barra debajo de los corazones, con el nivel del recipiente al lado. |
| Falta | Los slots (A-INV), soltar unidades al romper (A-DROP) y agarrar un **recipiente** del mundo con `E` (los recipientes todavía no son `Grabbable`: hay que decidir cómo junta uno agarrado). Agarrar y soltar **cajas** con `E` ya está (A-PUSH, [D-189](../07-audit/decision-log.md#d-189)). Al morir, `respawn` ya vacía los recipientes y devuelve al inventario los tirados. No hay soporte de joystick (B-CTRL). |

## 2. Qué tiene que cubrir

- Recoger unidades sueltas con `G` ([D-184](../07-audit/decision-log.md#d-184)).
- Equipar y tirar desde la pestaña *Inventario* del Codex.
- El frasco en la mano junta solo lo que llega a su caja, a media altura del cuerpo, unas 150 gotas por segundo, hasta 768 ([D-181](../07-audit/decision-log.md#d-181), [D-194](../07-audit/decision-log.md#d-194)).
- La bolsa en la mano junta arena mientras se mantiene `E`, de una franja bajo los pies: 6 px de alto, con el ancho del cuerpo y 3 px a cada lado. No usa la caja de media altura ([D-195](../07-audit/decision-log.md#d-195)).
- Mantener el click izquierdo vuelca el recipiente de la mano hacia el cursor, unas 150 gotas por segundo ([D-194](../07-audit/decision-log.md#d-194), [D-196](../07-audit/decision-log.md#d-196)).
- Agarrar un frasco vacío del mundo también lo pone en la mano y junta igual (A-PUSH, de Arturo).
- El nivel del recipiente se ve junto a la Energy.
- Al morir, el recipiente se conserva y su contenido se pierde ([D-026](../07-audit/decision-log.md#d-026)).

## 3. Diseño

### Tipos

```rust
// codex_core::hand

/// Gotas que lleva un recipiente lleno: tres `div` de 256 (D-181).
pub const CONTAINER_DROPS: u16 = 768;
/// Gotas por segundo que junta un recipiente en la mano (D-184, provisorio).
pub const COLLECT_DROPS_PER_SEC: f32 = 150.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerKind {
    /// Solo líquidos.
    Jar,
    /// Solo granulares.
    Bag,
}

/// Lo que hay adentro: un material por vez (D-181).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fill {
    pub material: PourMaterial,
    pub drops: u16,
}

/// Un frasco o una bolsa. Es dato en el inventario y en la mano, y componente cuando está en el mundo.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Container {
    pub kind: ContainerKind,
    pub fill: Option<Fill>,
}

/// Qué tiene el jugador en la mano. Va en la entidad `Player`.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hand {
    #[default]
    Empty,
    /// Recipiente equipado desde el inventario (B-REC).
    Equipped(Container),
    /// Objeto del mundo agarrado con `E` (A-PUSH). Si tiene `Container`, junta igual.
    Grabbed(Entity),
}

/// Unidad suelta en el mundo: se recoge con `G`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LooseUnit(pub Material);

/// Inventario mínimo. Va en la entidad `Player`. Arturo lo extiende con los slots por categoría (A-INV).
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    pub units: Vec<(Material, u16)>,
    pub containers: Vec<Container>,
}
```

`DIV_DROPS = 256` son las gotas que derrama un `div` con material. `Container::remove(drops)` saca hasta esa cantidad y deja el recipiente vacío al llegar a 0. `PourOrigin` dice quién pidió un derrame: `Div` o `Hand`.

`Inventory` trae los métodos que usa el frente de código: `add_unit`, `take_unit`, `store_container` y `take_container`. Sus firmas son estables: A-INV resuelve los slots por categoría por dentro, sin cambiarlas.

### Mensajes

| Mensaje | Quién lo emite | Quién lo atiende | Para qué |
|---|---|---|---|
| `CollectMaterial { center, size, kind, material, max_drops }` | Código (B-REC), cada frame con el mundo andando | Mundo | Saca hasta `max_drops` celdas de la caja del recipiente. `kind` dice qué acepta; `material` es el que ya tiene, si tiene. |
| `MaterialCollected { material, drops }` | Mundo | Código | Cuántas gotas sacó y de qué. El código las suma al recipiente de la mano. |
| `SpawnMaterial { center, size, material, max_drops, origin, velocity }` | Código: el `div` con material y volcar con el click | Mundo | Llena hasta `max_drops` celdas libres de la caja, empezando por la fila de abajo, si `velocity` es cero (el `div`); con velocidad (volcar), lanza gotas en vuelo que se vuelven celdas al tocar algo. `max_drops` es lo que tiene el recipiente, como mucho `DIV_DROPS`. Se atiende también con el mundo en pausa. |
| `MaterialPoured { material, drops, origin }` | Mundo, una respuesta por pedido aunque sea 0 | Código | Con `velocity` cero (el `div`), las celdas que de verdad llenó: el código descuenta solo eso del recipiente de la mano. Con velocidad (volcar), las gotas lanzadas, o sea `max_drops`, antes de que caigan: ya se descontaron al enviar. `origin` repite el del pedido. |
| `DropInWorld { item, at }` | Cualquiera: Tirar y la tecla de prueba (código), romper (A-DROP) y, más adelante, los enemigos ([I-48](../07-audit/ideas.md#i-48)) | Mundo | Pone en el mundo una `LooseUnit` o un `Container` con física. `item` es `Dropped::Unit(Material)` o `Dropped::Container(Container)`. |

`center` y `size` van en píxeles de mundo, como en `SpawnMaterial`. Se sacan primero las celdas de arriba, para que el nivel baje desde la superficie.

### Reglas

- **Tirar** (inventario, `G`) emite `DropInWorld`. **Soltar** (`E`) suelta lo agarrado y solo deja la mano en `Hand::Empty`, sin `DropInWorld`.
- Se junta solo con `Simulation::Running`: el Codex y el Hacker Mode pausan.
- Fuego, humo y vapor no se juntan; el frasco no acepta granulares ni la bolsa líquidos.
- El recipiente deja de pedir cuando llega a `CONTAINER_DROPS`.
- **Cada derrame se paga donde sale:** las gotas del `div` se descuentan del recipiente en la mano al llegar `MaterialPoured`, y solo si la mano sigue con ese material. Las de volcar se descuentan al enviar el pedido, porque el chorro ya es material en vuelo: cambiar de recipiente antes de la respuesta no las duplica. La Energy y las unidades del `div` se cobran al aplicar.
- **Volcar tiene un solo pedido en vuelo:** no vuelve a pedir hasta la respuesta con `origin: Hand`, que se lee también con el mundo en pausa. Mientras espera, el chorro acumula gotas, así la velocidad no cambia.
- Solo se vuelca con `Simulation::Running`, y mientras se mantiene el click el recipiente no junta.
- Al morir ([D-187](../07-audit/decision-log.md#d-187)): `respawn` vacía el `fill` del recipiente en la mano y en el inventario. Las unidades tiradas llevan `RoomObject` y se van con la sala. Los recipientes tirados no: `respawn` los devuelve vacíos al inventario.
- `G` recoge la `LooseUnit` más cercana al alcance del jugador, si hay una.
- En joystick, `X` recoge si lo más cercano es una unidad suelta y si no agarra ([D-184](../07-audit/decision-log.md#d-184)). Se resuelve cuando entre B-CTRL: el sistema de recoger corre antes que el de agarrar y, si recogió, consume el botón.

## 4. Quién hace qué

| Pieza | Quién | Dónde |
|---|---|---|
| Módulo `hand` y sus mensajes, el tope de `SpawnMaterial` y `MaterialPoured` | Juntos: lo escribe Horacio, lo revisa Arturo | `codex_core` |
| `Grid::take_in` (sacar celdas de una zona), el derrame con tope y respuesta, y los sistemas que atienden `CollectMaterial` y `DropInWorld`, en versión mínima | Horacio, en el cambio común; lo revisa Arturo | `codex_sim`, `codex_world` |
| `G`, juntar, volcar con el click, juntar granulares con `E`, pestaña *Inventario* con Equipar y Tirar, nivel en el HUD, tecla de prueba | Horacio (B-REC) | `codex_hack`, `codex_book` |
| Slots por categoría | Arturo (A-INV) | Sobre `Inventory` |
| Romper y dejar unidades sueltas | Arturo (A-DROP) | Emite `DropInWorld` |
| Agarrar y soltar objetos con `E` | Arturo (A-PUSH) | Escribe `Hand::Grabbed` y `Hand::Empty` (hecho para lo `Grabbable`: una caja a la vez, hasta cierto peso) |
| Al morir, vaciar los recipientes y devolver al inventario los tirados | Arturo, fuera del cambio común | `respawn` (hecho) |

## 5. Cómo se prueba

Con placeholders, sin sprites ([team-plan](../06-production/team-plan.md#arte-con-ia)).

- **Tests:** `G` con una unidad al alcance suma 1 al inventario y la unidad desaparece; el frasco tocando agua junta unas 150 gotas en 1 s y se detiene lleno; la bolsa no junta agua; equipar y tirar mueven el recipiente sin perder gotas; en pausa no se junta; mantener el click vuelca unas 150 gotas por segundo y no pide más de lo que hay; pausar con un pedido en vuelo no traba el click; la respuesta de un `div` no libera el pedido de volcar; en `codex_game`, el agua que sale del frasco es la misma que aparece en la grilla.
- **A mano, en la sala de pruebas:** la unidad suelta es un cuadradito del color de su material; el recipiente en la mano, un rectángulo al costado del jugador, a media altura; la Energy, una barra debajo de los corazones; el nivel, un ícono con barra a su derecha.
- **Teclas de prueba:** `F7` emite `DropInWorld` con una madera frente al jugador, para probar `G` sin esperar a A-DROP; `F9` guarda un frasco vacío en el inventario, `F10` una bolsa vacía, `Shift+F10` una bolsa llena de ceniza (hasta que la madera al arder la deje) y `F12` tira una piedra delante del jugador (`F11` es pantalla completa), para probar equipar y juntar sin esperar al cofre; `F4` pone delante del jugador una caja liviana, un bloque pesado y un brasero que no se mueve, para probar patear (`F`), empujar y agarrar (`E`).

## 6. Deuda

Un recipiente puede estar en `Hand::Equipped(Container)` o en `Hand::Grabbed(Entity)` con un `Container`. Hoy solo el equipado junta y vuelca: `ask_for_drops` y `pour_from_hand` no miran el agarrado, así que el agarrado no junta hasta que se unifique. Sirve para la slice; después se unifica en una sola forma para no duplicar la lógica de juntar ([D-185](../07-audit/decision-log.md#d-185)).

`SpawnMaterial` elige el modo con `velocity`: cero llena la caja y otro valor lanza un chorro. Un enum (caja o chorro) lo diría sin depender de un valor especial.

`MaterialPoured` no lleva un id de pedido, solo `origin`. El `div` se descuenta al llegar la respuesta, del recipiente que esté en la mano en ese momento: si el jugador lo cambia entre el pedido y la respuesta, le cobra a otro con el mismo material o no cobra. La respuesta tarda uno o dos cuadros, así que es muy difícil que pase. Ningún test lo cubre. Volcar no tiene este problema, porque descuenta al enviar.
