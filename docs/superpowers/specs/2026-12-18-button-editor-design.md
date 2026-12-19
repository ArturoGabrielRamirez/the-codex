# Editor de HTML y botón del mundo (S3, segunda pieza)

> Estado: implementado; **partes sustituidas** por [D-139](../../07-audit/decision-log.md#d-139) (varios elementos, sin reemplazo gratis) y [D-141](../../07-audit/decision-log.md#d-141) (el panel abre sin objeto), la línea se vacía al crear ([D-140](../../07-audit/decision-log.md#d-140)) y ↑ ya no es historial ([D-142](../../07-audit/decision-log.md#d-142)) · Origen: conversación del 2026-12-18 con Horacio · Fuentes: [prototype-roadmap](../../06-production/prototype-roadmap.md) (fila S3), [vertical-slice-spec](../../06-production/vertical-slice-spec.md) (la primera creación, errores didácticos, controles), [editor-grammar](../../05-technical/editor-grammar.md), [engine-evaluation](../../05-technical/engine-evaluation.md) (E4), [D-008, [D-009](../../07-audit/decision-log.md#d-009), [D-084](../../07-audit/decision-log.md#d-084)](../../07-audit/decision-log.md) · Continúa [el Scanner](2026-12-18-scanner-selection-design.md).

## Intención

El Scanner ya elige y resalta objetos, y el panel de luz de Arturo ya espera un control con `id="light-btn"`, pero **nada puede crear ese control ni pulsarlo**. Esta pieza cierra el criterio de S3: *crear un botón, observar un `id` incorrecto, corregirlo y accionar el panel del mundo de Arturo.* Es el primer momento en que el jugador escribe HTML real y el mundo responde.

El objetivo no es un editor completo. Es el camino mínimo, con sintaxis real ([D-009](../../07-audit/decision-log.md#d-009): lo que se escribe funciona igual en un navegador), que enseña una cosa: **el `id` tiene que coincidir con lo que el mundo espera**.

**Alcance:** solo `button`. El `div` (con y sin material) es la pieza siguiente.

## Qué hace el jugador

1. Con el panel de luz a la vista, pulsa `Tab`, escribe en la línea `> _` del panel: `<button id="light-btn">Luz</button>` y pulsa `Ctrl+Enter`.
2. El panel muestra `resultado: Applied`. Cuesta 1 Energy. Al cerrar con `Esc`, hay un botón en el piso, delante de donde estaba parado. La sala sigue oscura.
3. Se acerca y pulsa `E`. Si el `id` es `light-btn`, el panel de luz se enciende y la sala se revela.
4. Si escribió `lightbtn`, el botón aparece igual (`Applied`), pero al pulsar `E` no pasa nada: el botón parpadea y la pista dice `lightbtn: NoEffect` unos segundos. Sin daño y sin costo.
5. Abre el panel, escribe el HTML corregido y `Ctrl+Enter`. **Reemplaza** al botón anterior en su mismo lugar y **no cobra Energy** (spec: "corregir el identificador no vuelve a cobrar").

```
 Panel (Hacker Mode)                      Mundo
 ┌ light-panel ─────────────┐             ░░░ sala oscura ░░░
 │ id:        light-panel   │                  ▮ panel
 │ material:  Circuito      │            ☻→ ▭   ← botón, 48 px delante
 │ > <button id="light-btn">│
 │ resultado: Applied       │            E cerca del botón → luz
 │ energy: 9                │
 └──────────────────────────┘
```

## Entrega 0: contrato en `codex_core` (primero, a revisión de Arturo)

Tres cambios chicos y mecánicos. Se integran antes que el resto, como pide el [team-plan](../../06-production/team-plan.md#cómo-se-integra):

1. **`ControlHandled { id: String }`**, `Message`. Lo emite el mundo cuando un listener **reconoce** el `id` de un `ControlPressed`, haya o no cambiado algo. Sin este mensaje, "ya estaba encendido" y "nadie escucha ese `id`" son indistinguibles. El sistema `press_light_button` de `codex_world` lo emite cuando `id == LIGHT_BUTTON_ID`, y la compuerta de S1 lo reutilizará.
2. **`Player` pasa a `codex_core`**, con `pub use codex_core::Player` en `codex_world` para que nada de afuera cambie. Quita la dependencia de `codex_hack` hacia `codex_world` que introdujo el Scanner.
3. **`Inspectable.id` pasa de `&'static str` a `Cow<'static, str>`.** Un botón creado con código tiene un `id` que escribió el jugador: no puede ser `'static`. `Cow` deja las construcciones existentes casi iguales (`"light-panel".into()`).

## Piezas

- **`codex_html` (crate nuevo, sin Bevy).** `parse(source: &str) -> Result<Vec<Element>, CodeError>`. Usa `html5ever` (E4 de la evaluación técnica), parseando un fragmento. `Element` lleva etiqueta, atributos y texto. `CodeError` es `SyntaxError(String)` o `Unsupported(String)`. Reglas de esta pieza:
  - Solo `button`. Cualquier otra etiqueta (incluido `div`, hasta la pieza siguiente) → `Unsupported` con un mensaje del tipo "todavía no sabés cómo funciona esto" (editor-grammar, principio 3). Nunca `SyntaxError` para algo válido.
  - Atributos permitidos: `id`, `class`, `type`, `data-*`. `style`, `on…` y cualquier otro → `Unsupported`.
  - HTML roto (errores de análisis que reporta el parser, como una etiqueta sin cerrar) → `SyntaxError`.
  - Línea vacía: no es un error ni cuesta nada.
  - Más de un elemento en una aplicación → `Unsupported` (una creación por vez).
- **Editor (`codex_hack`).** Con el panel abierto, `Ctrl+Enter` aplica la línea `> _`. Pasa por `codex_html`, cobra la Energy y crea o reemplaza el botón. El resultado queda en una fila `resultado:` del panel. `Enter` solo no hace nada.
- **Energy provisional (`codex_hack`, privada).** Contador con base 10 y costo 1 por aplicación nueva. Sin Energy suficiente → `Denied`. Reemplazar un botón no cobra. No hay recarga todavía (no existen santuarios jugables). Cuando Arturo tenga la suya, se reemplaza.
- **Botón (`codex_hack`).** Entidad con `Inspectable { id: <el del jugador>, material: "Interfaz", hardness: 0 }`, sprite provisional de color de acento cálido (guía de estilo: "lo interactuable"), **no sólida**. Aparece a 48 px del jugador en el sentido en que miraba (último movimiento horizontal, derecha por defecto), con la base apoyada en el piso. Hay a lo sumo un botón creado por el jugador en la sala: aplicar de nuevo lo reemplaza en su sitio.
- **Pulsar (`codex_hack`).** Con el modo cerrado, `E` a `PRESS_RADIUS` (provisional, 80 px) del botón emite `ControlPressed { id }`. Un fotograma después, si no llegó ningún `ControlHandled` con ese `id`, el resultado es `NoEffect`. Si llegó, el botón parpadea en el color de éxito. `NoEffect` hace parpadear el botón en otro color y muestra `<id>: NoEffect` en la pista unos 2 segundos.

## Metas, no metas y anti-metas

**Metas:** que el error de `id` se vea y se corrija sin frustración; HTML real con errores claros; que el parser sirva tal cual para el `div` y los demás elementos de W1; que el contrato nuevo lo use la compuerta de S1 sin rehacerlo.

**No metas:** el `div` y los materiales; bloques o editor visual; CSS y JS; NAVI, sonido y Codex (los otros dos niveles de feedback de [D-084](../../07-audit/decision-log.md#d-084)); hacer que el Scanner revele el panel; la recarga de Energy; el layout (el botón no se coloca por reglas, I-21).

**Anti-metas:** cobrar por corregir un `id`; que `SyntaxError` aparezca para HTML válido; que el parser acepte en silencio lo que el navegador rechazaría; que el panel se rompa o quede en un estado raro con texto basura o muy largo; que `E` o `Ctrl+Enter` actúen cuando no corresponde (`E` con el panel abierto es una letra más).

## Restricciones

- Sintaxis real ([D-009](../../07-audit/decision-log.md#d-009)) y `Unsupported` en vez de `SyntaxError` para lo válido pero no habilitado.
- Con el panel abierto todas las teclas escriben salvo `Esc` y `Ctrl+Enter` (spec, controles; [D-134](../../07-audit/decision-log.md#d-134)).
- El mundo está pausado con el panel abierto: aplicar no avanza la simulación. `E` solo funciona con el modo cerrado.
- `Tab` solo abre y `Esc` solo cierra ([D-134](../../07-audit/decision-log.md#d-134)); no se cambia.
- No se toca otra cosa de `codex_world` que la emisión de `ControlHandled` y el `pub use` de `Player`.
- Documentos en español, identificadores en inglés. Lo nuevo entra como `PROPUESTA` y se registra con `D-xxx` al aprobarse.

## Enfoques considerados

**Dónde aparece el botón.** (1) Junto al objeto seleccionado. (2) Delante del jugador. (3) En un lugar fijo de la sala. **Elegido: 2**, decisión de Horacio. La regla "lo que se crea depende de dónde se crea" queda como [I-21](../../07-audit/ideas.md#i-21).

**Parser.** (1) Crate `codex_html` con `html5ever`. (2) Tokenizador a mano en el mismo crate. (3) Todo dentro de `codex_hack`. **Elegido: 1**, decisión de Horacio: sintaxis real, probado sin Bevy y reutilizable para el `div`.

**Cómo se sabe `NoEffect`.** (1) Mensaje de vuelta `ControlHandled`. (2) Deducirlo comparando con los `id` conocidos. (3) Dejarlo para después. **Elegido: 1**, decisión de Horacio: no se desactualiza con cada listener nuevo.

**Alcance.** Solo `button`; el `div` va después. Decisión de Horacio.

## Llamadas que hice yo (a revisar)

- `Ctrl+Enter` aplica (como dice la spec) y `Enter` solo no hace nada.
- Corregir = **reemplazar** el botón anterior en su sitio y sin cobrar. La spec dice que corregir no cobra pero no dice cómo se corrige; con un editor de una línea que crea elementos, reemplazar es lo más simple.
- Un solo elemento por aplicación y un solo botón del jugador en la sala.
- `Inspectable.id` como `Cow<'static, str>` (la alternativa era `String`, que obliga a tocar más construcciones, o filtrar memoria con `Box::leak`).
- Valores provisionales: `PRESS_RADIUS` = 80 px, distancia de aparición = 48 px, parpadeo corto, mensaje de la pista de ~2 s.
- El texto del botón (`Luz`) se guarda pero no se dibuja todavía.
- `Player` se mueve a `codex_core` en esta pieza (Entrega 0) en lugar de dejar la dependencia hacia `codex_world`.
- `Denied` cuando falta Energy, que es el estado que ya define la spec.
- **Orden al aplicar: validar, cobrar, crear.** `SyntaxError`, `Unsupported`, `Denied` y la línea vacía **no cobran** y dejan intacto el botón anterior. Solo `Applied` cuesta, y únicamente si crea un botón nuevo.
- **Reemplazar es gratis siempre** (aunque cambie el texto o el `id`), no solo cuando "corrige". Distinguir una corrección de otra creación pediría un criterio y datos que esta pieza provisional no necesita. Se revisa cuando Energy sea la real.
- **`Ctrl+Enter` actúa sobre la sala, no sobre el objeto seleccionado:** crea o reemplaza *el* botón del jugador, aunque el panel esté abierto sobre otro objeto (sala = documento, [D-010](../../07-audit/decision-log.md#d-010)). El botón creado es `Inspectable` y el Scanner puede seleccionarlo, y el panel muestra su `id` en solo lectura. Ese es el camino para "observar un `id` incorrecto". La spec dice "abrir editor sobre lo seleccionado con `Enter`"; eso se retoma cuando haya más de un tipo de objeto editable.
- **Pulsar con la luz ya encendida es un éxito idempotente:** `ControlHandled` se emite igual, el botón parpadea en el color de éxito y no pasa nada más. Apagar la luz con el mismo botón queda fuera, como ya se decidió.

## Lo que queda para quien lo construya

- Cómo parsear un fragmento con `html5ever` y recoger sus errores de análisis (puede hacer falta `markup5ever_rcdom` o un `TreeSink` propio); si la dependencia no compila con la versión de Rust del proyecto, avisar antes de cambiar de parser.
- Qué errores de análisis cuentan como `SyntaxError` y cuáles son tolerables en un fragmento.
- El orden de sistemas para que `ControlHandled` llegue a tiempo, sabiendo que un `Message` se puede leer hasta dos fotogramas después de emitido.
- Cómo se dibuja y se actualiza la fila `resultado:` y la de Energy en el panel sin romper la línea de entrada.
- Pruebas: parser (casos válidos, `Unsupported`, `SyntaxError`, vacío); aplicar (cobra, no cobra al reemplazar, `Denied` sin Energy); botón (posición, uno solo, no sólido); pulsar (`Handled`, `NoEffect`, fuera del radio, con el panel abierto); el recorrido completo con el panel de luz real.

## Registro posterior

Al aprobarse: registrar `D-xxx` en el [decision log](../../07-audit/decision-log.md), anotar I-21 como derivada y actualizar la tabla de controles de la spec (la selección ya no es por mouse, [D-137](../../07-audit/decision-log.md#d-137)).
