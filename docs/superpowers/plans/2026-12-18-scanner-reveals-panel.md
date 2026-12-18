# `/scan` y panel oculto: plan de implementación (ejecutado)

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans. Plan reescrito tras cambiar el diseño de «revelar con `Tab`» a `/scan` ([D-148](../../07-audit/decision-log.md#d-148)); las tres tareas están hechas.

**Goal:** El panel de luz nace oculto y `/scan` lo revela, con un destello de contorno que se apaga.

**Architecture:** `Unscanned` en `codex_core`. `codex_hack` suma `scan_command.rs` (comando y anillo) y, en `scanner.rs`, el destello de contorno (`ScanFlash`, `Ghost`) y el filtro del selector. `codex_world` hace nacer el panel oculto y lo revela también con la luz.

**Tech Stack:** Bevy 0.17.3. Sin dependencias nuevas.

**Spec:** [scanner-reveals-panel-design](../specs/2026-12-18-scanner-reveals-panel-design.md)

## Global Constraints

- `/scan` gratis; radio `SCAN_RADIUS = 280.` px; revela el cuerpo y deja un destello de 1,5 s.
- Una línea que empieza con `/` no es HTML: no pasa por `decide` ni cobra.
- `codex_hack` no depende de `codex_world`; el contrato nuevo no modifica nada existente.
- `cargo test --workspace --locked`, `cargo clippy --workspace --locked --all-targets -- -D warnings` y `cargo fmt --check` en verde antes de cada commit.

## Review Focus

- `/scan` sin jugador: no hace nada y conserva la línea.
- Comando desconocido o con argumentos: `Unsupported`, sin costo, conserva la línea.
- `/scan` repetido: inofensivo; el destello no se duplica.
- Un oculto sin revelar no se elige ni se lee con `Tab`.
- Crear `light-btn` sin escanear enciende la luz igual.

### Task 1: contrato, comando y contorno tenue (`codex_core`, `codex_hack`)
- `Unscanned`; `parse_command`/`is_command`/`run_command`/`animate_ring`; `refresh`, `rescan_on_locate`, `sync_flash`, `fade_flash` en `scanner.rs`; `apply_code` deja pasar los comandos; ayuda `[/scan] Escanear`.
- Pruebas: `scan_command.rs` (`running::*`, 3 de parseo), `scanner.rs` (`flash::*`), `panel.rs` (`help_row_names_the_scan_command`).

### Task 2: el panel nace oculto (`codex_world`)
- `spawn_light_panel` con `Unscanned` + `Visibility::Hidden`; `reveal_room` los quita si se enciende la luz sin escanear.
- Pruebas: `the_light_panel_starts_hidden_and_unscanned`, `lighting_the_room_reveals_the_panel_body`, `a_wrong_id_leaves_the_panel_hidden`.

### Task 3: ruta completa y documentación (`codex_game`, docs)
- Pruebas de integración: `the_hacker_mode_does_not_read_the_hidden_panel_before_scanning`, `scan_reveals_the_panel_and_lets_the_hacker_mode_read_it`, `pressing_e_before_scanning_does_nothing_and_leaves_the_panel_hidden`, `the_whole_route_works_scan_read_create_press`, `creating_the_right_button_without_scanning_still_lights_the_room`.
- Docs: D-148, I-24, I-22 y Q-127 (la arena), roadmap, spec de la slice, CHANGELOG.
- Versión al aceptar el PR a `dev`: MENOR (`v0.14.0`).
