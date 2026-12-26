# NAVI: el globo y sus primeras líneas — plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** NAVI comenta en un globo lo que el jugador hace en la sala de pruebas.

**Architecture:** el mundo y el Hacker Mode escriben un mensaje `codex_core::Happened`. Un crate nuevo, `codex_navi`, lo convierte en líneas (lógica pura en `script.rs`) y las muestra (`bubble.rs`).

**Tech Stack:** Rust 1.93.1, Bevy 0.17.3. Sin dependencias externas nuevas.

**Spec:** [2026-12-26-navi-dialogue-design.md](../specs/2026-12-26-navi-dialogue-design.md). Los textos se copian de sus tablas, letra por letra.

## Global Constraints

- Rama `feat/navi-dialogue`. Documentos en español; identificadores en inglés.
- `codex_navi` no depende de `codex_world`. Depende de `codex_core`, `codex_hack` (`HackMode`, `HackFont`) y `codex_book` (`BookMode`).
- Las tareas 1 y 2 tocan el contrato común y el frente A: **se acuerdan con Arturo antes de empezar** (team-plan).
- Cada página: como mucho 2 renglones de 44 caracteres, cortados entre palabras. Dura `2.0 + 0.05 * caracteres` segundos de tiempo real.
- Cada tarea termina con `cargo fmt --all`, `cargo clippy --locked --all-targets -- -D warnings` y `cargo test --locked` en verde, y un commit con la línea `Co-Authored-By` habitual.

## Review Focus

1. `AltGr+Q` escribe `@` en teclado latinoamericano y llega como `Ctrl` + `AltRight`: no cierra el globo ni deja de escribir (tareas 4 y 5).
2. Pulsar `E` muchas veces en el mismo botón equivocado cuenta un solo intento (tarea 3).
3. El jugador muere con una línea en la fila: no quedó dicha y puede salir de nuevo (tarea 3).
4. `Q` con el Codex abierto no avanza nada (tarea 5).
5. La compuerta ya abierta, también después de `F3`: no hay invitación ni comentarios (tarea 3).

---

### Task 1: El mensaje común y los avisos del Hacker Mode

**Files:**
- Modify: `crates/codex_core/src/lib.rs`, `crates/codex_hack/src/editor.rs` (`apply_code`), `crates/codex_hack/src/button.rs` (`resolve_press`)

**Interfaces — Produces** (en `codex_core`):

```rust
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum Happened {
    PlayerJumped,
    MimicBit,
    NaranjosoSpotted,
    NaranjosoKicked,
    ButtonCreated,
    BareDivCreated,
    ButtonWithoutEffect { button: Entity, id: String },
}
```

- [ ] **Step 1: Tests que fallan**, con un recolector de `Happened` en cada módulo de pruebas:
  - `editor.rs`: `creating_a_button_reports_it` → aplicar un `button` deja `[Happened::ButtonCreated]`; `a_div_without_material_reports_a_bare_div` → `<div></div>` deja `[BareDivCreated]`; `a_div_with_material_reports_nothing` y `a_denied_line_reports_nothing` → `[]`.
  - `button.rs`: `an_unanswered_press_reports_the_button_and_its_id` → tras resolver, `[ButtonWithoutEffect { button, id }]`; `a_handled_press_reports_nothing` → `[]`.
- [ ] **Step 2:** `cargo test --locked -p codex_hack` → falla porque `Happened` no existe.
- [ ] **Step 3:** Definir `Happened`, registrar `add_message::<Happened>()` en `EditorPlugin` y `ButtonPlugin`, y escribirlo en los dos sistemas. "Sin material" es `new.material.is_none() && new.body.is_none()`.
- [ ] **Step 4:** `cargo test --locked` → pasa.
- [ ] **Step 5:** Commit: `Avisa con Happened lo que pasa en el Hacker Mode`.

### Task 2: Los avisos del mundo

**Files:**
- Modify: `crates/codex_world/src/movement.rs` (`control`), `crates/codex_world/src/enemies.rs` (`naranjoso_ai`, `mimic_bite`)

**Interfaces — Consumes:** `Happened` (tarea 1). No cambia el comportamiento de nada.

- [ ] **Step 1: Tests que fallan:**
  - `a_jump_from_the_ground_is_reported` → con suelo, `Space` deja `[PlayerJumped]`; `swimming_and_digging_report_no_jump` → `[]`.
  - `naranjoso_reports_when_she_spots_the_player` → al pasar de `Idle` o `Return` a `Alert`, `[NaranjosoSpotted]`.
  - `a_landed_kick_is_reported` → golpe `strike` que alcanza, `NaranjosoKicked`; `a_missed_kick_is_not` → nada. La rodada (`charge`) no avisa.
  - `a_bite_that_hurts_is_reported` → `MimicBit`; `a_bite_during_grace_is_not` → con `Grace` en el jugador, nada.
