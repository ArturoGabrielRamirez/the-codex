# La compuerta `gate-btn`: diseño

> Estado: aprobado como [D-169](../../07-audit/decision-log.md#d-169) a [D-174](../../07-audit/decision-log.md#d-174); ejecutado en `feat/gate-btn` ([PR #60](https://github.com/ArturoGabrielRamirez/the-codex/pull/60)) · Frente B, Horacio · Fuentes: [vertical-slice-spec](../../06-production/vertical-slice-spec.md) (Pantalla 2, «Las 4 soluciones de la pared», V-3, V-5), [D-003](../../07-audit/decision-log.md#d-003), [D-004](../../07-audit/decision-log.md#d-004), [D-008](../../07-audit/decision-log.md#d-008), [D-009](../../07-audit/decision-log.md#d-009), [D-102](../../07-audit/decision-log.md#d-102), [D-126](../../07-audit/decision-log.md#d-126), [D-151](../../07-audit/decision-log.md#d-151), [D-153](../../07-audit/decision-log.md#d-153), [D-155](../../07-audit/decision-log.md#d-155), [D-159](../../07-audit/decision-log.md#d-159), [D-169](../../07-audit/decision-log.md#d-169), [Q-134](../../07-audit/open-questions.md#q-134)

## Intención

La pared de la pantalla 2 tiene cuatro soluciones; la primera (R-S1) es **el botón que falta**: una compuerta trae un listener ya escrito que espera un `<button id="gate-btn">`, el jugador lo lee, escribe el botón y al pulsarlo la compuerta se abre ([D-008](../../07-audit/decision-log.md#d-008)). Es la mitad pedagógica de la pared y la prueba de V-5: con `gatebtn` el botón aparece (`Applied`) pero no abre nada (`NoEffect`), y el jugador tiene que entender por qué.

La idea que se enseña es cómo funciona la web de verdad ([D-004](../../07-audit/decision-log.md#d-004)): **un botón solo no hace nada; funciona porque algo lo está esperando y dispara una acción**. Se enseña sin sintaxis de JavaScript, que en la slice no se aprende. El código JS del listener existe pero queda oculto como `???`: es el candado de conocimiento que se abre en W3, cuando el jugador vuelve a leer y modificar ese listener ([D-008](../../07-audit/decision-log.md#d-008), *Missing Button* → *Reactive Button*).

## Alcance: un sistema en la sala de pruebas

Fase 2 ([D-159](../../07-audit/decision-log.md#d-159)): cada sistema se construye y se prueba solo en la sala de pruebas. Ubicar la compuerta en la pantalla 2 es de la fase 3, con los mapas. Cómo se pasa de la pantalla 1 a la 2 no está definido y no frena esto.

## Objetivos

1. Una **compuerta** sólida en la sala de pruebas que bloquea el paso a un nicho junto a la pared derecha.
2. Pulsar un botón creado con `id="gate-btn"` la abre: sube y deja de ser sólida. Cualquier otro `id` da `NoEffect` (sistema actual).
3. Al inspeccionarla, el panel del Hacker Mode muestra **qué espera** (`escucha:`), **qué evento dispara la acción** (`evento:`) y que **hay un script que todavía no se puede leer** (`script: ???`, atenuado).
4. El **panel de luz** muestra las mismas filas `evento:` y `script:`.
5. Al pulsar un botón, un **pulso** visible recorre el piso desde el botón hasta el objeto que lo escucha, le enciende medio contorno y, si estaba oculto, lo revela ([D-174](../../07-audit/decision-log.md#d-174)); si nadie escucha, se apaga en el botón.
6. Una entrada de **concepto** en el Codex, «Mecanismos que esperan», que desbloquea el primero de los dos objetos que se inspeccione.

## No objetivos

- Ejecutar JavaScript (spike S2, después de la slice). La lógica de la compuerta es Rust.
- La entrada `js.event-listener` del Codex o mostrar el JS real: llegan en W3.
- La salida de la pantalla 2, su posición final y su arte (fase 3, Arturo).
- Cerrar la compuerta: una vez abierta, queda abierta.
- Un mecanismo genérico de listener ([D-169](../../07-audit/decision-log.md#d-169)).

## Anti-objetivos

- Que el `???` del script compita con el de `SIGN_01`. `SIGN_01` es *la* pista para volver de la slice ([D-126](../../07-audit/decision-log.md#d-126), V-9): el `???` del script va atenuado y **no desbloquea nada** en el Codex.
- Que la compuerta se abra por otra vía que no sea su listener (la patada no la rompe: es más dura que la pared de piedra).
- Que el jugador tenga que entender sintaxis de JS para resolver R-S1.

## Comportamiento

### La compuerta

| Aspecto | Regla | Origen |
|---|---|---|
| Visibilidad | Visible desde el inicio, no oculta: «está ahí, a la vista». Sin `Unscanned`: el Scanner la elige también a oscuras. Se dibuja debajo del velo de oscuridad, como el resto de la sala (se ve apenas hasta que se enciende la luz) | Horacio; línea de NAVI de la spec. La capa de dibujo: propuesta |
| Luz | Responde siempre, haya luz o no | Horacio; [D-003](../../07-audit/decision-log.md#d-003) |
| Abrir | `ControlPressed { id: "gate-btn" }` → responde `ControlHandled`, sube y quita `Solid` | Spec, R-S1 |
| Otro id | No responde → `NoEffect` y aviso `gatebtn: NoEffect` (ya existe) | Spec, V-5 |
| Al morir | Queda abierta, igual que el panel de luz queda encendido. Si [Q-134](../../07-audit/open-questions.md#q-134) se decide distinto, cambian los dos juntos | Horacio |
| Costo | El botón cuesta 1 Energy como cualquier `button` (ya existe) | [D-102](../../07-audit/decision-log.md#d-102) |
| Material | Al abrirse deja de frenar agua y arena: lo que haya del otro lado pasa. Lo que frena el material es el `Collider` (`sim_view::sync_solids`), no `Solid`: al abrir hay que quitar o mover también el `Collider` | Propuesta |

Datos provisorios (propuesta): `id` `GATE_01`, material `Metal`, dureza 80 (más que la piedra, 60). Rectángulo de color como arte. Posición: x ≈ 400, apoyada en el piso, alto suficiente para que el jugador no la salte; el nicho va de la compuerta a la pared derecha.

Animación al abrirse (propuesta): sube en ~0,5 s hasta quedar fuera del paso; el `Solid` y el `Collider` se quitan al empezar a subir, para que no aplaste al jugador.

Como la compuerta es visible y el panel de luz nace oculto, lo habitual es que el jugador inspeccione primero la compuerta: es ella la que muestra la primera fila `evento:` y desbloquea el concepto del Codex. Está bien así: lo desbloquea el primero que se inspeccione.

### Lo que muestra el panel del Hacker Mode

```
GATE_01
material: Metal        dureza: 80
html:     <div id="GATE_01">???</div>
escucha:  gate-btn
evento:   click → abrir
script:   ???                         ← color atenuado
```

- `escucha:` ya existe (`Listens`).
- `evento:` es nuevo: el nombre real del evento (`click`, [D-009](../../07-audit/decision-log.md#d-009)) y la acción en palabras. Es una palabra, no sintaxis; en W3 el jugador la reconoce en `addEventListener("click", …)`.
- `script:` es nuevo: muestra `???` en un color atenuado. El texto JS real se guarda en el objeto para W3, pero en la slice no se muestra nunca.
- `html:` arranca con `???` y se completa al crear el botón, igual que el panel de luz (`HtmlReveal`): `<div id="GATE_01"><button id="gate-btn"></button></div>`.
- Panel de luz: `evento: click → encender`, `script: ???`.
- Las filas nuevas se ocultan en objetos que no las tienen, como `escucha:`.

### El pulso

Al pulsar un botón con `E`:

- Si algún objeto responde (`ControlHandled`), un pulso menta sale del borde de abajo del botón y recorre la parte de arriba de lo sólido que se apoya en el piso (piso, pedestal, caja, botones creados), subiendo y bajando por cada escalón, hasta la base de ese objeto. Va a velocidad constante (~500 px/s). Una plataforma que flota no cuenta, ni la arena ni el agua. La reacción del objeto (abrir, encender) ya está en marcha ([D-174](../../07-audit/decision-log.md#d-174)).
- Al llegar, el objeto se ilumina con el contorno de `/scan` hasta la mitad: el borde de abajo y los dos lados suben desde la base hasta la mitad de su alto, y después se apaga.
- Si nadie responde (`NoEffect`), el pulso sale y se apaga cerca del botón, con el color de fallo, junto al aviso que ya existe.
- El pulso viaja **también hacia un objeto oculto** (`Unscanned`, como el panel de luz antes de `/scan`): es otra manera de encontrar lo oculto (Horacio). Al llegar, **lo revela** con la misma materialización que `/scan` + `E`: activar un mecanismo oculto con su botón lo hace aparecer ([D-174](../../07-audit/decision-log.md#d-174)).
- El pulso lo dibuja el Hacker Mode: busca el objeto con `Listens` de ese `id` y su posición. No depende de `codex_world` ([D-169](../../07-audit/decision-log.md#d-169)).

Sirve a V-3 (lo que apareció al escribir es distinto de lo que pasó al pulsar) y a V-5 (el error se ve, no solo se lee).

### El Codex

Entrada nueva de clase **Concepto**, en el grupo **MUNDO** del menú (no JS: el grupo JS no aparece en la slice; en W3 `js.event-listener` puede remitir a esta), «Mecanismos que esperan»: algunos objetos esperan un control con cierto `id` y hacen algo cuando ocurre su evento. Se desbloquea la primera vez que el panel muestra una fila `evento:` (el primero que se inspeccione entre el panel de luz y la compuerta); el segundo no suma nada, porque desbloquear algo ya desbloqueado no hace nada. Sigue el patrón de `discover_rows`, que hoy desbloquea `html.id` al mostrar `escucha:`. Texto definitivo de la entrada: Horacio.

## Contrato (`codex_core`)

Cambio común pequeño, a acordar con Arturo e integrar antes (team-plan, «Cómo se integra»):

- `GATE_BUTTON_ID: &str = "gate-btn"`, junto a `LIGHT_BUTTON_ID`.
- `ListenEvent { event: &'static str, action: Cow<'static, str> }`: la fila `evento:`.
- `ListenerScript(Cow<'static, str>)`: el script del listener. El panel lo muestra como `???` en la slice.

## Enfoques

| | Enfoque | A favor | En contra |
|---|---|---|---|
| **A** (elegido) | Compuerta con su propio estado y sistema en `codex_world`, copiando el patrón del panel de luz; en el contrato solo lo que el Hacker Mode necesita mostrar y encontrar | Cambio chico; no toca el panel de luz, que funciona y es de Arturo | Repite unas 20 líneas del panel |
| B | Un mecanismo genérico: un sistema atiende a todo `Listens` y cada objeto define su reacción; el panel se rehace encima | Sirve para mecanismos futuros y para la vuelta de W3 | Reescribe código que funciona; diseña con dos casos que todavía no muestran qué tienen en común |

Se descartó la compuerta en `codex_hack`: lo sólido y lo que bloquea el paso es del mundo, y el Hacker Mode no depende de `codex_world`.

Elegido A por Horacio. [D-169](../../07-audit/decision-log.md#d-169) fija cuándo pasar a B: con un tercer mecanismo que responda a un control, o un caso que muestre una relación real entre ellos.

## Quién toca qué

- `codex_core`: las tres piezas del contrato.
- `codex_world`: la compuerta y su sistema, al lado del panel de luz; las filas nuevas del panel de luz. Es el crate de Arturo: el PR lo revisa él.
- `codex_hack`: las filas `evento:` y `script:` del panel, el pulso y el desbloqueo del concepto.
- `codex_book`: la entrada «Mecanismos que esperan».
- `codex_game`: pruebas de integración con los plugins reales (abrir con `gate-btn`, `NoEffect` con `gatebtn`, la compuerta abierta tras morir).

## Lo que queda para quien construye

- Posición exacta, alto y color de la compuerta y del nicho, dentro de lo dicho.
- Duración y forma del pulso y de la subida.
- El `id` del Codex del concepto, con el prefijo del grupo MUNDO.
- Texto JS que se guarda en `ListenerScript` (no se muestra en la slice).
