# Hack Mode abrir/cerrar (T1) Implementation Plan

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado (fase 0). Vigente: [hacker-mode](../../03-systems/hacker-mode.md), [D-133](../../07-audit/decision-log.md#d-133), [D-134](../../07-audit/decision-log.md#d-134).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que `codex_hack` tenga un estado explícito abierto/cerrado del Hacker Mode (`Tab` alterna, `Esc` cierra) del que se deriva la pausa de `Simulation`.

**Architecture:** `codex_hack` guarda `HackMode` (recurso propio) y una función pura `next_mode` que decide la transición. Un sistema aplica la transición con las teclas y otro copia el estado a `Simulation` (contrato de `codex_core`). El mundo de Arturo no cambia: sigue pausándose por `Simulation`.

**Tech Stack:** Rust 1.93.1, Bevy 0.17.3 (sin features nuevas), tests sin ventana con `MinimalPlugins`.

**Spec:** no hay documento de diseño aparte; las decisiones salieron de la conversación del 2026-12-17 y se apoyan en [controles de la slice](../../06-production/vertical-slice-spec.md#controles) (`Tab` entra, `Esc` sale), [D-007](../../07-audit/decision-log.md#d-007) (el Hacker Mode pausa el mundo) y [team-plan, entrega D](../../06-production/team-plan.md).

## Global Constraints

- Rama de trabajo `feat/s0-inspector-ui`, salida de `dev` (flujo de Arturo, `CLAUDE.md`). Documentos en español, identificadores en inglés.
- No cambiar `codex_core` (`Inspectable`, `Simulation`) ni el montaje en `codex_game/src/main.rs` salvo para agregar tests. `codex_world` no se toca.
- `Tab` sigue **alternando** (compatibilidad con los tests de movimiento de Arturo, que usan `press_tab` dos veces); `Esc` solo **cierra**.
- Sin `InputFocus` ni `Selected`: no hacen falta mientras el movimiento dependa de `Simulation::Running`.
- Verificación final: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked` (base actual: 22 tests pasan).
- Commits en español, con la línea `Co-Authored-By` de la sesión al final.

## Review Focus

1. `Esc` con el modo cerrado: no hace nada (no pausa, no abre).
2. `Tab` y `Esc` en el mismo fotograma con el modo abierto: queda cerrado, no se reabre.
3. `Tab` y `Esc` en el mismo fotograma con el modo cerrado: abre (el `Esc` se ignora).
4. Mantener `Tab` pulsado no parpadea: solo cuenta el flanco (`just_pressed`).
5. Una pausa puesta por otro sistema (`Simulation::Paused`) no la pisa este plugin mientras `HackMode` no cambie.

## File Structure

- Modify: `crates/codex_hack/src/lib.rs` — `HackMode`, `next_mode`, sistemas de entrada y de sincronización, tests unitarios del plugin.
- Modify: `crates/codex_game/src/main.rs` — solo tests de integración (módulo `hack_mode` dentro de `tests`).
- Modify: `README.md`, `CHANGELOG.md`, `docs/07-audit/open-questions.md` — documentación.

---

### Task 1: Estado `HackMode` y pausa derivada

**Files:**
- Modify: `crates/codex_hack/src/lib.rs`

**Interfaces:**
- Consumes: `codex_core::Simulation` (`Running` | `Paused`), `ButtonInput<KeyCode>`.
- Produces:
  - `pub enum HackMode { Closed, Open }` — `Resource`, `Default` = `Closed`, `Debug`, `PartialEq`, `Eq`, `Clone`, `Copy`.
  - `fn next_mode(mode: HackMode, tab: bool, esc: bool) -> HackMode` — privada, pura.
  - `HackPlugin` registra `HackMode` con `init_resource` y dos sistemas en `PreUpdate`, en cadena y después de `InputSystems`: `update_mode` y luego `sync_simulation`. Reemplazan a `toggle_pause`.

- [x] **Step 1: Escribir los tests de `next_mode`** en un módulo `tests` de `codex_hack/src/lib.rs`. Una función por caso, con estas aserciones:
  - `closed_opens_with_tab`: `next_mode(Closed, true, false) == Open`.
  - `open_closes_with_tab`: `next_mode(Open, true, false) == Closed`.
  - `open_closes_with_esc`: `next_mode(Open, false, true) == Closed`.
  - `esc_does_nothing_when_closed`: `next_mode(Closed, false, true) == Closed`.
  - `tab_and_esc_together_close_when_open`: `next_mode(Open, true, true) == Closed`.
  - `tab_and_esc_together_open_when_closed`: `next_mode(Closed, true, true) == Open`.
  - `no_keys_keep_the_mode`: ambos modos con `(false, false)` quedan iguales.

- [x] **Step 2: Correr y verificar que falla.**
  Run: `cargo test -p codex_hack --locked`
  Expected: error de compilación, `next_mode` y `HackMode` no existen.

- [x] **Step 3: Implementar `HackMode` y `next_mode`** en `codex_hack/src/lib.rs`. Regla: `Closed` + `tab` → `Open`; `Open` + (`tab` o `esc`) → `Closed`; cualquier otro caso no cambia.

- [x] **Step 4: Correr y verificar que pasa.**
  Run: `cargo test -p codex_hack --locked`
  Expected: 7 tests pasan.

- [x] **Step 5: Escribir los tests del plugin** en el mismo módulo, con un helper `app()` que arme `App` con `MinimalPlugins`, `ButtonInput<KeyCode>`, `Simulation` por defecto, `HackPlugin` y un `Inspectable` de prueba (para que `read_object` tenga objeto), y llame a `update()` una vez. Helper `tap(app, key)`: `press`, `update`, `reset`. Tests:
  - `tab_opens_and_pauses`: tras `tap(Tab)`, `HackMode::Open` y `Simulation::Paused`.
  - `esc_closes_and_resumes`: tras `tap(Tab)` y `tap(Escape)`, `HackMode::Closed` y `Simulation::Running`.
  - `esc_when_closed_keeps_running`: tras `tap(Escape)`, `Closed` y `Running`.
  - `holding_tab_does_not_flicker`: `press(Tab)` y tres `update()` sin `reset`; el modo es `Open` (un solo cambio; `just_pressed` se limpia con `clear()` de `ButtonInput`, así que el helper debe llamarlo entre fotogramas).
  - `external_pause_is_not_overwritten`: poner `Simulation::Paused` a mano con el modo `Closed`, hacer `update()`; sigue `Paused`.

- [x] **Step 6: Correr y verificar que falla.**
  Run: `cargo test -p codex_hack --locked`
  Expected: los tests del plugin fallan (el plugin aún usa `toggle_pause` y no tiene `HackMode`).

- [x] **Step 7: Implementar los sistemas.**
  - `fn update_mode(keys: Res<ButtonInput<KeyCode>>, mut mode: ResMut<HackMode>)`: calcula `next_mode(*mode, tab, esc)` con `just_pressed` y asigna **solo si cambió** (para no marcar el recurso como modificado sin motivo).
  - `fn sync_simulation(mode: Res<HackMode>, mut simulation: ResMut<Simulation>)`: con `run_if(resource_changed::<HackMode>)`, `Open` → `Paused`, `Closed` → `Running`.
  - Quitar `toggle_pause`; registrar ambos en `PreUpdate` con `(update_mode, sync_simulation).chain().after(InputSystems)`.
  - Nota: `resource_changed` es verdadero en el primer fotograma tras `init_resource`; eso deja `Running`, coherente con `Closed`.

- [x] **Step 8: Correr y verificar que pasa todo.**
  Run: `cargo test --workspace --locked`
  Expected: los 22 tests previos y los nuevos pasan; en particular los de movimiento de `codex_game` (usan `Tab` dos veces).

- [x] **Step 9: Commit.**
  ```bash
  git add crates/codex_hack/src/lib.rs
  git commit -m "Dar al Hacker Mode un estado abierto/cerrado que deriva la pausa"
  ```

---

### Task 2: Pruebas de integración, texto de ayuda y documentación

**Files:**
- Modify: `crates/codex_hack/src/lib.rs` (solo el texto del panel)
- Modify: `crates/codex_game/src/main.rs` (solo tests)
- Modify: `README.md`, `CHANGELOG.md`, `docs/07-audit/open-questions.md`

**Interfaces:**
- Consumes: `HackMode` de la Task 1; helpers existentes en `codex_game` (`scene`, `press_tab`, `tap`, `hold`, `run`, `pos`, `velocity`, `grounded`) y `Player`, `JUMP_SPEED`, `FLOOR_TOP`, `PLAYER_HALF`.
- Produces: nada que consuman otras tareas.

- [x] **Step 1: Escribir los tests de integración** en un módulo `hack_mode` dentro de `tests` de `codex_game/src/main.rs`, reutilizando los helpers de `player`. Agregar un helper `press_esc` equivalente a `press_tab`. Tests:
  - `esc_resumes_the_world_like_tab`: tras `press_tab`, `Simulation::Paused`; tras `press_esc`, `Running` y el brillo (`Sprite` sin `Player`) vuelve a moverse.
  - `esc_in_the_air_keeps_the_jump`: saltar, correr 4 fotogramas, `press_tab`, `press_esc`; la velocidad vertical baja respecto a la de subida y el jugador aterriza (`grounded`) tras 60 fotogramas.
  - `keys_pressed_while_open_do_not_drag_into_the_world`: abrir, `tap(Space)` y `tap(KeyD)`, cerrar con `Esc`, correr 5 fotogramas; el jugador sigue en el piso y en su `x` inicial.
  - `esc_while_running_does_not_pause`: `press_esc` sin abrir; `Simulation::Running`.

- [x] **Step 2: Correr y verificar el resultado.**
  Run: `cargo test --workspace --locked`
  Expected: pasan (la lógica ya existe por la Task 1). Si alguno falla, es un hallazgo: arreglar la causa, no el test.

- [x] **Step 3: Actualizar el texto del panel** en `read_object` de `codex_hack/src/lib.rs`: en `Paused`, la línea final pasa de `[TAB] Reanudar` a `[TAB / ESC] Reanudar`. Los tests existentes comprueban `Madera` y `Dureza: 40`, no el hint.

- [x] **Step 4: Documentar.**
  - `README.md`: en la lista de comprobación manual, `Esc` también reanuda; en "Dónde trabajar", `codex_hack` ahora guarda `HackMode`.
  - `CHANGELOG.md`: línea en `[Sin publicar] / Agregado` sobre el estado abierto/cerrado del Hacker Mode y `Esc` para cerrar.
  - `docs/07-audit/open-questions.md`: fila nueva `Q-121` en "Aclaraciones del cierre", estado pendiente: "¿`Tab` también cierra el Hacker Mode, o solo `Esc` como dice la spec de controles?" La implementación actual acepta ambas como propuesta.

- [x] **Step 5: Verificación final.**
  Run: `cargo fmt --all -- --check && cargo check --workspace --locked && cargo test --workspace --locked`
  Expected: sin diferencias de formato, compila y todos los tests pasan.

- [x] **Step 6: Prueba manual de la ventana** con `cargo run --locked -p codex_game`: `Tab` pausa y muestra la lectura, `Esc` reanuda, `Esc` con el juego corriendo no hace nada, saltar y abrir en el aire congela y reanuda el salto.

- [x] **Step 7: Commit.**
  ```bash
  git add README.md CHANGELOG.md docs/07-audit/open-questions.md crates/codex_game/src/main.rs crates/codex_hack/src/lib.rs
  git commit -m "Probar el cierre con Esc y documentar el estado del Hacker Mode"
  ```

---

## Self-review

- **Cobertura:** estado abierto/cerrado (Task 1), `Esc` cierra y `Tab` alterna (Task 1), pausa derivada (Task 1), compatibilidad con tests de Arturo (Task 1 Step 8), salto sin arrastre (Task 2), documentación y pregunta abierta (Task 2). Quedan fuera a propósito: `InputFocus`, `Selected`, panel `bevy_ui` y eco de teclas, que son T2–T5 del plan general.
- **Consistencia de nombres:** `HackMode`, `next_mode`, `update_mode`, `sync_simulation` iguales en ambas tareas.
- **Proporción:** sin cuerpos de código; las firmas y aserciones fijan el comportamiento.
