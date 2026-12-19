# `/scan` y `E`: plan de implementación (ejecutado)

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado. Vigente: [D-153](../../07-audit/decision-log.md#d-153).

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Plan reescrito tras cambiar el diseño dos veces ([D-153](../../07-audit/decision-log.md#d-153)); las tareas están hechas.

**Goal:** El panel de luz nace oculto; `/scan` lo ubica con un destello que se apaga y `E` lo revela con una materialización.

**Architecture:** `Unscanned` en `codex_core`. En `codex_hack`: `scan_command.rs` (comando y anillo), `reveal.rs` (`E` y materialización) y, en `scanner.rs`, `Located`, `Flash`, el contorno del destello y el filtro del selector. `codex_world` hace nacer el panel oculto.

**Tech Stack:** Bevy 0.17.3. Sin dependencias nuevas.

**Spec:** [scanner-reveals-panel-design](../specs/2026-12-18-scanner-reveals-panel-design.md)

## Global Constraints

- `/scan` gratis; radio `SCAN_RADIUS = 280.` px; ubica, no revela. `E` revela a `PRESS_RADIUS = 80.` px.
- Un botón creado al alcance se queda con la `E`.
- Una línea que empieza con `/` no es HTML: no pasa por `decide` ni cobra.
- `codex_hack` no depende de `codex_world`; el contrato nuevo no modifica nada existente.
- `cargo test --workspace --locked`, `cargo clippy --workspace --locked --all-targets -- -D warnings` y `cargo fmt --check` en verde antes de cada commit.

## Review Focus

- `/scan` sin jugador, comando desconocido o con argumentos: sin efecto, sin costo, conserva la línea.
- `E` sobre algo sin escanear, lejos, con el modo abierto, o con un botón creado cerca: no revela.
- Un `div` cerca no quita la `E`.
- Una `E` revela uno solo, el más cercano.
- Lo ubicado y no revelado no se elige ni se lee con `Tab`.
- Encender la luz sin escanear no revela el panel.

### Task 1: comando, destello y filtro del Scanner (`codex_core`, `codex_hack`)
- `Unscanned`; `parse_command`/`is_command`/`run_command`/`animate_ring`; `Located`, `Flash`, `sync_flash`, `fade_flash`; filtro en `refresh`; `apply_code` deja pasar los comandos; ayuda `[/scan] Escanear`.
- Pruebas: `scan_command.rs` (`running::*` y parseo), `scanner.rs` (`flash::*`), `panel.rs` (`help_row_names_the_scan_command`).

### Task 2: revelar con `E` (`codex_hack`)
- `reveal.rs`: `reveal_located`, `nearest_located`, `materialize`.
- Pruebas: `reveal.rs` (`running::*`: revela, sin escanear, lejos, modo abierto, botón gana, `div` no, uno por vez, parpadeo, destello, elegible después).

### Task 3: el panel nace oculto (`codex_world`)
- `spawn_light_panel` con `Unscanned` + `Visibility::Hidden`.
- Pruebas: `the_light_panel_starts_hidden_and_unscanned`, `lighting_the_room_does_not_reveal_a_panel_nobody_scanned`, `a_wrong_id_leaves_the_panel_hidden`.

### Task 4: ruta completa y documentación (`codex_game`, docs)
- Pruebas de integración: lectura bloqueada antes y después de escanear, `E` revela y entonces se lee, `E` sin escanear, ruta completa, luz sin escanear.
- Docs: [D-153](../../07-audit/decision-log.md#d-153), I-33, I-22 y Q-133 (la arena), roadmap, spec de la slice, CHANGELOG.
- Versión al aceptar el PR a `dev`: MENOR (`v0.14.0`).
