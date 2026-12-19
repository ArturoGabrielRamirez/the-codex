# Línea de entrada del Hacker Mode (T4) Implementation Plan

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado (fase 0). Vigente: [hacker-mode](../../03-systems/hacker-mode.md), [D-133](../../07-audit/decision-log.md#d-133), [D-134](../../07-audit/decision-log.md#d-134).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que con el Hacker Mode abierto el panel capture el teclado: lo que se tipea aparece en una línea de entrada, `Backspace` borra y solo `Esc` cierra.

**Architecture:** Tarea 1 cambia `next_mode` en `codex_hack/src/lib.rs`: `Tab` solo abre, `Esc` cierra. Tarea 2 agrega en `panel.rs` el recurso `InputLine(String)`, un sistema que lee `KeyboardInput` solo con el modo abierto y una fila `> texto_` en el panel. El texto no se interpreta todavía: ejecutar código es de S1/S2.

**Tech Stack:** Bevy 0.17.3. Los eventos de teclado se leen con `MessageReader<KeyboardInput>` (campos `text`, `key_code`, `state`); se confirma al compilar y cualquier ajuste va como `Ruling:`.

**Spec:** [vertical-slice-spec](../../06-production/vertical-slice-spec.md): con el editor abierto todas las teclas escriben, salvo `Esc` y `Ctrl+Enter`. Decisión de la conversación del 2026-12-17: con la línea activa solo `Esc` cierra. Esa decisión se registra como resolución de `Q-121` en T6, no antes. Continúa [el aspecto del panel](2026-12-17-hack-panel-look.md).

## Global Constraints

- Rama `feat/s0-inspector-ui`. Documentos en español, identificadores en inglés.
- La línea admite 40 caracteres como máximo; se vacía al cerrar el modo.
- Solo se aceptan caracteres imprimibles (`text` sin caracteres de control): `Tab`, `Enter` y `Esc` no escriben.
- Sin cambios en `codex_core` ni en `codex_world`.
- Verificación final: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked` (base: 51 tests).
- Commits en español, con la línea `Co-Authored-By` de la sesión.

## Review Focus

1. La `Tab` que abre el modo no deja un `\t` escrito en la línea.
2. Mantener una tecla (repetición) escribe varias veces; soltar no escribe.
3. Teclas pulsadas con el modo cerrado no aparecen al abrir.
4. Una línea de 40 caracteres no se sale del panel de 280 px.
5. Con la línea vacía el panel muestra solo `> _`, sin texto residual de una sesión anterior.

## File Structure

- Modify: `crates/codex_hack/src/lib.rs` — `next_mode` y sus tests.
- Modify: `crates/codex_hack/src/panel.rs` — `InputLine`, sistema de captura, fila en el panel.
- Modify: `crates/codex_game/src/main.rs` — adaptar los tests que cierran con `Tab`.
- Modify: `CHANGELOG.md`, `README.md` (comprobación manual).

---

### Task 1: `Tab` solo abre, `Esc` cierra

**Files:**
- Modify: `crates/codex_hack/src/lib.rs`, `crates/codex_game/src/main.rs`, `crates/codex_hack/src/panel.rs` (tests y texto de la línea final)

**Interfaces:**
- Consumes: `next_mode(mode, tab, esc) -> HackMode` de T1.
- Produces: el mismo `next_mode`, ahora con `Open` cerrando solo con `esc`.

- [x] **Step 1: Tests primero.** En `lib.rs`, cambiar `open_closes_with_tab` por `tab_does_nothing_when_open` (`next_mode(Open, true, false) == Open`) y `tab_and_esc_together_close_when_open` se mantiene. Cambiar el test de plugin `tab_opens_and_pauses` / los que cierran con `Tab` para cerrar con `Esc`. Buscar con `Grep` todo test de `codex_game` y `panel.rs` que cierre con `Tab` y pasarlo a `Esc`.
  Run: `cargo test --workspace --locked`
  Expected: falla `tab_does_nothing_when_open` y al menos un test más de plugin que espera que `Tab` no cierre.

- [x] **Step 2: Implementar.** En `next_mode`, `HackMode::Open if esc => Closed`. Actualizar el comentario de la función y el texto de la línea final del panel a `"[ESC] Reanudar"`.

- [x] **Step 3: Verificar y commit.**
  Run: `cargo test --workspace --locked`
  Expected: todo en verde.
  Commit: "Cerrar el Hacker Mode solo con Esc".

---

### Task 2: Línea de entrada

**Files:**
- Modify: `crates/codex_hack/src/panel.rs`, `CHANGELOG.md`, `README.md`

**Interfaces:**
- Consumes: `HackMode` (Task 1), `Panel`, constantes de color de T2.
- Produces: `pub struct InputLine(pub String)` (Resource, Default) y marcador `InputText` (Component) en `panel.rs`.

- [x] **Step 1: Tests primero** (con `MinimalPlugins`, `HackPlugin` y `add_message::<KeyboardInput>()`; helper `type_text(app, "ab")` que envía un `KeyboardInput` por carácter con `state: Pressed`, `text: Some(..)` y `repeat: false`):
  - `typing_while_open_fills_the_line`: abierto, escribir `"ls"` → `InputLine.0 == "ls"` y el texto del `InputText` es `"> ls_"`.
  - `typing_while_closed_is_ignored`: cerrado, escribir `"ls"`, abrir → línea vacía y texto `"> _"`.
  - `opening_tab_does_not_type`: enviar el evento de `Tab` (`text: Some("\t")`) junto con la apertura → línea vacía.
  - `backspace_removes_last_char`: escribir `"ab"`, `Backspace` → `"a"`; con la línea vacía, `Backspace` no falla.
  - `line_is_cleared_on_close`: escribir, cerrar con `Esc`, reabrir → vacía.
  - `line_is_capped_at_40_chars`: escribir 50 caracteres → longitud 40.
  - `released_keys_do_not_type`: evento con `state: Released` no escribe.
  - `input_text_stays_inside_the_panel`: el `Node` de `InputText` tiene `max_width: Val::Percent(100.)` y `overflow` recortado, o el texto se corta con el tope de 40 (comprobar lo que cumpla el Review Focus 4).
  Run: `cargo test -p codex_hack --locked panel`
  Expected: fallan por no existir `InputLine`/`InputText` (error de compilación esperado en el primer run; luego, fallos por aserción).

- [x] **Step 2: Implementar** en `panel.rs`:
  - `capture_input(mode: Res<HackMode>, mut events: MessageReader<KeyboardInput>, mut line: ResMut<InputLine>)` en `PreUpdate`, `.after(update_mode)` (exportar `update_mode` como `pub(crate)` o encadenar desde `lib.rs`). Con el modo cerrado, solo drena los eventos. Con el modo abierto y `state == Pressed`: `Backspace` hace `pop`; si `text` existe, se agregan sus caracteres no de control hasta 40.
  - Vaciar `InputLine` al pasar a `Closed` (dentro de `show_for_mode`, que ya corre en el cambio de modo).
  - Fila nueva en `spawn_ui`, antes de la línea final: un `Text` con marcador `InputText`, color `VALUE`, valor inicial `"> _"`. `fill_ui` (o un sistema aparte con `resource_changed::<InputLine>`) lo reescribe como `format!("> {}_", line.0)`.
  El orden con `update_mode` evita que el `Tab` que abre deje un `\t` (se descarta por ser carácter de control).

- [x] **Step 3: Verificar.**
  Run: `cargo test --workspace --locked`, `cargo fmt --all -- --check`, `cargo check --workspace --locked`
  Expected: todo en verde (51 + los tests nuevos).

- [x] **Step 4: Comprobación en ventana.** Con la captura de `shot.ps1`: abrir, enviar texto con SendKeys, capturar y revisar que la línea se ve dentro del panel; revisar que `Tab` con el panel abierto no lo cierra y que `Esc` sí.

- [x] **Step 5: Docs y commit.** CHANGELOG (`Agregado`: línea de entrada; `Cambiado`: `Tab` ya no cierra) y README (comprobación manual: `Esc` cierra, escribir muestra texto). Commit: "Capturar el teclado en la línea de entrada del Hacker Mode".

---

## Fuera de alcance

- Interpretar o ejecutar el texto (S1/S2), historial, cursor movible, copiar y pegar, `Ctrl+Enter`.
- Registrar la decisión de `Tab`/`Esc` y cerrar `Q-121`: va en T6, junto con la prueba conjunta con Arturo.
- Cambiar la fuente del texto.
