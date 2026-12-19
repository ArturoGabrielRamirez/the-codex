# El Codex mínimo Implementation Plan

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado. Vigente: [D-155](../../07-audit/decision-log.md#d-155) y [codex](../../02-pedagogy/codex.md).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Un menú `C` con entradas de tres clases (Habilidad, Concepto y Hallazgo) que se desbloquean al encontrar el concepto, con aviso de 2 s y contenido real de HTML.

**Architecture:** Crate nuevo `codex_book` (depende de `codex_core` y `codex_hack`). Un catálogo de entradas leído de archivos de texto embebidos, un registro `Codex` que se llena con el mensaje `Discovered` (contrato nuevo en `codex_core`), un menú de Bevy UI y un aviso. `codex_hack` y `codex_world` emiten `Discovered`; el Codex no sabe de dónde viene.

**Tech Stack:** Bevy 0.17.3. Sin dependencias nuevas de terceros.

**Spec:** [codex-minimal-design](../specs/2026-12-18-codex-minimal-design.md). Parte del [Codex completo](../../02-pedagogy/codex.md).

## Global Constraints

- Se abre con `C` solo con `HackMode::Closed`; `C` o `Esc` lo cierran; es gratis.
- Visible desde el inicio solo `html.element`; el resto se desbloquea con `Discovered { id }`. Lo bloqueado se **oculta**, salvo las entradas con `teaser: true`, que se ven como `???`.
- Aviso: `Codex: nueva entrada [C]`, 2 s en tiempo real, no pausa, varias seguidas se funden en una, no aparece con el Codex abierto.
- El registro no tiene operación de borrado y no se toca al morir ni al reiniciar la sala.
- Todo `Concepto` lleva sección `## En el juego`; todo `Hallazgo`, solo `## Qué es`.
- Sin dependencias nuevas; `codex_hack` y `codex_world` no dependen entre sí; `codex_book` no depende de `codex_world`.
- Contrato nuevo en `codex_core` solo agrega (se acuerda con Arturo). Documentos en español, identificadores en inglés.
- `cargo test --workspace --locked`, `cargo clippy --workspace --locked --all-targets -- -D warnings` y `cargo fmt --check` en verde antes de cada commit.

## Review Focus

- **`C` con la línea del Hacker Mode abierta** es una letra y no abre el Codex. Prueba en Task 5.
- **Con el Codex abierto, `E` no pulsa botones ni revela objetos** y el mundo queda en pausa. Prueba en Task 5.
- **Abrir el Hacker Mode con el Codex abierto** cierra el Codex y deja el mundo pausado (no lo reanuda). Prueba en Task 5.
- **Una entrada mal formada o con `id` repetido** da un error con el nombre del archivo y no un pánico. Prueba en Task 1.
- **Desbloquear dos veces lo mismo** no duplica la entrada ni repite el aviso; un `id` desconocido se ignora. Prueba en Task 2 y 7.

---

### Task 1: Contrato `Discovered`, crate `codex_book` y catálogo

**Files:**
- Modify: `Cargo.toml` (miembro `crates/codex_book`; `codex_book = { path = ... }` en `[workspace.dependencies]`), `crates/codex_core/src/lib.rs`, `crates/codex_hack/src/lib.rs` (`pub use panel::HackFont;` y `HackFont` pasa a `pub` en `panel.rs`)
- Create: `crates/codex_book/Cargo.toml` (`bevy`, `codex_core`, `codex_hack` del workspace), `crates/codex_book/src/lib.rs`, `crates/codex_book/src/catalog.rs`
- Test: en `catalog.rs`

**Interfaces:**
- Produces, en `codex_core`: `#[derive(Message, Clone, Debug, PartialEq, Eq)] pub struct Discovered { pub id: Cow<'static, str> }` con `Discovered::new(id: &'static str) -> Discovered`.
- Produces, en `catalog.rs`: `pub enum EntryKind { Concept, Finding }`; `pub enum Lang { Html, Css, Js, World }` (en ese orden, derivando `Ord`); `pub struct Entry { pub id: String, pub kind: EntryKind, pub lang: Lang, pub title: String, pub initial: bool, pub teaser: bool, pub sections: Vec<(String, String)> }` con `Entry::section(&self, name: &str) -> Option<&str>`; `pub struct ParseError { pub file: String, pub message: String }` (implementa `Display`); `pub fn parse_entry(file: &str, source: &str) -> Result<Entry, ParseError>`; `#[derive(Resource)] pub struct Catalog { pub entries: Vec<Entry> }` con `Catalog::from_sources(sources: &[(&str, &str)]) -> Result<Catalog, ParseError>` y `Catalog::get(&self, id: &str) -> Option<&Entry>`.

- [ ] **Step 1: Escribir las pruebas que fallan** en `catalog.rs`. Formato del archivo: líneas `clave: valor` hasta la primera línea en blanco (`id`, `kind` = `concept`|`finding`, `lang` = `html`|`css`|`js`|`world`, `title`; `initial` y `teaser` opcionales, por defecto `false`), y después secciones `## Nombre` con su texto hasta la siguiente. Pruebas, con los textos de ejemplo como constantes:
  - `parses_a_concept_with_all_its_sections` (el `id`, el `kind`, la `lang`, el `title` y que `section("Qué es")` y `section("En el juego")` devuelven el texto recortado).
  - `parses_a_finding_with_only_what_it_is`.
  - `initial_and_teaser_default_to_false_and_can_be_set`.
  - `a_concept_without_in_the_game_is_an_error`, `a_finding_without_what_it_is_is_an_error`.
  - `an_unknown_key_a_bad_kind_or_a_missing_id_is_an_error` (cada una por separado; el mensaje nombra el problema).
  - `the_error_names_the_file` (`ParseError.file` == el nombre dado a `parse_entry`).
  - `duplicate_ids_are_an_error_in_from_sources`.
  - `parsing_never_panics_on_odd_input` (cadena vacía, solo cabecera, `##` sin nombre, saltos de línea `\r\n`).

- [ ] **Step 2: Correr y ver que fallan**

Run: `cargo check -p codex_book`
Expected: no compila (el crate no existe).

- [ ] **Step 3: Implementar** el crate con `BookPlugin` vacío (`impl Plugin`, sin sistemas todavía), `Discovered` en `codex_core` (más un `pub use` en el `lib.rs` de `codex_core`) y el parser de `catalog.rs`. Aceptar `\r\n` (el repo tiene archivos con CRLF). Correr `cargo check` sin `--locked` una vez para que `Cargo.lock` registre el crate.

- [ ] **Step 4: Correr y ver que pasan**

Run: `cargo test -p codex_book -p codex_core --locked`
Expected: todo en verde.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock crates/codex_book crates/codex_core/src/lib.rs crates/codex_hack/src
git commit -m "Codex: contrato Discovered, crate codex_book y catálogo de entradas"
```

---

### Task 2: Registro `Codex` y desbloqueo

**Files:**
- Create: `crates/codex_book/src/registry.rs`
- Modify: `crates/codex_book/src/lib.rs` (registrar mensaje, recursos y sistema)
- Test: en `registry.rs`

**Interfaces:**
- Consumes: `Catalog`, `Discovered`.
- Produces: `#[derive(Resource, Default)] pub struct Codex` con `Codex::unlock(&mut self, catalog: &Catalog, id: &str) -> bool` (`true` solo si estaba en el catálogo y no desbloqueada), `is_unlocked(&self, id: &str) -> bool`, `unlocked(&self) -> &[String]` (en orden de desbloqueo), `is_unread(&self, id: &str) -> bool`, `mark_read(&mut self, id: &str)`. `Codex::new(catalog: &Catalog) -> Codex` desbloquea las entradas `initial`, ya leídas.
- Produces: `#[derive(Message)] pub(crate) struct Unlocked { pub id: String }`, que emite el sistema al desbloquear algo nuevo (lo usa el aviso, Task 7).
- Produces: `fn record_discoveries(...)` (sistema `Update`) que lee `Discovered`, llama a `unlock` y escribe `Unlocked`. `BookPlugin` inserta `Catalog` (de `content::catalog()`, Task 3; hasta entonces, un catálogo vacío) y `Codex::new`.

- [ ] **Step 1: Escribir las pruebas que fallan**: `initial_entries_start_unlocked_and_read`; `unlock_adds_once_and_marks_unread`; `unlock_twice_returns_false_and_keeps_one_copy`; `an_unknown_id_is_ignored`; `order_is_the_order_of_unlocking`; `mark_read_clears_unread`; y con una `App` mínima: `a_discovered_message_unlocks_and_emits_unlocked_once` (dos `Discovered` iguales emiten un solo `Unlocked`).

- [ ] **Step 2: Correr y ver que fallan** — `cargo test -p codex_book --locked registry` → FAIL (símbolos inexistentes).

- [ ] **Step 3: Implementar** `Codex`, `Unlocked` y `record_discoveries` con las firmas de arriba. `Codex` no expone ninguna operación que quite entradas.

- [ ] **Step 4: Correr y ver que pasan** — `cargo test -p codex_book --locked` → todo en verde.

- [ ] **Step 5: Commit**

```bash
git add crates/codex_book/src
git commit -m "Codex: registro con desbloqueo único y orden"
```

---

### Task 3: Contenido inicial

**Files:**
- Create: `crates/codex_book/content/*.txt` (nueve archivos, uno por entrada) y `crates/codex_book/src/content.rs`
- Test: en `content.rs`

**Interfaces:**
- Produces: `pub fn catalog() -> Catalog` (embebe los archivos con `include_str!` y llama a `Catalog::from_sources`; un error se transforma en un pánico **al arrancar** con el nombre del archivo en el mensaje) y `pub const ALL_IDS: [&str; 9]`.

**Entradas** (borrador mío en español, con palabras propias; Horacio las revisa antes de integrar). Cada `Concepto` lleva las secciones Qué es, Sintaxis, Ejemplo, En el juego, Errores frecuentes, Relacionado; cada `Hallazgo`, solo Qué es:

| `id` | kind / lang | Hechos que debe decir |
|---|---|---|
| `html.element` (initial) | concept / html | Un elemento es una pieza de la página: etiqueta de apertura, contenido y etiqueta de cierre (`<div>texto</div>`). La etiqueta es el nombre entre `< >`. **En el juego:** todo objeto del mundo es un elemento y la fila `html:` del Hacker Mode lo muestra como se escribiría. |
| `html.attribute` | concept / html | Un atributo es un par `nombre="valor"` dentro de la etiqueta de apertura; da información extra al elemento. **En el juego:** se admiten `id`, `class`, `type` y `data-*`; otro da `Unsupported`. |
| `html.id` | concept / html | `id` da un nombre único a un elemento para encontrarlo; no debería repetirse. **En el juego:** la fila `escucha:` dice qué `id` espera un objeto; el botón debe coincidir exactamente o el resultado es `NoEffect`. |
| `html.button` | concept / html | `<button>` es un control que se puede pulsar; lleva etiqueta de cierre y puede tener texto dentro. **En el juego:** se pulsa con `E` a 80 px, cuesta 1 Energy al crearlo, el texto de adentro se ignora por ahora y `<button />` se rechaza. |
| `html.div` | concept / html | `<div>` es un contenedor genérico sin significado propio; sirve para agrupar. **En el juego:** sin material es estructura sin cuerpo (se atraviesa y es gratis); con `data-material` deja de ser estructura y derrama material. |
| `html.data-attribute` | concept / html | Los atributos `data-*` guardan datos propios del autor; el nombre sigue a `data-`. **En el juego:** `data-material="water"` o `"sand"` en un `div` derrama ese material y cuesta 3 de Energy. |
| `finding.first-creation` | finding / world | Creaste un `<button id="light-btn">` y el panel de luz reaccionó: el `id` coincidió. |
| `finding.sign-01` | finding / world | Hallaste una inscripción con una propiedad que todavía no podés leer: `???`. Queda anotada. |
| `css.unknown-property` (teaser) | concept / css | Una propiedad de CSS que todavía no podés leer. (Sin sintaxis real; el `## En el juego` dice que la herramienta que la lee aún no está.) |

- [ ] **Step 1: Escribir las pruebas que fallan**: `every_embedded_entry_parses`; `ids_are_unique_and_match_all_ids`; `exactly_one_entry_is_initial_and_it_is_html_element`; `the_only_teaser_is_the_css_entry`; `every_concept_has_in_the_game_and_every_finding_has_what_it_is` (ya garantizado por el parser, aquí sobre los textos reales); `no_entry_is_empty` (cada sección tiene texto).
- [ ] **Step 2: Correr y ver que fallan** — `cargo test -p codex_book --locked content` → FAIL.
- [ ] **Step 3: Escribir los nueve archivos y `catalog()`**; `BookPlugin` inserta este catálogo (reemplaza al vacío de Task 2).
- [ ] **Step 4: Correr y ver que pasan** — `cargo test -p codex_book --locked` → verde.
- [ ] **Step 5: Commit** — `git add crates/codex_book && git commit -m "Codex: contenido inicial de HTML y hallazgos"`

---

### Task 4: Los sistemas emiten `Discovered`

**Files:**
- Modify: `crates/codex_hack/src/panel.rs` (sistema `discover_rows`), `crates/codex_hack/src/editor.rs` (`apply_code`), `crates/codex_world/src/lib.rs` (`press_light_button`)
- Test: en cada archivo, más una de integración en `crates/codex_game/src/main.rs`

**Interfaces:**
- Consumes: `codex_core::Discovered`.
- Produces: `fn discover_rows(mode: Res<HackMode>, html: Query<(), (With<Inspected>, With<HtmlSource>)>, listens: Query<(), (With<Inspected>, With<Listens>)>, mut out: MessageWriter<Discovered>, mut sent: Local<(bool, bool)>)`, con `run_if` modo abierto: emite `html.attribute` la primera vez que hay un marcado con `HtmlSource` y `html.id` la primera con `Listens`; cada uno una sola vez por partida.
- `apply_code` escribe `Discovered`: `html.button` o `html.div` según `new.kind`, y además `html.data-attribute` si `new.material.is_some()`. Solo cuando la creación se aplica (no en errores ni `Denied`).
- `press_light_button` escribe `finding.first-creation` en el momento en que el panel pasa de `Off` a `On`, una sola vez.
- Cada crate llama `add_message::<Discovered>()` (no duplica).

- [ ] **Step 1: Escribir las pruebas que fallan**, leyendo los `Discovered` con un lector de mensajes en la prueba: en `codex_hack`: `opening_with_an_html_object_marked_discovers_attribute_once`; `an_object_that_listens_discovers_id`; `nothing_is_discovered_with_the_mode_closed`; `applying_a_button_discovers_html_button`; `applying_a_div_discovers_div`; `a_div_with_material_also_discovers_data_attribute`; `a_syntax_error_or_a_denied_apply_discovers_nothing`. En `codex_world`: `lighting_the_panel_discovers_first_creation_once`; `a_wrong_id_discovers_nothing`.

- [ ] **Step 2: Correr y ver que fallan** — `cargo test -p codex_hack -p codex_world --locked discover` → FAIL.

- [ ] **Step 3: Implementar** los emisores con las firmas de arriba (`apply_code` ya tiene `#[allow(clippy::too_many_arguments)]`).

- [ ] **Step 4: Correr y ver que pasan** — `cargo test --workspace --locked` → verde.

- [ ] **Step 5: Commit** — `git add crates && git commit -m "Codex: hack y mundo emiten Discovered"`

---

### Task 5: Menú: abrir, cerrar y pausar

**Files:**
- Create: `crates/codex_book/src/menu.rs`
- Modify: `crates/codex_book/src/lib.rs`, `crates/codex_hack/src/button.rs` y `crates/codex_hack/src/reveal.rs` (`E` solo con `Simulation::Running`)
- Test: en `menu.rs`, `button.rs` y `reveal.rs`

**Interfaces:**
- Produces: `#[derive(Resource, Default, PartialEq, Eq, Clone, Copy, Debug)] pub enum BookMode { #[default] Closed, Open }`.
- Produces: `fn next_book_mode(mode: BookMode, hack: HackMode, c: bool, esc: bool) -> BookMode` (pura): abre con `c` si el modo es `Closed` y `hack` es `Closed`; cierra con `c` o `esc` si está `Open`; y se cierra sola si `hack` es `Open`.
- Produces: `fn update_book_mode(keys, hack, mut mode)`; `fn sync_book_pause(...)`: al abrir pone `Simulation::Paused`; al cerrar **por sus teclas** pone `Running`; al cerrarse **porque el Hacker Mode se abrió** no toca `Simulation` (ya lo dejó pausado el Hacker Mode).
- `press_button` y `reveal_located` pasan a correr también con `.run_if(resource_equals(Simulation::Running))`: con el Codex abierto la `E` no hace nada.

- [ ] **Step 1: Escribir las pruebas que fallan**: puras, para `next_book_mode` (tabla de los casos de arriba, incluido `c` con `hack` abierto → no abre); con `App`: `c_opens_and_pauses_the_world`; `c_or_esc_closes_and_resumes`; `typing_c_in_the_hack_line_does_not_open_the_codex` (modo `Open`, `c` → sigue `Closed`); `opening_the_hack_mode_closes_the_codex_and_leaves_the_world_paused`; `external_pause_is_not_overwritten_on_open_close_without_changes`; en `button.rs`: `e_does_nothing_while_the_world_is_paused`; en `reveal.rs`: `e_does_not_reveal_while_the_world_is_paused`. Las pruebas existentes de `button.rs` y `reveal.rs` necesitan `init_resource::<Simulation>()`.

- [ ] **Step 2: Correr y ver que fallan** — `cargo test -p codex_book -p codex_hack --locked` → FAIL.

- [ ] **Step 3: Implementar** con las firmas de arriba; `BookPlugin` registra `BookMode` y los sistemas en `PreUpdate`, después de `InputSystems` y de la actualización del modo del Hacker Mode.

- [ ] **Step 4: Correr y ver que pasan** — `cargo test --workspace --locked` → verde (incluidas las pruebas viejas ya ajustadas).

- [ ] **Step 5: Commit** — `git add crates && git commit -m "Codex: se abre con C, pausa el mundo y convive con el Hacker Mode"`

---

### Task 6: Menú: lista y detalle

**Files:**
- Modify: `crates/codex_book/src/menu.rs`
- Test: en `menu.rs`

**Interfaces:**
- Consumes: `Catalog`, `Codex`, `BookMode`, `HackFont`.
- Produces: `pub enum Row { Heading(Lang), Entry { id: String, unread: bool }, Locked }`; `pub fn visible_rows(catalog: &Catalog, codex: &Codex) -> Vec<Row>` (pura): por cada `Lang` con algo que mostrar, un `Heading` y debajo sus entradas desbloqueadas en el orden del catálogo, y un `Locked` por cada `teaser` aún bloqueado; nunca una fila por una entrada bloqueada que no sea `teaser`.
- Produces: `#[derive(Resource, Default)] pub struct Selection(pub usize)` (índice entre las filas `Entry`); `fn step_selection(len: usize, current: usize, delta: i32) -> usize` (con vuelta, como en el Scanner); `fn detail_text(entry: &Entry) -> String` (título y secciones en orden, `## En el juego` marcado).
- Sistemas: `spawn_menu` en `PostStartup` (necesita `HackFont`, que carga `codex_hack` en `Startup`), `show_menu` (visible solo con `BookMode::Open`), `navigate` (`↑`/`↓` con el menú abierto), `refresh_menu` (reconstruye filas y detalle cuando cambia `Codex`, la selección o al abrir), y al mostrar una entrada la marca como leída.

- [ ] **Step 1: Escribir las pruebas que fallan**: puras: `visible_rows_starts_with_only_the_initial_entry`; `a_locked_non_teaser_entry_never_appears`; `a_locked_teaser_appears_as_locked`; `unlocked_entries_keep_catalog_order_under_their_language`; `unread_is_marked_and_cleared_by_reading`; `step_selection_wraps_both_ways_and_handles_empty`; `detail_text_includes_every_section`; con `App`: `the_menu_is_hidden_until_c_and_shown_after`; `arrows_move_the_selection_only_while_open`; `showing_an_entry_marks_it_read`.

- [ ] **Step 2: Correr y ver que fallan** — `cargo test -p codex_book --locked menu` → FAIL.
- [ ] **Step 3: Implementar** con las firmas de arriba y el estilo del panel del Hacker Mode (mismos colores y fuente).
- [ ] **Step 4: Correr y ver que pasan** — `cargo test -p codex_book --locked` → verde.
- [ ] **Step 5: Commit** — `git add crates && git commit -m "Codex: lista, detalle y navegación del menú"`

---

### Task 7: Aviso de nueva entrada

**Files:**
- Create: `crates/codex_book/src/notice.rs`
- Modify: `crates/codex_book/src/lib.rs`
- Test: en `notice.rs`

**Interfaces:**
- Consumes: `Unlocked` (Task 2), `BookMode`, `Time`.
- Produces: `pub const NOTICE_SECONDS: f32 = 2.;` `pub const NOTICE_TEXT: &str = "Codex: nueva entrada [C]";` `#[derive(Resource, Default)] pub struct Notice { pub remaining: f32 }`; `fn tick_notice(...)`: cada `Unlocked` con el Codex **cerrado** pone `remaining = NOTICE_SECONDS` (fundir varios en uno: no se suman ni se reinician en cadena más allá de reponer el tiempo); con el Codex abierto no se muestra; una línea de texto abajo que aparece mientras `remaining > 0`.

- [ ] **Step 1: Escribir las pruebas que fallan**: `an_unlock_shows_the_notice_for_two_seconds` (con `TimeUpdateStrategy::ManualDuration`); `two_unlocks_in_a_row_show_one_line_and_restart_the_time`; `no_notice_while_the_codex_is_open`; `the_notice_text_is_exact`; `unlocking_the_same_thing_twice_notices_once` (usa `Discovered` duplicado de punta a punta).
- [ ] **Step 2: Correr y ver que fallan** — `cargo test -p codex_book --locked notice` → FAIL.
- [ ] **Step 3: Implementar** con las firmas de arriba.
- [ ] **Step 4: Correr y ver que pasan** — `cargo test -p codex_book --locked` → verde.
- [ ] **Step 5: Commit** — `git add crates && git commit -m "Codex: aviso de 2 s al desbloquear una entrada"`

---

### Task 8: Integración en el juego y documentación

**Files:**
- Modify: `crates/codex_game/Cargo.toml` (`codex_book`), `crates/codex_game/src/main.rs` (`BookPlugin` en `mount_scene`, después de `HackPlugin`), `docs/07-audit/decision-log.md` ([D-155](../../07-audit/decision-log.md#d-155)), `docs/06-production/prototype-roadmap.md`, `docs/02-pedagogy/codex.md`, `docs/07-audit/README.md`, `CHANGELOG.md` (`[Sin publicar]`)
- Test: en `crates/codex_game/src/main.rs`

**Interfaces:**
- Consumes: todo lo anterior.

- [ ] **Step 1: Escribir las pruebas de integración que fallan**, con los plugins reales: `the_codex_starts_with_only_the_initial_entry`; `creating_a_button_unlocks_button_and_shows_the_notice`; `reading_the_panel_with_the_mode_open_unlocks_attribute_and_id`; `lighting_the_room_unlocks_first_creation`; `the_whole_route_fills_the_codex_in_order` (escanear, revelar, leer, crear, pulsar, y abrir el Codex con `C`: aparecen las entradas esperadas y nada más); `the_codex_survives_a_death` (con un `Died` o equivalente: el registro sigue igual).
- [ ] **Step 2: Correr y ver que fallan** — `cargo test -p codex_game --locked codex` → FAIL.
- [ ] **Step 3: Cablear** `BookPlugin` y la dependencia; escribir **D-155** (decisión del Codex mínimo: menú, tres clases, desbloqueo, aviso, contrato `Discovered`, y las alternativas descartadas del diseño), marcar el punto del Codex mínimo en el roadmap, anotar en `codex.md` qué entró y qué quedó afuera, subir los contadores del README de `07-audit` y completar el CHANGELOG.
- [ ] **Step 4: Verificar todo**

Run: `cargo test --workspace --locked`, `cargo clippy --workspace --locked --all-targets -- -D warnings`, `cargo fmt --check`
Expected: sin fallas ni avisos.

- [ ] **Step 5: Verificación manual** — `cargo run -p codex_game --release`: `C` abre y pausa; solo se ve «Elemento y etiqueta»; al abrir el Hacker Mode con un objeto aparece el aviso y la entrada nueva; `C` dentro de la línea del Hacker Mode escribe una `c`; `E` no pulsa botones con el Codex abierto. Anotar el resultado en el PR.
- [ ] **Step 6: Commit** — `git add -A crates docs CHANGELOG.md && git commit -m "D-155: el Codex mínimo"`

Al aceptarse el PR a `dev` se versiona como MENOR (`v0.15.0`), según [CLAUDE.md](../../../CLAUDE.md#flujo-de-ramas-y-versiones).
