# Aspecto del panel del Hacker Mode Implementation Plan

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado (fase 0). Vigente: [hacker-mode](../../03-systems/hacker-mode.md), [D-133](../../07-audit/decision-log.md#d-133), [D-134](../../07-audit/decision-log.md#d-134).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que el panel y la pista del Hacker Mode no tapen el escenario, tengan jerarquía visual y sigan la paleta de "estado hackeado" de la dirección de arte.

**Architecture:** Solo cambia `crates/codex_hack/src/panel.rs`. Tarea 1: posición, borde y colores. Tarea 2: cada dato pasa a una fila de dos columnas (etiqueta fija y valor en vivo). El contrato (`HackMode`, `Inspectable`) y el comportamiento no cambian.

**Tech Stack:** Bevy 0.17.3 (`bevy_ui`, ya activado). La verificación visual se hace con capturas de la ventana real.

**Spec:** sin documento aparte. Decisiones de la conversación del 2026-12-17: panel a la derecha, centrado en vertical, las dos tareas. Paleta de [art-direction](../../00-overview/art-direction.md) (estado hackeado: verde menta, violeta y magenta). Continúa [T2](2026-12-17-hack-panel-bevy-ui.md).

## Global Constraints

- Rama `feat/s0-inspector-ui`. Documentos en español, identificadores en inglés.
- Ventana de 960 × 540, no redimensionable. El panel mide 280 px de ancho y queda a 16 px del borde derecho; la pista queda a 16 px del borde derecho e inferior.
- Paleta: valores `srgb_u8(166, 255, 224)` (existente), etiquetas `srgb_u8(96, 160, 142)`, borde `srgb_u8(96, 220, 180)`, título `srgb_u8(214, 130, 255)`, fondo `srgba_u8(8, 16, 20, 240)`.
- Sin cambios en `codex_core`, `codex_world` ni en la lógica de `HackMode`.
- Verificación final: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked` (base: 47 tests).
- Commits en español, con la línea `Co-Authored-By` de la sesión.

## Review Focus

1. El panel abierto no se superpone con la caja, el pedestal ni el jugador en su posición inicial (se comprueba en la captura).
2. La pista y el panel nunca se ven a la vez.
3. Un valor largo (por ejemplo un `id` de 20 caracteres) no se sale del panel de 280 px.
4. Con la ventana de 960 × 540 nada queda fuera de la pantalla.

## File Structure

- Modify: `crates/codex_hack/src/panel.rs` — layout, colores y filas.
- Modify: `crates/codex_game/src/main.rs` — un test (`inspection_reads_the_live_object`).
- Modify: `CHANGELOG.md`, `README.md` si el texto de la comprobación manual cambia.

Boceto del resultado:

```
                                   ┌────────────────────────┐
                                   │ HACKER MODE            │  título violeta
                                   │ ID         WOOD_BOX_001│  etiqueta menta apagado
                                   │ Material         Madera│  valor menta claro
                                   │ Dureza               25│
                                   │ [TAB / ESC] Reanudar   │
                                   └────────────────────────┘
        (cerrado)                    WOOD_BOX_001  [TAB] Inspeccionar  ← abajo a la derecha
```

---

### Task 1: Posición, borde y colores

**Files:**
- Modify: `crates/codex_hack/src/panel.rs`

**Interfaces:**
- Consumes: `Panel`, `Hint`, `Field`, `spawn_ui`, `show_for_mode`, `fill_ui` de T2 (sin cambiar sus firmas ni marcadores).
- Produces: constantes `VALUE`, `LABEL`, `BORDER`, `TITLE`, `BACKDROP` (`Color`) en `panel.rs`.

- [x] **Step 1: Captura de referencia "antes".** Lanzar `target/debug/codex_game.exe`, pulsar `Tab` con SendKeys, capturar la ventana en cerrado y abierto, y guardar las imágenes en el scratchpad. Sirven de comparación.

- [x] **Step 2: Test de estructura** (primero, debe fallar) en `panel.rs`: `panel_is_anchored_to_the_right_with_fixed_width` comprueba que el `Node` del `Panel` tiene `width == Val::Px(280.)` y que su contenedor padre tiene `right == Val::Px(16.)` y `position_type == PositionType::Absolute`; `hint_is_anchored_bottom_right` comprueba que la `Hint` tiene `right == Val::Px(16.)` y `bottom == Val::Px(16.)` con `position_type == Absolute`.
  Run: `cargo test -p codex_hack --locked panel`
  Expected: los dos tests nuevos fallan por aserción (hoy la pista y el panel cuelgan de un contenedor centrado abajo).

- [x] **Step 3: Reestructurar `spawn_ui`.**
  - La `Hint` es una entidad raíz absoluta (`right: 16`, `bottom: 16`) con padding 6 × 10, fondo `BACKDROP`, borde de 2 px `BORDER` y texto `VALUE`.
  - El panel cuelga de un contenedor raíz absoluto (`top: 0`, `right: 16`, `height: 100%`, columna, `justify_content: Center`) y mide 280 px de ancho, con padding 12, fondo `BACKDROP`, borde de 2 px `BORDER`.
  - El título usa `TITLE`; la línea final usa `LABEL`; los textos de campos siguen siendo `VALUE` por ahora (Tarea 2 separa etiqueta y valor).
  - La API de borde de `bevy_ui` 0.17.3 (`BorderColor`) se confirma al compilar; registrar cualquier ajuste como `Ruling:`.

- [x] **Step 4: Verificar.**
  Run: `cargo fmt --all && cargo test --workspace --locked`
  Expected: pasan los 47 previos y los 2 nuevos (49).

- [x] **Step 5: Captura "después"** de la ventana cerrada y abierta; confirmar con la imagen que el panel no toca la caja, el pedestal ni el jugador y que la pista no se superpone con el escenario. Ajustar números si hace falta y repetir.

- [x] **Step 6: Commit** (`panel.rs`): `Mover el panel a la derecha y darle borde y paleta hackeada`.

---

### Task 2: Filas de dos columnas

**Files:**
- Modify: `crates/codex_hack/src/panel.rs`
- Modify: `crates/codex_game/src/main.rs` (solo `inspection_reads_the_live_object`)

**Interfaces:**
- Consumes: `Field` y `fill_ui` (T2), constantes de la Tarea 1.
- Produces: cada campo es una fila (`Node` en fila, `justify_content: SpaceBetween`) con dos textos: la etiqueta fija (`LABEL`: "ID", "Material", "Dureza") y el valor (`VALUE`) que lleva el marcador `Field`. El valor es solo el dato (`"TEST_001"`, `"Madera"`, `"25"`).

- [x] **Step 1: Actualizar los tests** (deben fallar): en `panel.rs`, `fields_show_the_shared_object` espera `"TEST_001"`, `"Madera"` y `"25"`; `open_panel_follows_live_changes` espera `"40"`; `reopening_shows_changes_made_while_closed` espera `"60"`. Agregar `labels_name_each_row`: los tres textos de etiqueta existen con "ID", "Material" y "Dureza" (se buscan por un marcador nuevo `Label(Field)`, `Component`, `pub(crate)`). Agregar `long_values_stay_inside_the_panel`: con `id` de 24 caracteres, el `Node` del valor tiene `max_width == Val::Percent(70.)` (los valores largos se recortan o parten dentro del panel en lugar de ensancharlo).
  Run: `cargo test -p codex_hack --locked`
  Expected: fallan los tests de campos y los nuevos por aserción.

- [x] **Step 2: Implementar las filas** en `spawn_ui`: por cada `Field`, una fila con la etiqueta (`Label(field)`, `LABEL`) y el valor (`field`, `VALUE`, `max_width: Val::Percent(70.)`). `fill_ui` escribe solo el dato en el valor; la pista y el título no cambian.

- [x] **Step 3: Actualizar `inspection_reads_the_live_object`** en `codex_game/src/main.rs`: antes de abrir, el texto junto contiene `WOOD_BOX_001`; tras abrir y cambiar la dureza a 40, contiene `Madera` y `40` y ya no contiene `25`.

- [x] **Step 4: Verificación final.**
  Run: `cargo fmt --all -- --check && cargo check --workspace --locked && cargo test --workspace --locked`
  Expected: todo en verde (51 tests).

- [x] **Step 5: Captura final** abierta y cerrada. Confirmar etiqueta a la izquierda y valor a la derecha, y que el `id` largo no desborda (probar con un valor largo temporal solo en la captura, sin commitearlo).

- [x] **Step 6: Documentar** en `CHANGELOG.md` (`[Sin publicar] / Cambiado`) el nuevo aspecto del panel y, si la descripción del `README.md` ya no coincide (`ID: WOOD_BOX_001` → etiqueta y valor en columnas), ajustarla.

- [x] **Step 7: Commit** (`panel.rs`, `codex_game/src/main.rs`, `CHANGELOG.md`, `README.md`): `Mostrar los datos del objeto en filas de etiqueta y valor`.

---

## Self-review

- **Cobertura:** posición a la derecha y que no tape el escenario (Tarea 1), jerarquía y paleta (Tareas 1 y 2), pista coherente (Tarea 1), filas de dos columnas (Tarea 2). Quedan fuera a propósito: contorno del objeto (T5) y fuente pixel art.
- **Consistencia de nombres:** `Panel`, `Hint`, `Field`, `Label`, `VALUE`, `LABEL`, `BORDER`, `TITLE`, `BACKDROP`.
- **Riesgo:** los tests de aspecto solo fijan estructura; lo visual se valida con capturas. La API de bordes se confirma al compilar.
