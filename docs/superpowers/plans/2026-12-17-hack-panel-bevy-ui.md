# Panel del Hacker Mode con bevy_ui (T2) Implementation Plan

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado (fase 0). Vigente: [hacker-mode](../../03-systems/hacker-mode.md), [D-133](../../07-audit/decision-log.md#d-133), [D-134](../../07-audit/decision-log.md#d-134).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Reemplazar la lectura de texto suelto (`Text2d`) por un panel de `bevy_ui` que se muestra solo con el Hacker Mode abierto y lee el objeto compartido en vivo.

**Architecture:** `codex_hack` crea una interfaz con dos partes en el borde inferior de la pantalla: una **pista** (visible con el modo cerrado) y un **panel** con título, tres campos del `Inspectable` y una línea de ayuda (visible con el modo abierto). La visibilidad sale de `HackMode` (T1) y el contenido de `Inspectable`. Sigue habiendo un único objeto leído con `Single<Inspectable>`: la selección es T5.

**Tech Stack:** Rust 1.93.1, Bevy 0.17.3 con la feature nueva `bevy_ui_render` (arrastra `bevy_ui`, taffy y otras dependencias; necesita Internet una vez para actualizar `Cargo.lock`). Tests sin ventana con `MinimalPlugins`: se comprueban componentes, no píxeles ni layout.

**Spec:** no hay documento de diseño aparte; se apoya en [Interfaz en pantalla](../../06-production/vertical-slice-spec.md#interfaz-en-pantalla), [hacker-mode](../../03-systems/hacker-mode.md) (el Scanner muestra ID, tipo, propiedades y estado) y [team-plan, entrega D](../../06-production/team-plan.md) ("mostrar el objeto compartido"). Continúa el plan [T1](2026-12-17-hack-mode-open-close.md).

## Global Constraints

- Rama `feat/s0-inspector-ui`, sobre lo que ya tiene T1. Documentos en español, identificadores en inglés.
- No cambiar `codex_core` ni `codex_world`. En `codex_game/src/main.rs` solo se edita el test `inspection_reads_the_live_object`, que depende de `Text2d`.
- Textos del panel en español, con los valores del objeto tal como los entrega `Inspectable` (`id`, `material`, `hardness`).
- Color de texto existente: `Color::srgb_u8(166, 255, 224)`. Tamaño de fuente 20 (el actual), título 24.
- Verificación final: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked` (base actual: 38 tests pasan).
- Commits en español, con la línea `Co-Authored-By` de la sesión al final.

## Review Focus

1. Al arrancar el juego el panel está oculto y la pista visible.
2. Con el panel abierto, si el objeto cambia (por ejemplo su dureza), el texto se actualiza en el mismo fotograma.
3. Si el objeto cambió mientras el panel estaba cerrado, al abrirlo ya muestra el valor nuevo.
4. `Esc` con el modo cerrado no muestra el panel.
5. Sin ningún `Inspectable` en la escena, el plugin no entra en pánico y el panel abre con campos vacíos.

## File Structure

- Modify: `Cargo.toml`, `Cargo.lock` — feature `bevy_ui_render`.
- Modify: `crates/codex_hack/src/lib.rs` — pasa de ~190 líneas a más; si la interfaz crece, mover el panel a `crates/codex_hack/src/panel.rs` (módulo privado, `HackPlugin` lo registra). Esa división ya se hace en este plan: `lib.rs` conserva `HackMode` y la entrada; `panel.rs` guarda la interfaz y sus tests.
- Create: `crates/codex_hack/src/panel.rs`.
- Modify: `crates/codex_game/src/main.rs` — un test.
- Modify: `README.md`, `CHANGELOG.md`.

Boceto del resultado (ventana de 960 × 540):

```
Cerrado:                                  Abierto (mundo pausado):
                                          ┌──────────────────────────────┐
                                          │ HACKER MODE                  │
                                          │ ID: WOOD_BOX_001             │
        WOOD_BOX_001    [TAB] Inspeccionar│ Material: Madera             │
                                          │ Dureza: 25                   │
                                          │ [TAB / ESC] Reanudar         │
                                          └──────────────────────────────┘
```

---

### Task 1: Activar `bevy_ui_render`

**Files:**
- Modify: `Cargo.toml`, `Cargo.lock`

**Interfaces:**
- Produces: tipos de `bevy::ui` (`Node`, `Text`, `BackgroundColor`, `Display`, `Val`, `UiRect`) disponibles para los crates del workspace, y los sistemas de render de UI activos con `DefaultPlugins`.

- [x] **Step 1: Agregar `"bevy_ui_render"` a la lista de features de `bevy`** en `[workspace.dependencies]` de `Cargo.toml`. No se quita ninguna feature.

- [x] **Step 2: Resolver dependencias.**
  Run: `cargo check --workspace` (sin `--locked`, una sola vez; requiere Internet)
  Expected: descarga `bevy_ui`, `bevy_ui_render`, taffy y afines; termina con `Finished`; `Cargo.lock` cambia.

- [x] **Step 3: Verificar que lo existente sigue sano.**
  Run: `cargo fmt --all -- --check && cargo check --workspace --locked && cargo test --workspace --locked`
  Expected: sin diferencias, compila con `--locked` y los 38 tests pasan.

- [x] **Step 4: Comprobar que la ventana sigue abriendo** (la UI agrega sistemas de render): lanzar `target/debug/codex_game.exe`, esperar unos segundos, confirmar que no hay pánico en stderr y cerrar el proceso lanzado.

- [x] **Step 5: Commit** de `Cargo.toml` y `Cargo.lock`: `Activar bevy_ui_render para el panel del Hacker Mode`.

---

### Task 2: Panel y pista según `HackMode`

**Files:**
- Create: `crates/codex_hack/src/panel.rs`
- Modify: `crates/codex_hack/src/lib.rs` (declarar `mod panel;`, registrar `panel::PanelPlugin` desde `HackPlugin`, quitar el `Text2d` `Readout`, `spawn_readout` y `read_object`)

**Interfaces:**
- Consumes: `HackMode` (`pub enum` de `lib.rs`, T1).
- Produces, todo en `panel.rs`:
  - `pub(crate) struct PanelPlugin;` (`Plugin`): sistemas `spawn_ui` en `Startup` y `show_for_mode` en `Update`.
  - Componentes marcadores `Panel` y `Hint` (`Component`, `pub(crate)`).
  - `Panel` y `Hint` llevan un `Node`; su `display` es `Display::Flex` o `Display::None`.

- [x] **Step 1: Escribir los tests** en `panel.rs`, con un helper `app()` (`MinimalPlugins`, `ButtonInput<KeyCode>`, `Simulation`, `HackPlugin`, un `Inspectable` de prueba, un `update()`), un helper `tap(app, key)` igual al de `lib.rs` y un helper `display<M: Component>(app) -> Display` que lee el `Node` de la única entidad con ese marcador. Tests:
  - `starts_with_panel_hidden_and_hint_visible`: `display::<Panel>` es `None` y `display::<Hint>` es `Flex`.
  - `tab_shows_the_panel_and_hides_the_hint`: tras `tap(Tab)`, `Panel` en `Flex`, `Hint` en `None`.
  - `esc_hides_the_panel_again`: tras `tap(Tab)` y `tap(Escape)`, vuelve al estado inicial.
  - `esc_when_closed_does_not_show_the_panel`: tras `tap(Escape)`, `Panel` sigue en `None`.

- [x] **Step 2: Correr y verificar que falla.**
  Run: `cargo test -p codex_hack --locked panel`
  Expected: error de compilación (`Panel`, `Hint`, `PanelPlugin` no existen).

- [x] **Step 3: Implementar `PanelPlugin`.** `spawn_ui` crea un contenedor absoluto de ancho completo pegado abajo (`bottom: 16px`, columna centrada) con dos hijos: la `Hint` (un `Text` con color y tamaño de las constantes, texto provisorio vacío) y el `Panel` (columna con `padding` de 12 px, `BackgroundColor` oscuro semitransparente, `Display::None` al crear, y cinco `Text` hijos: título "HACKER MODE" a 24 px, tres campos vacíos y la línea "[TAB / ESC] Reanudar"). `show_for_mode`, con `run_if(resource_changed::<HackMode>)`, pone `Display::Flex` al `Panel` y `None` a la `Hint` con el modo `Open`, y al revés con `Closed`. El contenido de los campos queda para la Task 3.

- [x] **Step 4: Correr y verificar que pasa.**
  Run: `cargo test -p codex_hack --locked`
  Expected: los 12 tests previos y los 4 nuevos pasan. `read_object` y `Readout` ya no existen, así que el test `inspection_reads_the_live_object` de `codex_game` fallará hasta la Task 3: es esperado.

- [x] **Step 5: Commit** (`panel.rs`, `lib.rs`): `Mostrar un panel de bevy_ui al abrir el Hacker Mode`. La rama queda con un test de `codex_game` roto hasta la Task 3: no integrar entre commits.

---

### Task 3: Contenido en vivo, test de integración y documentación

**Files:**
- Modify: `crates/codex_hack/src/panel.rs`
- Modify: `crates/codex_game/src/main.rs` (solo `inspection_reads_the_live_object`)
- Modify: `README.md`, `CHANGELOG.md`

**Interfaces:**
- Consumes: `Panel`, `Hint`, `PanelPlugin` (Task 2); `Inspectable { id: &'static str, material: &'static str, hardness: u8 }` de `codex_core`.
- Produces: marcador `Field` (`pub(crate) enum Field { Id, Material, Hardness }`, `Component`) en los tres textos del panel; sistema `fill_ui` en `Update`.

- [x] **Step 1: Escribir los tests** en `panel.rs` (mismos helpers). Agregar `fn field(app, Field) -> String` que lee el `Text` de la entidad con ese `Field` y `fn hint(app) -> String`. Tests, con el objeto de prueba `TEST_001`, `Madera`, dureza 25:
  - `fields_show_the_shared_object`: tras `tap(Tab)`, los campos valen `"ID: TEST_001"`, `"Material: Madera"` y `"Dureza: 25"`.
  - `hint_names_the_object`: la pista vale `"TEST_001    [TAB] Inspeccionar"`.
  - `open_panel_follows_live_changes`: con el panel abierto, cambiar `hardness` a 40 y hacer `update()`; el campo vale `"Dureza: 40"`.
  - `reopening_shows_changes_made_while_closed`: abrir, cerrar, cambiar `hardness` a 60, abrir; el campo vale `"Dureza: 60"`.
  - `no_inspectable_does_not_panic`: app sin objeto, `tap(Tab)` y un `update()` sin pánico; el panel está en `Flex`.

- [x] **Step 2: Correr y verificar que falla.**
  Run: `cargo test -p codex_hack --locked panel`
  Expected: error de compilación (`Field` no existe).

- [x] **Step 3: Implementar `Field` y `fill_ui`.** `spawn_ui` pone el marcador `Field` en los tres textos. `fill_ui` (en `Update`) escribe los cuatro textos con `format!` a partir de `Option<Single<Ref<Inspectable>>>`-equivalente (consulta `Query<Ref<Inspectable>>` con `.single()` para tolerar la ausencia). Solo reescribe cuando el objeto cambió o cuando `HackMode` cambió, como hacía `read_object`; sin objeto, deja los campos vacíos.

- [x] **Step 4: Correr y verificar que pasa.**
  Run: `cargo test -p codex_hack --locked`
  Expected: todos pasan (21 en el crate).

- [x] **Step 5: Actualizar `inspection_reads_the_live_object`** en `codex_game/src/main.rs`: en lugar de leer el único `Text2d`, juntar el contenido de todos los `Text` del mundo (`Query<&Text>`) en un `String`. Mantener las aserciones: antes de abrir contiene `WOOD_BOX_001`; tras `press_tab` y cambiar la dureza a 40, contiene `Madera` y `Dureza: 40`.
  Run: `cargo test --workspace --locked`
  Expected: todos pasan (38 previos + 4 de Task 2 + 5 de Task 3 − 0 eliminados = 47).

- [x] **Step 6: Documentar.** `README.md`: en la comprobación manual, `Tab` muestra un panel con `ID`, `Material` y `Dureza` y la pista inferior desaparece; `Esc` o `Tab` lo ocultan. En "Dónde trabajar", `codex_hack` guarda el panel de `bevy_ui`. `CHANGELOG.md` en `[Sin publicar] / Agregado`: panel del Hacker Mode con `bevy_ui` y cambio de dependencias (`bevy_ui_render`). Las capturas no hacen falta.

- [x] **Step 7: Verificación final.**
  Run: `cargo fmt --all -- --check && cargo check --workspace --locked && cargo test --workspace --locked`
  Expected: sin diferencias, compila y todo en verde. Después, prueba manual en la ventana: la pista aparece al arrancar, `Tab` abre el panel y pausa, `Esc` cierra, y saltar y abrir en el aire congela y reanuda el salto.

- [x] **Step 8: Commit** (`panel.rs`, `codex_game/src/main.rs`, `README.md`, `CHANGELOG.md`): `Leer el objeto compartido en vivo desde el panel del Hacker Mode`.

---

## Self-review

- **Cobertura:** panel con `bevy_ui` (Tasks 1–2), lectura en vivo del objeto compartido (Task 3), visibilidad derivada de `HackMode` (Task 2), documentación (Task 3). Quedan para después: captura de teclado con eco (T4), selección con mouse (T5) y el editor (S3).
- **Consistencia de nombres:** `Panel`, `Hint`, `Field`, `PanelPlugin`, `show_for_mode`, `fill_ui` iguales en todas las tareas.
- **Riesgo:** la API exacta de `bevy_ui` 0.17.3 (`Node`, `Text`, `Display`) se confirma al compilar la Task 2; si un nombre difiere, se ajusta ahí sin cambiar el comportamiento. Documentar cualquier ajuste como `Ruling:`.
- **Proporción:** sin cuerpos de código; firmas, textos exactos y aserciones.