- [ ] **Step 2:** `cargo test --locked -p codex_world` → fallan.
- [ ] **Step 3:** Registrar el mensaje en `MovementPlugin` y `EnemiesPlugin` y escribirlo en los tres sistemas. El salto es la rama `grounded.0 && !in_water`.
- [ ] **Step 4:** `cargo test --locked` → pasa.
- [ ] **Step 5:** Commit: `Avisa salto, mordida y Naranjoso con Happened`.

### Task 3: El guion (`codex_navi`, lógica sin pantalla)

**Files:**
- Create: `crates/codex_navi/Cargo.toml`, `src/lib.rs`, `src/lines.rs`, `src/script.rs`
- Modify: `Cargo.toml` (miembro y dependencia `codex_navi`), `Cargo.lock`

**Interfaces — Produces:**

```rust
// lines.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineId { Greeting, FirstJump, Mimic, Sanctuary, Gate, FirstButton, BareDiv,
                  Spotted, Kicked, Sign, Attempt(u8) /* 1..=3 */, Loose(u8) /* 0..=2 */ }
impl LineId { pub fn text(self) -> &'static str; }

// script.rs
pub enum Trigger { Start, Happened(Happened), Rested, GateMarked, SignMarked, GateOpened }
#[derive(Resource)]
pub struct Script { /* privado */ }
impl Script {
    pub fn new(seed: u32) -> Self;
    pub fn react(&mut self, trigger: Trigger);
    pub fn next_line(&mut self) -> Option<LineId>; // saca de la fila y la da por dicha
    pub fn drop_queue(&mut self);                  // muerte
    pub fn forget(&mut self);                      // F3: conserva solo "compuerta abierta"
    pub fn name(&self) -> &'static str;            // "_ _ _ _" o "N _ _ _" si ya salió Sanctuary
}
```

Reglas que no salen de las firmas:
- Una línea no entra si ya se dijo o ya está en la fila. `Loose` puede repetirse, nunca dos veces seguidas.
- `Kicked` solo entra si `Spotted` se dijo o está en la fila.
- `Gate` e intentos requieren la compuerta cerrada; los intentos, además, que se haya marcado.
- Un intento es un `button` nuevo cuyo `id`, en minúsculas, no contiene `light`. Del 4.º en adelante: LCG con la semilla (como la de `naranjoso_ai`), 1 de 3.

- [ ] **Step 1: Tests que fallan** en `script.rs`:
  - `each_line_is_said_once`: `PlayerJumped` dos veces → `next_line()` da `FirstJump` y después `None`.
  - `lines_come_out_in_order`: `MimicBit`, `ButtonCreated` → `Mimic`, `FirstButton`.
  - `the_name_grows_after_the_sanctuary_line`: `"_ _ _ _"` antes de `next_line()`, `"N _ _ _"` después.
  - `the_kick_needs_the_spotting_first`: `NaranjosoKicked` solo → `None`.
  - `three_wrong_buttons_say_the_three_lines`: tras `GateMarked`, → `Gate`, `Attempt(1)`, `Attempt(2)`, `Attempt(3)`.
  - `the_same_button_counts_once`, `light_ids_do_not_count`, `nothing_before_marking_the_gate`, `an_open_gate_ends_the_comments` (también tras `forget`).
  - `later_attempts_speak_sometimes_and_never_repeat_in_a_row`: con 300 botones nuevos, salen entre 70 y 130 `Loose` y ninguno igual al anterior.
  - `death_drops_the_queue_without_marking_lines_as_said`: `MimicBit`, `drop_queue`, `MimicBit` → `Mimic`.
  - `forget_allows_the_greeting_again`.
  - en `lines.rs`, `gate_lines_match_the_spec`: `Attempt(3).text() == "Nop, así tampoco. A ver… ¿qué nombre decía que esperaba?"`.
- [ ] **Step 2:** `cargo test -p codex_navi` → no compila.
- [ ] **Step 3:** Implementar `lines.rs` y `script.rs` con las firmas de arriba.
- [ ] **Step 4:** `cargo test -p codex_navi` → pasa. Después `cargo test --locked` → pasa.
- [ ] **Step 5:** Commit: `NAVI: el guion y sus lineas`.

### Task 4: Que `Ctrl+Q` no escriba en la línea

**Files:**
- Modify: `crates/codex_hack/src/panel.rs` (`capture_input`)

