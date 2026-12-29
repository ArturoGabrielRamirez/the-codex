# Hacker Mode, etapa 1: consola y Energy — plan de implementación

> **Para quien lo ejecute:** SUB-SKILL OBLIGATORIA: superpowers:subagent-driven-development o superpowers:executing-plans, tarea por tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** escribir código en una consola debajo del suelo, con vista previa del costo, NAVI a la izquierda y la Energy solo en el HUD.

**Arquitectura:** `panel.rs` se parte en tema, entrada, vista previa y consola; el panel viejo conserva los datos del objeto hasta la etapa 2. Lo que decide (tramos, ventana, estado, vista previa) son funciones puras, y los sistemas de Bevy solo dibujan. La vista previa llama a `decide`, la misma función que usa `Ctrl+Enter`.

**Tecnología:** Rust, Bevy 0.17.3 (`bevy_ui`), `html5ever` ya presente.

**Diseño:** [2026-12-29-hacker-mode-console-design.md](../specs/2026-12-29-hacker-mode-console-design.md) · **Decisión:** [D-203](../../07-audit/decision-log.md#d-203)

## Restricciones globales

- Rama `feat/hacker-mode-visual`. Sin dependencias nuevas.
- No cambian costos, resultados, alcance, pausa, creación ni teclas.
- Escena de 960×540. Todo texto nuevo mide 14 px; la línea de entrada, 18 px. Fuente: `HackFont`.
- Textos y comentarios en español; identificadores en inglés.
- La vista previa nunca distingue un `id` correcto de uno equivocado.
- Con el modo cerrado, la pista `[TAB]`, el globo y el aviso del Codex quedan igual.
- `discover_on_inspect`, `discover_rows` y sus pruebas no se tocan.
- Colores RGB: elegido `148,255,218` · nombres `95,220,145` · etiqueta `120,175,255` · valor y Energy `255,200,90` · atributo `170,255,215` · falta, costo y vista previa `255,80,190` · error `255,140,130` · secundario `120,195,160`.

## Foco de revisión

1. **Línea válida que quedó sin aplicar y la Energy cambia:** la vista previa se recalcula y desaparece si ya no alcanza (tarea 3).
2. **Línea con solo espacios:** no hay vista previa ni tecla `Ctrl+Enter` (tareas 3 y 6).
3. **Acentos y `ñ` en el borde de la ventana:** no hay pánico ni caracteres partidos (tarea 4).
4. **Energy por encima de la base:** los puntos por gastar son los últimos, después de la marca (tarea 7).
5. **`NoEffect` con el modo cerrado:** al reabrir con la línea vacía se ve el resultado (tarea 6).

## Archivos

| Archivo | Responsabilidad | Tarea |
|---|---|---|
| `crates/codex_hack/src/theme.rs` | `HackFont`, colores, `label` | 1 |
| `crates/codex_hack/src/input.rs` | `InputLine`, `Caret`, teclado, ventana y tramos visibles | 1, 4 |
| `crates/codex_hack/src/testing.rs` | Ayudas de prueba, solo `cfg(test)` | 1 |
| `crates/codex_html/src/highlight.rs` | Cortar HTML en tramos con tipo | 2 |
| `crates/codex_hack/src/preview.rs` | `Preview` | 3 |
| `crates/codex_hack/src/wrap.rs` | Cortar texto en renglones | 5 |
| `crates/codex_navi/src/console_box.rs` | Caja de NAVI | 5 |
| `crates/codex_hack/src/console.rs` | Fondo, `ESCRIBIR`, estado y teclas | 6 |
| `crates/codex_hack/src/hud.rs`, `crates/codex_world/src/asphyxia.rs` | Energy y oxígeno | 7 |
| `crates/codex_book/src/notice.rs` | Lugar del aviso | 8 |

---

### Tarea 1: separar tema, entrada y ayudas de prueba

Sin cambios de comportamiento.

**Archivos:** crear `theme.rs`, `input.rs`, `testing.rs` en `crates/codex_hack/src/`; modificar `panel.rs`, `lib.rs`, `editor.rs`, `button.rs`, `scan_command.rs`, `scanner.rs`.

**Produce:**
- `theme`: `pub struct HackFont(pub Handle<Font>)`, los colores que hoy están en `panel.rs`, `pub(crate) fn label(text: &str, size: f32, color: Color, font: &Handle<Font>) -> impl Bundle` y `ThemePlugin`, que carga la fuente en `PreStartup`.
- `input`: `InputLine(pub String)`, `Caret(pub usize)`, `pub(crate) const MAX_LINE: usize = 80`, `byte_of(text: &str, index: usize) -> usize` e `InputPlugin`, con `capture_input` en `PreUpdate` después de `update_mode`.
- `testing`: `app() -> App`, `tap`, `key_event`, `type_text`, `press`, `line`, `caret`, `open_with`, `spawn_player`, `ctrl_enter`, `text::<M>`, `display::<M>`, con las firmas que hoy tienen en las pruebas de `panel.rs`.

- [ ] **Paso 1:** correr `cargo test -p codex_hack` y anotar cuántas pruebas pasan.
- [ ] **Paso 2:** mover el código. `lib.rs` pasa a `pub use theme::HackFont;`. `show_line` e `InputText` quedan en `panel.rs` hasta la tarea 6.
- [ ] **Paso 3:** mover a `input.rs` las pruebas de escritura y cursor, desde `ctrl_q_types_nothing` hasta `line_survives_closing_and_reopening`, más `line_is_capped_at_80_chars` y `released_keys_do_not_type`. Mover `font_file_is_a_valid_font` a `theme.rs`.
- [ ] **Paso 4:** correr `cargo test -p codex_hack`. Esperado: la misma cantidad, todas pasan.
- [ ] **Paso 5:** commit `Separa el tema y la entrada de texto del panel del Hacker Mode`.

### Tarea 2: tramos de HTML con tipo

**Archivos:** crear `crates/codex_html/src/highlight.rs`; exportar desde `crates/codex_html/src/lib.rs`.

**Produce:**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind { Tag, Attr, Value, Text, Missing }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> { pub text: &'a str, pub kind: TokenKind }
pub fn highlight(source: &str) -> Vec<Token<'_>>
```

Reglas: `<`, `</`, el nombre, `>` y `/>` son `Tag`. Dentro de una etiqueta, espacios, nombres de atributo y `=` son `Attr`; el valor, con sus comillas, es `Value` y llega al final si no cierra. `???` fuera de comillas es `Missing`. Un `<` que no abre ni cierra una etiqueta es `Text`. Los tramos vecinos del mismo tipo se unen.

- [ ] **Paso 1: pruebas que fallan**

```rust
fn kinds(s: &str) -> Vec<(&str, TokenKind)> {
    highlight(s).into_iter().map(|t| (t.text, t.kind)).collect()
}

#[test]
fn a_button_has_every_kind() {
    assert_eq!(kinds(r#"<button id="a">Abrir</button>"#), [
        ("<button", Tag), (" id=", Attr), (r#""a""#, Value), (">", Tag),
        ("Abrir", Text), ("</button>", Tag),
    ]);
}

#[test]
fn question_marks_are_missing_in_text_and_inside_a_tag() {
    assert_eq!(kinds(r#"<div id="G">???</div>"#)[4], ("???", Missing));
    assert!(kinds(r#"<p id="SIGN_01" ???>"#).contains(&("???", Missing)));
    assert!(!kinds(r#"<p id="???">"#).iter().any(|t| t.1 == Missing));
}

#[test]
fn the_pieces_always_add_up_to_the_source() {
    let full = r#"<div class="año" data-x='ñ' b=c>¿Sí? < 3 ???</div> /scan"#;
    for end in full.char_indices().map(|(i, _)| i).chain([full.len()]) {
        let source = &full[..end];
        let joined: String = highlight(source).iter().map(|t| t.text).collect();
        assert_eq!(joined, source);
    }
}
```

- [ ] **Paso 2:** `cargo test -p codex_html highlight`. Esperado: no compila, falta `highlight`.
- [ ] **Paso 3:** implementar un recorrido por `char_indices` con estado (texto, etiqueta, comilla abierta).
- [ ] **Paso 4:** repetir el paso 2. Esperado: pasan.
- [ ] **Paso 5:** commit `Agrega el corte de HTML en tramos con tipo`.

### Tarea 3: vista previa

**Archivos:** crear `crates/codex_hack/src/preview.rs`; registrar en `lib.rs`.

**Usa:** `editor::{decide, Stock, Energy, Kind, NewElement, apply_code}`, `scan_command::{is_command, parse_command, run_command}` (pasar `run_command` a `pub(crate)`), `input::InputLine`.

**Produce:**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Planned { pub text: String, pub cost: u32 }
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(crate) struct Preview(pub Option<Planned>);
pub(crate) fn plan(line: &str, energy: u32, stock: &Stock) -> Option<Planned>
pub(crate) fn refresh_preview(/* sistema */)
```

`plan` devuelve `Some` solo si `parse_command` da `Ok` o `decide` da `Applied`. El sistema corre en `Update` después de `apply_code` y `run_command`; con el modo cerrado o sin jugador deja `None`; escribe con `set_if_neq`.

- [ ] **Paso 1: pruebas que fallan**

Textos exactos, con 10 de Energy y el material necesario:

| Línea | `text` | `cost` |
|---|---|---|
| `<button id="a">x</button>` | `Crea un botón delante tuyo · -1 Energy` | 1 |
| `<div></div>` | `Crea un div delante tuyo · sin costo` | 0 |
| `<div data-material="wood"></div>` | `Crea un div de madera delante tuyo · -3 Energy y 1 madera` | 3 |
| `<div data-material="stone"></div>` | `Crea un div de piedra delante tuyo · -3 Energy y 1 piedra` | 3 |
| `<div data-material="water"></div>` | `Derrama agua delante tuyo · -3 Energy y agua del frasco` | 3 |
| `<div data-material="sand"></div>` | `Derrama arena delante tuyo · -3 Energy y arena de la bolsa` | 3 |
| `<div data-material="ash"></div>` | `Derrama ceniza delante tuyo · -3 Energy y ceniza de la bolsa` | 3 |
| `/scan` | `Escanea alrededor · sin costo` | 0 |

  - `each_line_says_what_it_makes_and_costs`: recorre la tabla.
  - `the_cost_is_the_one_decide_charges`: para cada línea HTML, `plan(..).cost == decide(..).cost`.
  - `the_id_never_changes_the_preview`: `gatebtn`, `gate-btn` y `light-btn` dan lo mismo.
  - `what_cannot_be_applied_has_no_preview`: `""`, `"   "`, `<button`, `<p></p>`, `/nada`, botón con 0 de Energy y madera sin unidades dan `None`.
  - `losing_energy_removes_the_preview`: con la app abierta y un botón escrito, pasar `Energy` a 0 deja `Preview(None)`.
  - `typing_changes_nothing_else`: escribir una línea válida deja igual `Energy`, `Inventory`, `Hand` y `LastResult`, y no emite `Happened` ni `Discovered`.
  - `applying_or_closing_clears_it`: tras `ctrl_enter`, y tras `Esc`, queda `Preview(None)`.

- [ ] **Paso 2:** `cargo test -p codex_hack preview`. Esperado: no compila.
- [ ] **Paso 3:** implementar. El nombre del material sale de `Material::props().name` en minúsculas.
- [ ] **Paso 4:** repetir el paso 2. Esperado: pasan.
- [ ] **Paso 5:** commit `Calcula la vista previa de la línea con las reglas del editor`.

### Tarea 4: ventana visible y tramos de la línea

**Archivos:** modificar `crates/codex_hack/src/input.rs`.

**Usa:** `codex_html::{highlight, TokenKind}`, `scan_command::is_command`.

**Produce:**

```rust
pub(crate) const VISIBLE: usize = 50; // celdas, contando la del cursor
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece { Code(TokenKind), Cursor, More }
/// Primera celda visible; se mueve lo mínimo desde `start`. `at`: cursor, en caracteres.
pub(crate) fn window_start(len: usize, at: usize, start: usize) -> usize
/// Lo que se dibuja, en orden. `More` es `…` y ocupa la celda del extremo cortado.
pub(crate) fn pieces(line: &str, at: usize, start: usize) -> Vec<(String, Piece)>
```

La línea ocupa `len + 1` celdas. El cursor nunca cae sobre un `…`. Al final de la línea, su texto es `"\u{a0}"`, para que el fondo se dibuje. Un comando va entero como `Code(Text)`. Algoritmo de la ventana:

```rust
let cells = len + 1;
if cells <= VISIBLE { return 0; }
let last = cells - VISIBLE;
let mut start = start.min(last);
if start > 0 && at < start + 1 { start = at.saturating_sub(1); }
if start < last && at + 2 > start + VISIBLE { start = (at + 2 - VISIBLE).min(last); }
start
```

- [ ] **Paso 1: pruebas que fallan**
  - `short_lines_do_not_scroll`: `window_start(49, 49, 7) == 0`.
  - `the_cursor_is_always_in_view`: para `len` en `[0, 49, 50, 51, 80]`, llevar `at` de `len` a 0 y volver, encadenando `start`. En cada paso, `pieces` tiene un solo `Cursor`, suma como mucho 50 caracteres y el cursor no queda reemplazado por `…`.
  - `the_window_moves_as_little_as_possible`: con `len` 80, `window_start(80, 80, 0) == 31`, `window_start(80, 40, 31) == 31` y `window_start(80, 20, 31) == 19`.
  - `cut_sides_show_an_ellipsis`: con 80 caracteres, al final solo hay `…` a la izquierda, al principio solo a la derecha y con `at` 40, `start` 15, en los dos lados.
  - `accents_survive_the_edges`: con `"ñ".repeat(80)` no hay pánico en ningún `at`.
  - `a_command_is_plain_text`: `pieces("/scan", 5, 0) == [("/scan", Code(Text)), ("\u{a0}", Cursor)]`.
- [ ] **Paso 2:** `cargo test -p codex_hack input`. Esperado: no compila.
- [ ] **Paso 3:** implementar; `pieces` corta por caracteres los tramos de `highlight`.
- [ ] **Paso 4:** repetir el paso 2. Esperado: pasan.
- [ ] **Paso 5:** commit `Desplaza la línea larga siguiendo al cursor`.

### Tarea 5: NAVI en su caja

**Archivos:** crear `crates/codex_hack/src/wrap.rs` y `crates/codex_navi/src/console_box.rs`; modificar `bubble.rs`, `pages.rs`, `lines.rs` y `lib.rs` de `codex_navi`, y `lib.rs` de `codex_hack`.

**Produce:**
- `pub fn codex_hack::wrap_words(text: &str, cols: usize) -> Vec<String>`: corta entre palabras; una palabra más larga que `cols` queda sola. `paginate` pasa a usarla.
- `pub(crate) fn rewrap(page: &str) -> String` en `pages.rs`, con `BOX_CHARS = 27`; `BOX_LINES = 4` lo exige la prueba.
- `pub(crate) fn footer(bubble: &Bubble, mode: HackMode) -> String` en `bubble.rs`, con los textos de hoy.
- `console_box`: `BoxRoot`, `BoxName`, `BoxBody`, `BoxKey`, `spawn_box` en `PostStartup` y `show_box` después de `show_bubble`.
- `#[cfg(test)] LineId::all() -> Vec<LineId>` en `lines.rs`: las 24 líneas.

Caja: absoluta, izquierda 20, arriba 378, 316×114, borde de 1 px, relleno horizontal 10 y vertical 6, `GlobalZIndex(8)`. Retrato a la izquierda. A la derecha, un renglón con nombre y tecla en los extremos, y debajo el texto. Callada, texto y tecla quedan vacíos.

- [ ] **Paso 1: pruebas que fallan**
  - `every_line_fits_in_the_box`: para cada `LineId::all()` y cada página, `rewrap` da hasta 4 renglones de hasta 27 caracteres y conserva todas las palabras.
  - `the_box_replaces_the_bubble_while_open`: cerrado, `BubbleRoot` es `Flex` y `BoxRoot` es `None`; abierto, al revés.
  - `opening_keeps_the_page`: avanzar una página, abrir y cerrar no cambia `Bubble::page()`.
  - `silent_navi_shows_only_her_name`: callada y con el modo abierto, `BoxRoot` es `Flex`, `BoxName` es `Script::name()` y `BoxBody` y `BoxKey` están vacíos.
  - `the_portrait_follows_the_letters_while_silent`: tras recuperar la N con el modo abierto y sin globo, se ven más píxeles.
- [ ] **Paso 2: adaptar las pruebas que describen lo viejo**
  - `the_bubble_says_which_key_moves_it`: con el modo abierto lee `BoxKey`.
  - `it_stays_centered_above_the_hint`: con el modo abierto espera el globo oculto.
  - `pages_keep_every_word_and_at_most_two_lines`: recorre `LineId::all()`.
- [ ] **Paso 3:** `cargo test -p codex_navi`. Esperado: no compila.
- [ ] **Paso 4:** implementar. `show_box` llama a `show_pixels` siempre que el modo esté abierto.
- [ ] **Paso 5:** repetir el paso 3. Esperado: pasan.
- [ ] **Paso 6:** commit `Lleva a NAVI a su caja con el Hacker Mode abierto`.

### Tarea 6: consola

**Archivos:** crear `crates/codex_hack/src/console.rs`; modificar `panel.rs`, `feedback.rs`, `wrap.rs` y `lib.rs`.

**Usa:** `Preview`, `pieces`, `window_start`, `wrap_words`, `ResultIcons`, `icon_color`, `ICON_SIZE`, `LastResult`, `LastCost`, `LastMessage`.

**Produce:**

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Status {
    Empty,
    Preview(String),
    Result { result: CodeResult, title: String, message: Vec<String> },
}
pub(crate) fn status(preview: &Preview, last: &LastResult, cost: &LastCost, message: &LastMessage) -> Status
/// En `wrap.rs`: corta entre palabras; si pasa de dos renglones o de `cols`, corta por caracteres.
pub(crate) fn wrap_message(text: &str, cols: usize) -> Vec<String>
```

Componentes: `ConsoleRoot`, `InputText`, `StatusIcon`, `StatusText`, `StatusMessage`, `ApplyKey`, `KeyRow`.

Medidas: fondo de `y = 369` hasta abajo, a todo el ancho, `GlobalZIndex(7)`, color `3,10,8` con alfa 248. Caja `ESCRIBIR` en izquierda 346, arriba 378, 594×114, borde azul de 1 px, relleno horizontal 12 y vertical 6. Teclas en izquierda 20, arriba 503, cada una con borde y su texto al lado. Mensajes a 65 columnas.

Títulos: `Applied · -1 Energy` (con el costo real), `Applied · sin costo`, `NoEffect`; los demás, `<label> · no gastó Energy`.

- [ ] **Paso 1: pruebas que fallan**
  - `a_preview_hides_the_last_result`, y al volver inválida la línea reaparece el resultado con su mensaje.
  - `titles_name_the_result_and_its_cost`: los textos de arriba, para los cinco resultados.
  - `the_longest_message_fits_in_two_lines`: `wrap_message` con el error de `data-material` y un valor de 52 letras (127 caracteres) y con `comando desconocido` y una línea de 80. Dos renglones de hasta 65 y, sin espacios, el mismo texto.
  - `the_console_shows_only_while_open`.
  - `the_apply_key_needs_something_written`: `ApplyKey` es `None` con `""` y `"   "`, y `Flex` con `"a"`.
  - `the_line_is_drawn_with_its_colors`: con `<div>` escrito, los tramos hijos de `InputText`, unidos, dan `<div>` más la celda del cursor, y el primero lleva el color de etiqueta.
  - `the_cursor_turns_red_on_an_error`: tras aplicar `<p></p>`, el fondo del cursor es el color de error; al corregir la línea deja de serlo.
  - `a_silent_button_is_told_on_reopening`: `LastResult` en `NoEffect` con el modo cerrado; al abrir con la línea vacía, `StatusText` es `NoEffect`.
- [ ] **Paso 2: mover las pruebas viejas sin perder lo que protegen**

  | Prueba de `panel.rs` | Destino |
  |---|---|
  | `help_row_*` (3) | `console.rs`: `Ctrl+Enter` Aplicar, `/scan` Escanear, `↑ ↓` Objeto, `Esc` Reanudar |
  | `result_row_*`, `a_free_creation_*`, `the_result_icon_*` | `console.rs`, con los títulos nuevos |
  | `error_row_*` | `console.rs`, comparando `StatusMessage` sin saltos con `LastMessage` |
  | `long_line_wraps_inside_the_panel` | La reemplaza `the_cursor_is_always_in_view` (tarea 4) |
  | `energy_row_follows_the_energy` y la mitad de Energy de `result_and_energy_rows_follow_the_resources` | `hud.rs`, en la tarea 7 |
  | `each_part_of_the_panel_*`, `sections_are_separated_*`, `result_and_energy_rows_are_not_row_labels` | Quedan reducidas a `DataSection`; se borra lo que compara secciones que ya no existen |
  | Las que comparan `InputText` con `_` | Comparan los tramos unidos |

- [ ] **Paso 3:** `cargo test -p codex_hack console`. Esperado: no compila.
- [ ] **Paso 4:** implementar. `InputText` es `Text("> ")` con hijos `TextSpan` y `LineBreak::NoWrap`; el cursor usa `TextBackgroundColor`. Los sistemas corren después de `refresh_preview`. Borrar del panel código, Energy y ayudas, y `show_panel_icon` de `feedback.rs`.
- [ ] **Paso 5:** `cargo test -p codex_hack`. Esperado: pasan todas.
- [ ] **Paso 6:** commit `Escribe el código en una consola debajo del suelo`.

### Tarea 7: Energy en el HUD y barra de oxígeno

**Archivos:** modificar `crates/codex_hack/src/hud.rs` y `crates/codex_world/src/asphyxia.rs`.

**Usa:** `Preview`, `HackFont`.

**Produce:** `EnergyNumber`, `EnergyCost` y `Spending` (marca de un punto por gastar).

Orden de la fila: `EnergyBar`, `EnergyNumber`, `ContainerIcon`, `EnergyCost`. Texto de 14 px. El costo dice `-1 al aplicar` y solo se ve si `cost > 0`. Los últimos `cost` puntos encendidos llevan `Spending` y borde magenta de 1 px. `ContainerIcon` pasa a `Display::None` cuando está oculto, para no dejar un hueco, y conserva su `Visibility`. `BAR_TOP` del oxígeno pasa de 50 a 70: la fila de Energy termina en 66.

- [ ] **Paso 1: pruebas que fallan**
  - `the_number_follows_the_energy`: `10`, y `9` tras crear un botón; se ve con el modo cerrado.
  - `a_valid_line_shows_its_cost`: con un botón escrito, `-1 al aplicar` y 1 `Spending`; con madera disponible, `-3 al aplicar` y 3; con `<div></div>`, nada.
  - `over_the_base_the_last_points_are_spent`: con 11 de Energy y un botón, `Spending` está en el punto posterior a la marca.
  - `the_cost_goes_after_the_container`: orden de los hijos de la fila.
  - `a_hidden_container_leaves_no_gap`: con la mano vacía, `Display::None`.
  - En `asphyxia.rs`, `the_bar_sits_below_the_energy`: `top == Val::Px(70.)`.
- [ ] **Paso 2:** `cargo test -p codex_hack hud`. Esperado: no compila.
- [ ] **Paso 3:** implementar; `sync_energy_bar` corre si cambia `Energy` o `Preview`, después de `refresh_preview`.
- [ ] **Paso 4:** correr `cargo test -p codex_hack hud` y `cargo test -p codex_world asphyxia`. Esperado: pasan.
- [ ] **Paso 5:** commit `Muestra el número y el costo en la barra de Energy`.

### Tarea 8: aviso del Codex

**Archivos:** modificar `crates/codex_book/src/notice.rs`.

- [ ] **Paso 1: prueba que falla**, `the_notice_leaves_the_keys_free_while_hacking`: con `HackMode::Open`, `left == Val::Auto` y `right == Val::Px(20.)`; al cerrar, `left == Val::Px(16.)` y `right == Val::Auto`. `bottom` es 16 en ambos. La app de prueba suma `init_resource::<HackMode>()`.
- [ ] **Paso 2:** `cargo test -p codex_book notice`. Esperado: falla en `left`.
- [ ] **Paso 3:** implementar en `tick_notice`, leyendo `Res<HackMode>`.
- [ ] **Paso 4:** repetir el paso 2. Esperado: pasan.
- [ ] **Paso 5:** commit `Corre el aviso del Codex para no tapar las teclas`.

### Tarea 9: revisión en el juego y documentos

**Archivos:** `docs/03-systems/hacker-mode.md`, `CHANGELOG.md` y los que señale la skill `doc-audit`.

- [ ] **Paso 1:** correr `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` y `cargo test --workspace --no-run`. Con todo compilado, correr a la vez `cargo test -p <crate>` por cada crate. Esperado: sin avisos ni fallos.
- [ ] **Paso 2:** abrir el juego con `cargo run -p codex_game` y capturar, a 960×540 y en pantalla completa (`F11`): NAVI callada, línea válida, error y resultado. Revisar también una línea de 80 caracteres, el oxígeno bajo el agua con costo a la vista, y el aviso del Codex.
- [ ] **Paso 3:** comparar con `hm-a-real-1`, `-2` y `-3`, y anotar cada diferencia con su motivo. Corregir lo que contradiga el diseño.
- [ ] **Paso 4:** en `hacker-mode.md`, describir en presente la consola, la vista previa y NAVI abajo, citando D-203. En el CHANGELOG, anotar bajo `[Sin publicar]`.
- [ ] **Paso 5:** commit `Documenta la consola del Hacker Mode`. Mostrar las capturas a Horacio antes de seguir con la etapa 2. Avisar a Arturo del cambio en `asphyxia.rs`.
