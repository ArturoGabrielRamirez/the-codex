# El Scanner revela el panel de luz Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que el panel de luz no se dibuje hasta que el jugador abre el Hacker Mode con el panel marcado, y que quede revelado para siempre.

**Architecture:** Un componente marcador `Unscanned` en `codex_core` (contrato). `codex_world` hace nacer el panel con `Unscanned` y `Visibility::Hidden`. `codex_hack` suma un sistema en `scanner.rs` que, con el modo abierto, revela el objeto marcado (`Inspected`) que tenga `Unscanned`. El contorno del Scanner es hijo del objeto y hereda la visibilidad: no hace falta tocarlo.

**Tech Stack:** Bevy 0.17.3. Sin dependencias nuevas.

**Spec:** [scanner-reveals-panel-design](../specs/2026-12-18-scanner-reveals-panel-design.md). Continúa [la selección del Scanner](2026-12-18-scanner-selection.md).

## Global Constraints

- Revelar solo con el modo **abierto** y el objeto **marcado** (`Inspected`): nunca por acercarse con el modo cerrado.
- Lo revelado no vuelve a ocultarse al alejarse, cerrar el modo o morir (el reinicio por santuario queda fuera, spec "No objetivos").
- `codex_hack` no depende de `codex_world`. El contrato nuevo vive en `codex_core` y no modifica nada existente.
- No tocar `SCAN_RADIUS` (280 px) ni la selección por cercanía ([D-137](../../07-audit/decision-log.md#d-137)).
- Documentos en español, identificadores en inglés. `PROPUESTA` hasta registrarse como D-148.
- `cargo test --workspace --locked` en verde antes de cada commit.

## Review Focus

- **`Tab` sin ningún objeto marcado:** abre el modo y no revela nada. Prueba en Task 1.
- **Un objeto oculto que no es el marcado:** `Tab` no lo revela. Prueba en Task 1.
- **Modo cerrado con el panel marcado** (jugador cerca): sigue oculto. Prueba en Task 1.
- **Cerrar el modo y desmarcar tras revelar:** sigue visible. Prueba en Task 1.
- **Pulsar `E` con el panel aún oculto:** no hay botón creado, así que no pasa nada y el panel sigue oculto. Prueba en Task 3.
- **Crear `light-btn` sin haber escaneado el panel** (el jugador lo adivina): el botón enciende la luz igual y el panel sigue oculto; la visibilidad es una pista, no una puerta. Prueba en Task 3.

---

### Task 1: Contrato `Unscanned` y revelación en `codex_hack`

**Files:**
- Modify: `crates/codex_core/src/lib.rs` (junto a `Inspected`)
- Modify: `crates/codex_hack/src/scanner.rs` (sistema nuevo y registro en `ScannerPlugin`)
- Test: `crates/codex_hack/src/lib.rs` (módulo `tests`, usa el `app()` y el `tap()` existentes)

**Interfaces:**
- Produces: `codex_core::Unscanned` (`#[derive(Component)] pub struct Unscanned;`), marcador de un objeto oculto hasta ser escaneado.
- Produces: sistema privado `reveal_scanned` en `scanner.rs`.

- [ ] **Step 1: Escribir las pruebas que fallan** en `crates/codex_hack/src/lib.rs`. Un ayudante `hidden(app, marked: bool) -> Entity` que crea una entidad con `Inspectable` (cualquier valores), `Unscanned`, `Visibility::Hidden` y, si `marked`, `Inspected`; el `app()` ya trae otro objeto marcado, así que antes de crear el oculto marcado hay que quitarle `Inspected` al existente (como hace `tab_with_nothing_marked_still_opens_and_pauses`). Pruebas, con aserciones sobre `Visibility` y la presencia de `Unscanned`:
  - `tab_reveals_the_marked_unscanned_object`: tras `tap(Tab)`, `Visibility::Inherited` y sin `Unscanned`.
  - `a_closed_mode_does_not_reveal_a_marked_object`: tras `app.update()` sin `Tab`, sigue `Visibility::Hidden` y con `Unscanned`.
  - `tab_does_not_reveal_an_unmarked_unscanned_object`: el oculto sin marcar sigue oculto tras `Tab`.
  - `tab_with_nothing_marked_reveals_nothing`: sin ningún `Inspected`, `Tab` abre el modo y el oculto sigue oculto.
  - `an_object_marked_while_open_is_revealed`: con el modo abierto, insertar `Inspected` en el oculto y hacer `app.update()` lo revela (cubre `↓`/`↑`).
  - `a_revealed_object_stays_revealed`: tras revelar, `tap(Esc)` y quitar `Inspected`, sigue `Visibility::Inherited`.

- [ ] **Step 2: Correr y ver que fallan**

Run: `cargo test -p codex_hack --locked`
Expected: no compila por `Unscanned` inexistente.

- [ ] **Step 3: Implementar.** En `codex_core/src/lib.rs`: `Unscanned` con un comentario de dos líneas (oculto hasta que el Scanner lo marca con el modo abierto). En `scanner.rs`: `fn reveal_scanned(mut commands: Commands, hidden: Query<Entity, (With<Inspected>, With<Unscanned>)>)` que, por cada entidad, hace `remove::<Unscanned>()` e `insert(Visibility::Inherited)`. Registrarlo en la cadena de `ScannerPlugin` con `.run_if(|mode: Res<HackMode>| *mode == HackMode::Open)`, **después de `cycle` y `select_created`** y antes de `sync_outline`.

- [ ] **Step 4: Correr y ver que pasan**

Run: `cargo test -p codex_hack --locked`
Expected: todas en verde, incluidas las ya existentes.

- [ ] **Step 5: Commit**

```bash
git add crates/codex_core/src/lib.rs crates/codex_hack/src/scanner.rs crates/codex_hack/src/lib.rs
git commit -m "El Scanner revela los objetos Unscanned al abrir el Hacker Mode"
```

---

### Task 2: El panel de luz nace oculto

**Files:**
- Modify: `crates/codex_world/src/lib.rs` (`spawn_light_panel`, y su `use codex_core::{...}`)
- Test: `crates/codex_world/src/lib.rs` (módulo `tests`, usa `app()`)

**Interfaces:**
- Consumes: `codex_core::Unscanned` de Task 1.

- [ ] **Step 1: Escribir la prueba que falla** `the_light_panel_starts_hidden_and_unscanned`: tras `app()`, la entidad con `LightPanelState` tiene `Unscanned` y `Visibility::Hidden`.

- [ ] **Step 2: Correr y ver que falla**

Run: `cargo test -p codex_world --locked the_light_panel_starts_hidden`
Expected: FAIL (el panel no tiene `Unscanned`).

- [ ] **Step 3: Implementar.** En `spawn_light_panel` agregar `Unscanned` y `Visibility::Hidden` a la tupla del panel (no al velo `Darkness`). Actualizar el comentario de la función: el panel está oculto hasta que el Scanner lo revela.

- [ ] **Step 4: Correr y ver que pasa**

Run: `cargo test -p codex_world --locked`
Expected: todas en verde (`reveal_room` y `press_light_button` no dependen de la visibilidad).

- [ ] **Step 5: Commit**

```bash
git add crates/codex_world/src/lib.rs
git commit -m "El panel de luz nace oculto hasta que el Scanner lo revela"
```

---

### Task 3: Flujo completo, documentación y versión

**Files:**
- Test: `crates/codex_game/src/main.rs` (módulo `tests`, junto a las pruebas del flujo de la luz; usa `scene()`, `press_tab`, `press_esc`, `write_and_apply`, `press_e`, `light`)
- Modify: `docs/07-audit/decision-log.md` (D-148 al final)
- Modify: `docs/06-production/prototype-roadmap.md` (fila «Revelar el panel con el Scanner» de «Pendientes del panel de luz»)
- Modify: `docs/06-production/vertical-slice-spec.md` solo si algo contradice D-148
- Modify: `CHANGELOG.md` (`[Sin publicar]`)

**Interfaces:**
- Consumes: `Unscanned` (Task 1) y el panel oculto (Task 2).

- [ ] **Step 1: Escribir las pruebas de integración que fallan**, con los plugins reales:
  - `the_light_panel_is_hidden_until_the_scanner_marks_it_with_the_mode_open`: con el jugador a menos de 280 px del panel, tras `update` sigue `Visibility::Hidden`; tras `press_tab` pasa a `Visibility::Inherited` y pierde `Unscanned`.
  - `pressing_e_before_scanning_does_nothing_and_leaves_the_panel_hidden`: con el modo cerrado, `E` junto al panel no enciende la luz y el panel sigue oculto.
  - `the_whole_route_works_scan_create_press`: `press_tab` (revela), escribir y aplicar `<button id="light-btn">` con `write_and_apply`, cerrar, `press_e`: `light(&mut app) == LightPanelState::On` y el panel sigue `Visibility::Inherited`.
  - `creating_the_right_button_without_scanning_still_lights_the_room`: abrir el modo con el jugador **fuera** del radio (ningún objeto marcado), crear `light-btn`, cerrar y `press_e`: la luz se enciende y el panel sigue oculto. Documenta que el panel es una pista, no una puerta.

- [ ] **Step 2: Correr y ver el resultado**

Run: `cargo test -p codex_game --locked`
Expected: las dos primeras y la tercera pasan solo si Task 1 y 2 están hechas; si alguna falla por posiciones del jugador, ajustar el arranque de la prueba (no el código).

- [ ] **Step 3: Documentar.** `decision-log.md`: `## D-148 — El Scanner revela el panel de luz` con Fecha 2026-12-18, Responde a la fila del roadmap, Decisión (revelar al abrir el Hacker Mode con el panel marcado; queda revelado; el reinicio por santuario queda para la Integración), Alternativas descartadas (revelar al acercarse; tecla de escaneo aparte), Motivo, Documentos. Roadmap: marcar la fila como hecha con enlace a D-148 y dejar el reinicio como pendiente del santuario. CHANGELOG: entrada en `[Sin publicar]` bajo «Agregado» (`Unscanned` en `codex_core`) y «Cambiado» (el panel nace oculto).

- [ ] **Step 4: Verificar todo**

Run: `cargo test --workspace --locked` y `cargo clippy --workspace --locked -- -D warnings`
Expected: sin fallas ni avisos.

- [ ] **Step 5: Verificación manual.** `cargo run -p codex_game --release`: al empezar no se ve el panel; caminar hacia él no lo muestra; `Tab` cerca lo muestra con su contorno; `Esc` y alejarse lo deja visible. Anotar el resultado en el PR.

- [ ] **Step 6: Commit**

```bash
git add crates/codex_game/src/main.rs docs/07-audit/decision-log.md docs/06-production/prototype-roadmap.md CHANGELOG.md
git commit -m "D-148: el Scanner revela el panel de luz"
```

Al aceptarse el PR a `dev` se versiona como MENOR (`v0.14.0`, algo nuevo del Scanner), según [CLAUDE.md](../../../CLAUDE.md#flujo-de-ramas-y-versiones).