- [ ] **Step 1: Tests que fallan:** `ctrl_q_types_nothing` → `ControlLeft` pulsada y evento `KeyQ` con texto `"q"` deja la línea vacía; `altgr_q_still_types` → `ControlLeft` + `AltRight` y texto `"@"` deja `"@"`.
- [ ] **Step 2:** `cargo test --locked -p codex_hack` → falla `ctrl_q_types_nothing`.
- [ ] **Step 3:** `capture_input` lee `Res<ButtonInput<KeyCode>>` y salta el texto de `KeyQ` con `Ctrl` y sin `AltRight`.
- [ ] **Step 4:** `cargo test --locked` → pasa.
- [ ] **Step 5:** Commit: `Ctrl+Q no escribe en la linea del Hacker Mode`.

### Task 5: El globo, `Q`, `F3` y la sala

**Files:**
- Create: `crates/codex_navi/src/pages.rs`, `src/bubble.rs`
- Modify: `crates/codex_navi/src/lib.rs`, `crates/codex_game/Cargo.toml`, `crates/codex_game/src/main.rs` (`mount_scene`)

**Interfaces:**
- Consumes: `Script`, `Trigger`, `LineId::text` (tarea 3); `Happened`, `Rested`, `ControlHandled`, `RoomReset`, `Inspected`, `Inspectable`.
- Produces:

```rust
pub fn paginate(text: &str) -> Vec<String>;   // páginas con '\n' entre renglones
pub fn page_secs(page: &str) -> f32;
pub fn advance_pressed(q_just: bool, mode: HackMode, ctrl: bool, altgr: bool) -> bool;
#[derive(Resource, Default)] pub struct Bubble { /* páginas, página, segundos */ }
impl Bubble { pub fn page(&self) -> Option<&str>; }
pub struct NaviPlugin;
```

Disparadores que arma `lib.rs`: `Start` en `Startup`; `GateMarked` / `SignMarked` cuando `HackMode::Open` y el `Inspected` tiene id `GATE_01` / `SIGN_01`; `GateOpened` al leer `ControlHandled` con `GATE_BUTTON_ID`; `RoomReset` → `drop_queue`; `F3` → `forget`, cierra el globo y repite `Start`.

El globo: abajo y centrado (`bottom: 16 px`, ancho 420 px, letra `HackFont` de 14 px), `GlobalZIndex(8)`, con el nombre arriba y `▸` si quedan páginas. Toma la línea siguiente solo cuando está libre. Con `BookMode::Open` se oculta, no descuenta tiempo y no atiende `Q`.

- [ ] **Step 1: Tests que fallan:**
  - `pages.rs`: `pages_keep_every_word_and_at_most_two_lines` sobre todas las líneas (renglones ≤ 44 caracteres; unir las páginas devuelve el texto); `a_page_lasts_by_its_length` → 40 caracteres = `4.0`.
  - `bubble.rs`: `advance_pressed` es verdadero con `(true, Closed, false, false)` y `(true, Open, true, false)`; falso con `(true, Open, false, false)` y `(true, Open, true, true)`. `q_moves_to_the_next_page_and_closes_on_the_last`, `a_page_moves_on_by_itself`, `the_open_codex_hides_it_and_stops_the_clock` (incluye `Q`).
  - `lib.rs`: `the_gate_is_marked_only_with_the_mode_open`, `f3_greets_again`.
  - `codex_game/src/main.rs`: `navi_greets_when_the_room_starts` → tras `scene()` y un `update`, `Bubble::page()` contiene `¿H-hola?`.
- [ ] **Step 2:** `cargo test -p codex_navi` → no compila.
- [ ] **Step 3:** Implementar, sumar `NaviPlugin` a `mount_scene` después de `BookPlugin`.
- [ ] **Step 4:** `cargo test --locked` → pasa.
- [ ] **Step 5:** `cargo run --locked -p codex_game` y hacer el recorrido de «Cómo se prueba» del diseño. Mirar en especial que el globo no tape el panel, la pista de `Tab` ni el aviso del Codex. Lo confirma Horacio jugando.
- [ ] **Step 6:** Commit: `NAVI: el globo en la sala de pruebas`.

### Task 6: Documentación

**Files:**
- Modify: `docs/06-production/vertical-slice-spec.md` («Diálogos de NAVI», controles), `docs/01-narrative/navi.md`, `docs/07-audit/decision-log.md`, `CHANGELOG.md`, `docs/06-production/slice-plan.md`

- [ ] **Step 1:** `git fetch upstream` y tomar el siguiente `D-xxx` libre de `upstream/dev`. Registrar: NAVI es `codex_navi`; `Q` y `Ctrl+Q` avanzan el globo; comentarios ante intentos fallidos con la compuerta.
- [ ] **Step 2:** Actualizar la spec (las líneas de la compuerta reemplazan la de `gatebtn`, `Q`), `navi.md`, el estado de NAVI en `slice-plan.md` y `[Sin publicar]` en el `CHANGELOG`.
- [ ] **Step 3:** Correr el skill `doc-audit` y resolver lo que marque.
- [ ] **Step 4:** Commit: `Documenta el primer recorte de NAVI`.
