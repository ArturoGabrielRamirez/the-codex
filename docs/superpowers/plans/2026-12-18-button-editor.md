# Editor de HTML y botón del mundo Implementation Plan

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado. Vigente: [D-138](../../07-audit/decision-log.md#d-138). Superado por: [D-139](../../07-audit/decision-log.md#d-139) (varios elementos), [D-140](../../07-audit/decision-log.md#d-140) (la línea se libera al crear) y [D-142](../../07-audit/decision-log.md#d-142) (↑ ya no es historial).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que el jugador escriba `<button id="light-btn">Luz</button>` en el panel del Hacker Mode, lo aplique con `Ctrl+Enter`, lo pulse con `E` en el mundo y encienda el panel de luz de Arturo; con un `id` equivocado el botón existe pero da `NoEffect`.

**Architecture:** Un crate nuevo `codex_html` (sin Bevy) que parsea HTML real con `html5ever` y valida el subconjunto habilitado. En `codex_hack`, un módulo `editor.rs` decide el resultado (`decide`, función pura) y lo aplica (Energy provisional, botón del mundo); otro módulo, `button.rs`, maneja `E`, `ControlPressed`/`ControlHandled` y el feedback. Antes de todo, una **Entrega 0** cambia tres cosas de `codex_core` para que la revise Arturo.

**Tech Stack:** Bevy 0.17.3, `html5ever` y `markup5ever_rcdom` (versión 0.40.x, a confirmar con `cargo`), Rust 1.93.1.

**Spec:** [button-editor-design](../specs/2026-12-18-button-editor-design.md). Continúa [el Scanner](2026-12-18-scanner-selection.md).

**Ramas:** la Task 1 va en su propia rama `feat/s3-contract-editor`, desde `dev`, para que Arturo la revise y mergee primero. Las Tasks 2 a 6 van en `feat/s3-button-editor`, desde `dev` ya con la Task 1. Requiere que el Scanner (`feat/s3-html-scanner`) esté integrado en `dev`; si no lo está, ramificar encima de él.

## Global Constraints

- Sintaxis real: lo que se escribe funciona igual en un navegador ([D-009](../../07-audit/decision-log.md#d-009)). Lo válido pero no habilitado es `Unsupported`, nunca `SyntaxError`.
- Habilitado en esta pieza: etiqueta `button`; atributos `id`, `class`, `type` y `data-*`. Todo lo demás → `Unsupported`. HTML roto → `SyntaxError`.
- Una creación por aplicación; un solo botón del jugador por sala; `Ctrl+Enter` actúa sobre la sala, no sobre el objeto seleccionado.
- Orden al aplicar: **validar, cobrar, crear**. `SyntaxError`, `Unsupported`, `Denied` y la línea vacía no cobran y dejan intacto el botón anterior. Crear uno nuevo cuesta 1 Energy; reemplazar es gratis.
- Energy provisional: base `10`, costo `1`, sin recarga. Privada de `codex_hack`.
- Valores provisionales: `PRESS_RADIUS = 80.` px, `BUTTON_DISTANCE = 48.` px, parpadeo `0.25` s, aviso en la pista `2.` s.
- Con el panel abierto todas las teclas escriben salvo `Esc` y `Ctrl+Enter`; `E` solo pulsa con el modo cerrado. `Tab` solo abre y `Esc` solo cierra ([D-134](../../07-audit/decision-log.md#d-134)).
- Colores: botón `#ee9d53` (acento cálido), éxito `#b8e3cb` (menta), fallo `#9d4834`.
- Documentos en español, identificadores en inglés. `cargo test --workspace --locked` en verde antes de cada commit (la primera vez que cambie `Cargo.lock`, sin `--locked`).

## Review Focus

- **Línea más larga que `MAX_LINE` (40):** se corta sin pánico, y el ejemplo de la spec (35 caracteres) entra completo. Prueba en Task 3.
- **Sin `Player` en la escena:** aplicar no hace nada, no cobra y no entra en pánico. Prueba en Task 3.
- **`E` con el panel abierto:** escribe la letra y no pulsa nada. Prueba en Task 5.
- **`E` repetida mientras hay una pulsación pendiente:** no emite otra y no duplica el resultado. Prueba en Task 5.
- **`id=""` o `id` con espacios:** el botón se crea y su pulsación da `NoEffect`, sin pánico. Prueba en Task 5.

---

### Task 1: Entrega 0, contrato en `codex_core` (rama `feat/s3-contract-editor`)

**Files:**
- Modify: `crates/codex_core/src/lib.rs` (`Player`, `ControlHandled`, `Inspectable.id`)
- Modify: `crates/codex_world/src/movement.rs` (quitar la definición de `Player`), `crates/codex_world/src/lib.rs` (re-export, mensaje y emisión)
- Modify: `crates/codex_hack/Cargo.toml` (quitar `codex_world`), `crates/codex_hack/src/scanner.rs`, `lib.rs`, `panel.rs` (imports y construcciones de `Inspectable`)
- Modify: `crates/codex_game/src/main.rs`, `CHANGELOG.md`

**Interfaces:**
- Produces (en `codex_core`):
  - `#[derive(Component)] pub struct Player;` (movida de `codex_world`).
  - `#[derive(Message, Clone, Debug, PartialEq, Eq)] pub struct ControlHandled { pub id: String }`.
  - `Inspectable { pub id: Cow<'static, str>, pub material: &'static str, pub hardness: u8 }`.
- `codex_world` mantiene `pub use codex_core::Player` para no romper importaciones externas.

- [ ] **Step 1: Pruebas en `codex_world`** (módulo `tests`, junto a las del panel de luz), con un lector de `ControlHandled`:
  - `handled_is_emitted_for_the_light_button_id`: `ControlPressed { id: "light-btn" }` → un `ControlHandled { id: "light-btn" }`.
  - `handled_is_emitted_even_when_already_on`: dos pulsaciones del id correcto → dos `ControlHandled`.
  - `no_handled_for_a_wrong_id`: `ControlPressed { id: "lightbtn" }` → ninguno.

- [ ] **Step 2: Correr y ver que falla.** Run: `cargo test -p codex_world handled` · Expected: no compila (`ControlHandled` no existe).

- [ ] **Step 3: Implementar el contrato.** Agregar `Player` y `ControlHandled` a `codex_core`; cambiar el tipo de `Inspectable.id`; en `codex_world` registrar `add_message::<ControlHandled>()` y hacer que `press_light_button` escriba un `ControlHandled` cuando `control.id == LIGHT_BUTTON_ID`, antes de comprobar el estado. Actualizar todas las construcciones (`id: "…".into()`) y las lecturas (`&object.id`, `object.id.to_string()`) en `codex_world`, `codex_hack` y `codex_game`. Quitar `codex_world` de las dependencias de `codex_hack` y apuntar sus usos de `Player` a `codex_core`.

- [ ] **Step 4: Verificar.** Run: `cargo test --workspace` · Expected: todo en verde y `Cargo.lock` actualizado.

- [ ] **Step 5: CHANGELOG y commit.** En `[Sin publicar]`, bajo "Cambiado": el contrato de `codex_core` (qué se mueve y por qué).

```bash
git add Cargo.lock CHANGELOG.md crates
git commit -m "Ampliar el contrato de codex_core para el editor de HTML de S3"
```

- [ ] **Step 6: Avisar a Arturo.** Abrir el PR a `dev` pidiéndole revisión: toca `movement.rs` (mover `Player`) y `press_light_button` (emitir `ControlHandled`). Las Tasks 2 a 6 esperan a que esté integrado.

---

### Task 2: Parser `codex_html`

**Files:**
- Modify: `Cargo.toml` (miembro `crates/codex_html` y dependencias `html5ever`, `markup5ever_rcdom` en `[workspace.dependencies]`)
- Create: `crates/codex_html/Cargo.toml`, `crates/codex_html/src/lib.rs`

**Interfaces:**
- Produces:
  - `pub struct Element { pub tag: String, pub attrs: Vec<(String, String)>, pub text: String }` con `pub fn attr(&self, name: &str) -> Option<&str>`.
  - `pub enum CodeError { SyntaxError(String), Unsupported(String) }` (`Debug`, `PartialEq`, `Eq`, `Clone`).
  - `pub fn parse(source: &str) -> Result<Vec<Element>, CodeError>`: elementos de primer nivel, en orden; `Ok(vec![])` si no hay nada que no sea espacio.

- [ ] **Step 1: Pruebas** (en `lib.rs`, `mod tests`):
  - `parses_the_spec_example`: `<button id="light-btn">Luz</button>` → un `Element` con `tag == "button"`, `attr("id") == Some("light-btn")`, `text == "Luz"`.
  - `is_case_and_quote_insensitive`: `<BUTTON ID='x'>a</BUTTON>` → `tag "button"`, `attr("id") == Some("x")`.
  - `empty_or_blank_is_ok_and_empty`: `""` y `"   "` → `Ok(vec![])`.
  - `unknown_tag_is_unsupported`: `<div></div>` y `<button><b>x</b></button>` → `Unsupported`.
  - `forbidden_attributes_are_unsupported`: `style="…"`, `onclick="…"`, `href="…"` → `Unsupported`; `class`, `type`, `data-x` → ok.
  - `loose_text_is_unsupported`: `hola` y `<button id="a">x</button> hola` → `Unsupported`.
  - `broken_html_is_a_syntax_error`: `<button id="a"` y `<button id="a>x</button>` → `SyntaxError`.
  - `two_elements_are_returned_in_order`: dos botones → dos `Element`.

- [ ] **Step 2: Correr y ver que falla.** Run: `cargo test -p codex_html` · Expected: no compila (el crate no tiene `parse`).

- [ ] **Step 3: Implementar `parse`.** Parsear como fragmento con contexto `body` usando `html5ever` y `markup5ever_rcdom`; recorrer el árbol y validar etiqueta y atributos recursivamente; recoger los errores de análisis que reporta el parser y convertirlos en `SyntaxError` (decidir y documentar con un comentario qué errores son tolerables en un fragmento). Si las versiones de `html5ever` y `markup5ever_rcdom` no compilan con Rust 1.93.1, detenerse y avisar antes de cambiar de parser.

- [ ] **Step 4: Correr.** Run: `cargo test -p codex_html` · Expected: todo en verde.

- [ ] **Step 5: Commit.**

```bash
git add Cargo.toml Cargo.lock crates/codex_html
git commit -m "Agregar codex_html: parser del subconjunto HTML con button"
```

---

### Task 3: Editor: decidir, cobrar y crear el botón

**Files:**
- Modify: `crates/codex_hack/Cargo.toml` (`codex_html.workspace = true`), `crates/codex_hack/src/lib.rs` (`mod editor;` y `EditorPlugin` en `HackPlugin`)
- Create: `crates/codex_hack/src/editor.rs`

**Interfaces:**
- Consumes: `codex_html::{parse, Element, CodeError}`; `crate::panel::InputLine` (`pub(crate)`); `codex_core::{Player, Inspectable}`; `crate::HackMode`.
- Produces (todo en `editor.rs`, `pub(crate)` salvo lo dicho):
  - `enum CodeResult { Applied, NoEffect, Unsupported, SyntaxError, Denied }` con `fn label(self) -> &'static str` (el nombre en inglés, tal cual).
  - `#[derive(Resource)] struct Energy(pub u32)` con `Default` = 10, y `const APPLY_COST: u32 = 1`.
  - `#[derive(Resource, Default)] struct LastResult(pub Option<CodeResult>)`.
  - `struct Decision { pub result: CodeResult, pub button: Option<NewButton>, pub cost: u32 }` y `struct NewButton { pub id: String, pub text: String }`.
  - `fn decide(source: &str, energy: u32, has_button: bool) -> Decision`.
  - `#[derive(Component)] struct CreatedButton`; `pub(crate) const BUTTON_DISTANCE: f32 = 48.` y `BUTTON_SIZE: Vec2 = Vec2::new(40., 20.)`.
  - `fn button_position(player: Vec2, player_half_height: f32, facing: f32) -> Vec2`.
  - `#[derive(Resource)] struct Facing(pub f32)` (default `1.`) y el sistema `track_facing`.
  - `pub(crate) struct EditorPlugin`.

- [ ] **Step 1: Pruebas puras:**
  - `decide_applies_a_valid_button_and_charges`: `decide("<button id=\"light-btn\">Luz</button>", 10, false)` → `Applied`, `cost 1`, `button` con ese `id` y texto `Luz`.
  - `decide_replacing_is_free`: igual con `has_button = true` → `Applied`, `cost 0`, con `button`.
  - `decide_errors_never_charge`: `<div></div>` → `Unsupported`; `<button id="a"` → `SyntaxError`; ambos `cost 0` y `button None`.
  - `decide_without_energy_is_denied`: energía `0`, `has_button = false` → `Denied`, `cost 0`, `button None`; con `has_button = true` y energía `0` → `Applied` (reemplazar es gratis).
  - `decide_blank_is_a_no_op`: `""` → `button None`, `cost 0` y sin resultado nuevo (documentar con qué variante o con `Option` se representa; la línea vacía no cambia `LastResult`).
  - `decide_two_elements_is_unsupported`: dos botones → `Unsupported`.
  - `button_position_goes_in_front_and_on_the_floor`: `button_position(Vec2::new(0., 0.), 33., 1.)` → `x == 48.` e `y == -33. + BUTTON_SIZE.y / 2.`; con `facing -1.` → `x == -48.`.

- [ ] **Step 2: Pruebas de ECS** (app con `MinimalPlugins`, `ButtonInput<KeyCode>`, `Simulation`, `HackPlugin`; un `Player` con `Transform` y `Sprite::from_color(.., Vec2::new(36., 66.))`; un objeto `Inspectable` cercano para poder abrir el panel; la línea se escribe directo en `InputLine` con el panel abierto; `Ctrl+Enter` = presionar `ControlLeft` y `Enter`):
  - `ctrl_enter_creates_one_button_in_front_of_the_player`: tras aplicar hay un solo `CreatedButton` con el `Inspectable.id` escrito, a 48 px a la derecha, no sólido (sin `Collider`), y `Energy` baja a 9.
  - `enter_alone_does_nothing`.
  - `applying_again_replaces_the_button_in_place_without_charging`: segunda aplicación con otro `id` → sigue habiendo uno, misma posición, `Energy` sigue en 9, `id` nuevo.
  - `errors_keep_the_previous_button_and_the_energy`.
  - `facing_follows_the_last_horizontal_move`: mover el `Player` a la izquierda y aplicar → el botón queda a la izquierda.
  - `applying_without_a_player_does_nothing`: sin `Player`, `Ctrl+Enter` no crea nada, no cobra y no entra en pánico. *(Review Focus)*
  - `a_line_longer_than_the_limit_is_cut_without_panic_and_the_spec_example_fits`: la línea de 35 caracteres de la spec se aplica entera. *(Review Focus)*
  - `ctrl_enter_does_nothing_while_closed`.

- [ ] **Step 3: Correr y ver que fallan.** Run: `cargo test -p codex_hack editor` · Expected: no compila.

- [ ] **Step 4: Implementar** `decide` (validar, luego cobrar, luego crear; sin pánico con entradas raras), `button_position`, `track_facing` (compara la `x` del `Player` con la del fotograma anterior en un `Local`) y `EditorPlugin`. El sistema `apply_code` corre en `Update` con el modo `Open`, detecta `Enter` recién pulsada con `ControlLeft` o `ControlRight` apretada, lee `InputLine`, llama a `decide`, descuenta la Energy, guarda `LastResult` y crea o reemplaza el `CreatedButton`: `Inspectable { id, material: "Interfaz", hardness: 0 }`, `Sprite::from_color` con el color del botón y `BUTTON_SIZE`, z `0.5`. La mitad de la altura del jugador sale de su `Sprite.custom_size`, no de una constante de otro crate. La línea de entrada no se vacía al aplicar.

- [ ] **Step 5: Correr.** Run: `cargo test --workspace --locked` · Expected: todo en verde.

- [ ] **Step 6: Commit.**

```bash
git add Cargo.lock crates/codex_hack
git commit -m "Aplicar HTML con Ctrl+Enter: validar, cobrar y crear el boton"
```

---

### Task 4: Filas `resultado:` y `energy:` en el panel

**Files:**
- Modify: `crates/codex_hack/src/panel.rs`

**Interfaces:**
- Consumes: `LastResult`, `Energy`, `CodeResult::label` (Task 3).
- Produces: componentes `ResultText` y `EnergyText` (`pub(crate)`), dos filas debajo de la línea de entrada y encima de `[ESC] Reanudar`. No son `RowLabel`: el test existente que cuenta etiquetas no cambia.

- [ ] **Step 1: Pruebas** (helpers de `panel.rs`, `text::<M>`):
  - `result_row_starts_empty_and_shows_the_last_result`: al inicio `resultado: -`; tras aplicar un botón válido `resultado: Applied`; tras un error `resultado: Unsupported`.
  - `energy_row_follows_the_energy`: `energy: 10`, luego `energy: 9` tras crear un botón.
  - `existing_label_test_still_passes`: la prueba actual de etiquetas sigue en verde sin tocarla.

- [ ] **Step 2: Correr y ver que fallan.** Run: `cargo test -p codex_hack panel` · Expected: FAIL (los componentes no existen).

- [ ] **Step 3: Implementar** las dos filas en `spawn_ui` con el mismo estilo que el resto (`label(.., VALUE, font)`) y un sistema que las actualice solo cuando cambian `LastResult` o `Energy`.

- [ ] **Step 4: Correr.** Run: `cargo test --workspace --locked` · Expected: todo en verde.

- [ ] **Step 5: Commit.**

```bash
git add crates/codex_hack/src/panel.rs
git commit -m "Mostrar el resultado y la Energy en el panel del Hacker Mode"
```

---

### Task 5: Pulsar el botón con `E`, `ControlHandled` y feedback

**Files:**
- Create: `crates/codex_hack/src/button.rs`
- Modify: `crates/codex_hack/src/lib.rs` (`mod button;` y `ButtonPlugin`), `crates/codex_hack/src/panel.rs` (la pista respeta el aviso)

**Interfaces:**
- Consumes: `CreatedButton`, `LastResult`, `CodeResult` (Task 3); `ControlPressed`, `ControlHandled`, `Player` de `codex_core`.
- Produces (`button.rs`):
  - `pub(crate) const PRESS_RADIUS: f32 = 80.` y `const PRESS_RESOLVE_FRAMES: u32 = 2`.
  - `#[derive(Resource, Default)] struct Pending(Option<PendingPress>)` con `struct PendingPress { id: String, handled: bool, frames: u32 }`.
  - `#[derive(Resource, Default)] pub(crate) struct Notice(pub Option<(String, Timer)>)`: texto temporal para la pista.
  - `#[derive(Component)] struct Flash(Timer)`.
  - `pub(crate) struct ButtonPlugin`: registra `ControlPressed` y `ControlHandled` con `add_message` (idempotente) y los sistemas `press_button` (con el modo `Closed`), `collect_handled` y `resolve_press` (siempre), `tick_flash` y `tick_notice`.

- [ ] **Step 1: Pruebas** (app con `HackPlugin` y un oyente de prueba que, ante `ControlPressed { id: "light-btn" }`, escribe `ControlHandled`; los pasos de tiempo con `TimeUpdateStrategy::ManualDuration`):
  - `e_near_the_button_emits_control_pressed_with_its_id`.
  - `e_far_from_the_button_does_nothing`.
  - `e_with_the_panel_open_types_and_does_not_press`. *(Review Focus)*
  - `a_handled_id_resolves_without_no_effect`: tras `PRESS_RESOLVE_FRAMES + 1` fotogramas el botón parpadea en menta y `LastResult` no pasa a `NoEffect`.
  - `an_unhandled_id_resolves_to_no_effect`: sin oyente, `LastResult == Some(NoEffect)`, el botón parpadea en el color de fallo y `Notice` contiene `lightbtn: NoEffect`.
  - `a_second_e_while_pending_is_ignored`. *(Review Focus)*
  - `an_empty_or_spaced_id_gives_no_effect_without_panic`. *(Review Focus)*
  - `the_notice_expires_and_the_hint_recovers`: pasados 2 s `Notice` queda vacío y la pista vuelve a mostrar el objeto marcado.
  - `pressing_again_after_being_on_still_resolves_as_handled`: el oyente de prueba responde siempre; ninguna pulsación da `NoEffect`.

- [ ] **Step 2: Correr y ver que fallan.** Run: `cargo test -p codex_hack button` · Expected: no compila.

- [ ] **Step 3: Implementar.** `press_button`: con `E` recién pulsada, el modo `Closed`, ninguna pulsación pendiente y el `Player` a `PRESS_RADIUS` o menos del `CreatedButton`, escribir `ControlPressed { id }` y guardar `Pending`. `collect_handled` corre todos los fotogramas y marca `handled` cuando llega un `ControlHandled` con el mismo `id` (un `Message` solo vive dos fotogramas: por eso se acumula en `Pending` en lugar de mirar al final). `resolve_press` cuenta fotogramas y, al llegar a `PRESS_RESOLVE_FRAMES`, aplica el resultado: éxito (parpadeo menta) o `NoEffect` (parpadeo de fallo, `LastResult`, `Notice` de 2 s). `fill_ui` de `panel.rs` también se refresca cuando cambia `Notice` y muestra su texto mientras esté activo.

- [ ] **Step 4: Correr.** Run: `cargo test --workspace --locked` · Expected: todo en verde.

- [ ] **Step 5: Commit.**

```bash
git add crates/codex_hack
git commit -m "Pulsar el boton con E y mostrar NoEffect cuando nadie lo escucha"
```

---

### Task 6: Recorrido completo y registro

**Files:**
- Modify: `crates/codex_game/src/main.rs` (pruebas de integración con `WorldPlugin` + `HackPlugin` reales)
- Modify: `docs/07-audit/decision-log.md` ([D-138](../../07-audit/decision-log.md#d-138)), `docs/07-audit/README.md` (contador), `CHANGELOG.md`, `docs/06-production/vertical-slice-spec.md` (tabla de controles), `docs/06-production/prototype-roadmap.md`

- [ ] **Step 1: Pruebas de integración** en `codex_game` (helpers existentes `scene`, `press_tab`, `press_esc`):
  - `the_wrong_id_gives_no_effect_and_the_light_stays_off`: abrir con `Tab`, escribir `<button id="lightbtn">Luz</button>`, `Ctrl+Enter` → `resultado: Applied`; `Esc`; `E`; avanzar fotogramas → `LightPanelState::Off` y `LastResult == NoEffect`.
  - `correcting_the_id_replaces_the_button_for_free_and_lights_the_room`: a continuación, reabrir, escribir `<button id="light-btn">Luz</button>`, `Ctrl+Enter`, `Esc`, `E` → `LightPanelState::On`, el velo oscuro ya no existe y `Energy` sigue en 9.
  - `the_right_id_first_try_lights_the_room`: el camino feliz directo, con `Energy` en 9.

- [ ] **Step 2: Correr y ver el resultado.** Run: `cargo test -p codex_game` · Expected: las tres en verde. Si alguna falla, es un defecto de integración entre tareas: depurarlo con la prueba que falla y no tocar las pruebas de las tareas anteriores.

- [ ] **Step 3: Verificación a mano.** Run: `cargo run -p codex_game` · Expected: `Tab`, escribir el botón, `Ctrl+Enter` (`resultado: Applied`, `energy: 9`), `Esc`, acercarse y `E`: la sala se revela. Con `lightbtn`: el botón parpadea en el color de fallo y la pista dice `lightbtn: NoEffect`.

- [ ] **Step 4: Registro.** [D-138](../../07-audit/decision-log.md#d-138) (editor de `button` con `codex_html`, `ControlHandled`, Energy provisional, reemplazar gratis, `Ctrl+Enter` sobre la sala) con el formato de [D-137](../../07-audit/decision-log.md#d-137); contador de decisiones 137; CHANGELOG (`Agregado`: el editor, el botón y `codex_html`; `Cambiado`: el contrato de `codex_core`); en la tabla de controles de la spec, la fila "Seleccionar objeto en Hacker Mode" pasa a "cercanía automática, `←`/`→` para cambiar ([D-137](../../07-audit/decision-log.md#d-137))"; en el roadmap, anotar que la segunda pieza de S3 está hecha y falta el `div`.

- [ ] **Step 5: Correr y commit.** Run: `cargo test --workspace --locked` · Expected: todo en verde.

```bash
git add crates/codex_game docs CHANGELOG.md
git commit -m "Registrar [D-138](../../07-audit/decision-log.md#d-138): editor de button, ControlHandled y Energy provisional"
```

---

## Self-review

- **Cobertura del diseño:** Entrega 0 (T1); parser con `Unsupported`/`SyntaxError`, una sola etiqueta y atributos permitidos (T2); `Ctrl+Enter`, validar-cobrar-crear, reemplazar gratis, Energy provisional, `Denied`, botón delante, no sólido, uno solo (T3); filas de resultado y Energy (T4); `E`, `ControlPressed`, `ControlHandled`, `NoEffect`, parpadeo y aviso (T5); recorrido completo, [D-138](../../07-audit/decision-log.md#d-138) y la tabla de controles (T6). Queda fuera, como dice el diseño: `div`, bloques, NAVI, sonido, recarga de Energy y que el Scanner revele el panel.
- **Tipos consistentes:** `CodeResult`, `LastResult`, `Energy`, `CreatedButton`, `Facing`, `Pending`, `Notice` y `ControlHandled` se definen en la tarea que los produce y se usan con esos nombres después.
- **Riesgos conocidos:** (1) las versiones de `html5ever` y `markup5ever_rcdom` y su API de fragmentos pueden requerir ajustes; la Task 2 dice qué hacer si no compilan. (2) La Task 1 depende de que Arturo revise `movement.rs` y `press_light_button`; si cambia algo, las Tasks 2 a 6 se ajustan a lo que quede integrado. (3) `PRESS_RESOLVE_FRAMES = 2` asume el orden actual de sistemas entre `codex_world` y `codex_hack`; la prueba `a_handled_id_resolves_without_no_effect` lo vigila.
