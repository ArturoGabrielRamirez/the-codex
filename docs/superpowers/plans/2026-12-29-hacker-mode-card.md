# Hacker Mode, etapa 2: tarjeta, nombres y conexiones — plan de implementación

> **Para quien lo ejecute:** SUB-SKILL OBLIGATORIA: superpowers:subagent-driven-development o superpowers:executing-plans, tarea por tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** el código se lee junto al objeto elegido, los demás muestran su nombre y el panel de arriba a la derecha desaparece.

**Arquitectura:** cortar en renglones y ubicar rectángulos son funciones puras; los sistemas de Bevy solo juntan datos y dibujan con `bevy_ui`, en coordenadas de la escena.

**Tecnología:** Rust, Bevy 0.17.3, sin dependencias nuevas.

**Diseño:** [2026-12-29-hacker-mode-card-design.md](../specs/2026-12-29-hacker-mode-card-design.md) · **Decisión:** [D-203](../../07-audit/decision-log.md#d-203)

## Restricciones globales

- Rama `feat/hacker-mode-visual`. Sin dependencias nuevas.
- No cambian costos, resultados, alcance, pausa, creación ni teclas.
- Escena de 960×540; la cámara es fija: `x_ui = x + 480`, `y_ui = 270 - y`. Nada que haya que leer baja de 14 px. Fuente `HackFont`, avance 0,6 em, renglón 1,2.
- Textos y comentarios en español; identificadores en inglés.
- Un objeto `Unscanned` o `Visibility::Hidden` no tiene nombre, tarjeta, etiqueta ni línea, y no cuenta como obstáculo.
- Antes de que un mecanismo responda, un control con `id` correcto y uno equivocado se ven igual.
- `discover_on_inspect`, `discover_rows` y sus pruebas no se tocan.
- Colores: borde y línea de la tarjeta `148,255,218` · nombres `95,220,145` · etiquetas, costo y lo que falta `255,80,190` · secundario `120,195,160`.
- Capas: líneas 7, tarjeta, etiquetas y nombres 8, aviso del Codex 9.

## Foco de revisión

1. **Línea de 80 caracteres en un elemento creado:** la tarjeta corta renglones y queda entera sobre la consola (tareas 1 y 3).
2. **Elemento sin `id`** (`<div></div>`): tarjeta y nombre dicen `(sin id)` donde haga falta, sin renglones vacíos (tareas 3 y 5).
3. **Objeto junto a un borde o a la consola:** tarjeta, etiquetas y nombres no se salen (tarea 2).
4. **Elegir con `↑ ↓` un objeto y volver:** la tarjeta se mueve con él y no quedan líneas viejas (tareas 3 y 4).
5. **Cerrar el modo o quedarse sin objeto:** no queda nada dibujado (tareas 3, 4 y 5).

## Archivos

| Archivo | Responsabilidad | Tarea |
|---|---|---|
| `crates/codex_html/src/layout.rs` | Elemento en renglones con tipo | 1 |
| `crates/codex_hack/src/place.rs` | Geometría pura | 2 |
| `crates/codex_hack/src/card.rs` | Tarjeta y su línea | 3 |
| `crates/codex_hack/src/links.rs` | Etiquetas, conexión y nombres | 4, 5 |
| `crates/codex_hack/src/panel.rs` | Pista del modo cerrado y avisos al Codex | 3 |
| `crates/codex_hack/src/scanner.rs` | Lista, cursor y color del contorno | 3, 5, 6 |

---

### Task 1: renglones de un elemento

**Archivos:** crear `crates/codex_html/src/layout.rs`; modificar `crates/codex_html/src/lib.rs`.

**Produce:** `pub fn layout(source: &str, cols: usize) -> Vec<Vec<(String, TokenKind)>>`.

Parte de `highlight`. La etiqueta de apertura va con su primer atributo; cada atributo siguiente, y un `???` dentro de la etiqueta, va en otro renglón sangrado hasta la columna del primero. El contenido va en su renglón con 2 de sangría y la etiqueta de cierre en el suyo. Un renglón de más de `cols` caracteres se corta en cualquiera y sigue con la misma sangría. Un tramo `Tag` unido (`></div>`) se separa antes de cada `<` y después de cada `>`.

- [ ] **Paso 1: pruebas que fallan**, comparando el texto de cada renglón con `cols = 34`:
  - `an_attribute_per_row`: el HTML de `SKELETON_01` da `<div id="SKELETON_01"`, `     class="hostile"`, `     data-behavior="rebuild">`, `</div>`.
  - `content_has_its_own_row`: `<div id="GATE_01">???</div>` da `<div id="GATE_01">`, `  ???`, `</div>`; `???` es `Missing`.
  - `missing_inside_a_tag`: `<p id="SIGN_01" ???>` da `<p id="SIGN_01"`, `   ???>`.
  - `an_empty_element_has_no_empty_rows`: `<div></div>` da `<div>`, `</div>`.
  - `long_rows_are_cut`: con un `id` de 70 `ñ`, ningún renglón pasa de 34.
  - `nothing_is_lost`: en todos los casos anteriores y con la línea cortada en cada carácter, los renglones unidos sin espacios dan el original sin espacios.
- [ ] **Paso 2:** `cargo test -p codex_html layout`. Esperado: no compila.
- [ ] **Paso 3:** implementar y exportar.
- [ ] **Paso 4:** repetir el paso 2. Esperado: pasan.
- [ ] **Paso 5:** commit `Parte un elemento HTML en renglones con un atributo por renglón`.

### Task 2: geometría

**Archivos:** crear `crates/codex_hack/src/place.rs`.

**Produce**, con `bevy::math::Rect` en coordenadas de la interfaz:
- `screen_rect(center: Vec2, size: Vec2) -> Rect` (de mundo a interfaz).
- `AREA: Rect` = (0,0)–(960,369); `GAP: f32 = 6.`; `HUD: Rect` = (12,12)–(330,84).
- `free_spot(size: Vec2, anchor: Rect, taken: &[Rect]) -> Rect`: grilla de 4 px dentro de `AREA`; entre las posiciones que no tocan ningún `taken` inflado en `GAP`, la de menor `distancia al ancla + 0,25 × |diferencia de centros en x|`; si no hay ninguna, la esquina superior que menos tape.
- `name_spot(size: Vec2, object: Rect, taken: &[Rect]) -> Option<Rect>`: centrado arriba a 4 px; si choca, sube de a 20 px hasta 3 veces; se ajusta en x a `AREA`.
- `elbow(from: Rect, to: Rect) -> Vec<Rect>`: uno o dos tramos de 2 px, horizontal desde el centro de `from` y vertical hasta el borde de `to`.
- `dashes(segment: Rect) -> Vec<Rect>`: trozos de 4 px separados 4.

- [ ] **Paso 1: pruebas que fallan**
  - `world_becomes_screen`: centro (0, −96) y tamaño (20, 20) da (470,356)–(490,376).
  - `the_spot_covers_nothing`: tarjeta de 340×130 con cinco objetos de 60×60 en fila; el resultado está en `AREA` y no toca ningún `taken` inflado.
  - `the_spot_stays_inside_at_every_edge`: ancla en cada borde y esquina de `AREA`.
  - `without_room_it_takes_a_top_corner`: con `taken` cubriendo `AREA` menos la esquina derecha a medias, `min.y == 0` y es la esquina menos tapada.
  - `a_name_climbs_or_gives_up`: libre, sube una vez, y `None`.
  - `an_elbow_joins_both_ends`: alineados, un tramo; desalineados, dos que se tocan.
  - `dashes_stay_inside_the_segment`.
- [ ] **Paso 2:** `cargo test -p codex_hack place`. Esperado: no compila.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** repetir. Esperado: pasan.
- [ ] **Paso 5:** commit `Calcula dónde va cada cartel sin tapar objetos`.

### Task 3: la tarjeta reemplaza al panel

**Archivos:** crear `card.rs`; modificar `panel.rs`, `scanner.rs`, `theme.rs`, `lib.rs`, `testing.rs` y `crates/codex_game/src/main.rs` (pruebas).

**Usa:** `layout`, `free_spot`, `screen_rect`, `HUD`.

**Produce:** `Selection::position(&self) -> Option<(usize, usize)>` (lugar desde 1 y total); `theme::SELECTED`; `CardRoot`, `CardHtml`, `CardData`, `CardPosition`; `CardArea(pub Option<Rect>)`; `obstacles(..) -> Vec<Rect>` (jugador, objetos visibles, `HUD` y la barra de aguante si `!Stamina::is_full`).

Contenido: renglones de `layout(html, 34)`; sin `HtmlSource`, `id "…"` con `shown_id`; `material X`; `dureza N` y, con `ListenerScript`, `script ???`; `1 de 5`. HTML a 18 px si el renglón más largo tiene hasta 28 caracteres, si no a 16; el resto a 14. El tamaño sale de la cantidad de renglones y caracteres, y se fija en el `Node`. Se vuelve a ubicar solo si cambian el objeto, su contenido, la posición en la lista o el modo. El tamaño de un sprite es `custom_size`, si no el recorte del atlas, si no la imagen, por la escala.

- [ ] **Paso 1: pruebas que fallan** en `card.rs`: `the_card_shows_the_object_and_its_data`; `without_html_it_shows_the_id`; `an_element_without_id_says_so`; `a_script_shows_question_marks_never_the_code`; `the_position_follows_the_arrows` (`1 de 2`, `2 de 2`, y la tarjeta cambia de lugar); `the_card_leaves_the_player_and_objects_free`; `a_hidden_object_does_not_move_the_card`; `an_eighty_char_element_stays_above_the_console`; `closing_or_losing_the_object_hides_the_card`; `it_is_not_placed_again_without_changes`.
- [ ] **Paso 2:** `cargo test -p codex_hack card`. Esperado: no compila.
- [ ] **Paso 3:** implementar. En `panel.rs` quedan `Hint`, el texto de la pista, `discover_on_inspect` y `discover_rows`; se borran `Panel`, `TitleBar`, las filas y sus sistemas. Las pruebas de datos (`fields_*`, `html_row_*`, `event_row_*`, `script_row_*`, `an_empty_id_*`, `open_panel_follows_live_changes`, `reopening_*`) pasan a `card.rs` contra la tarjeta; las de la forma del panel viejo se borran. `listens_row_*` pasa a la tarea 4.
- [ ] **Paso 4:** en `codex_game`, `readout` suma también los `TextSpan`, para leer los renglones con color.
- [ ] **Paso 5:** `cargo test -p codex_hack` y `cargo test -p codex_game`. Esperado: pasan, salvo las que leen `light-btn` en `escucha`, que quedan para la tarea 4 y se anotan.
- [ ] **Paso 6:** commit `Muestra el objeto elegido en una tarjeta junto a él`.

### Task 4: escucha, evento y conexión

**Archivos:** crear `links.rs`; modificar `lib.rs` y pruebas de `codex_game`.

**Usa:** `CardArea`, `obstacles`, `free_spot`, `elbow`, `dashes`.

**Produce:** `fn responded(gate: Option<&GateState>, light: Option<&LightPanelState>) -> bool`; `Tag` (etiqueta) y `LinkPiece { solid: bool }` (tramo).

Con el mecanismo elegido (`Listens`): etiquetas `escucha id="…"` y, con `ListenEvent`, `click → abrir`, ubicadas después de la tarjeta, cada una con línea magenta punteada hasta el mecanismo. Si `responded` y hay un elemento creado con ese `id`, una línea menta continua entre los dos. Con ese control elegido, lo mismo solo si `responded`. Nada apunta a un objeto oculto.

- [ ] **Paso 1: pruebas que fallan:** `a_mechanism_shows_what_it_listens_for`; `without_a_listener_there_are_no_tags`; `right_and_wrong_ids_look_the_same_before_pressing` (mismos `Tag` y `LinkPiece` con `gate-btn` y `gatebtn`, elegido el mecanismo y elegido el control); `the_link_turns_solid_after_the_mechanism_answers`; `the_control_shows_the_link_after_the_answer`; `a_hidden_mechanism_has_no_tags`; `moving_the_selection_removes_old_pieces`; `closing_removes_everything`.
- [ ] **Paso 2:** `cargo test -p codex_hack links`. Esperado: no compila.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** `cargo test --workspace`. Esperado: pasa; las pruebas del juego pendientes de la tarea 3 leen `escucha id="light-btn"`.
- [ ] **Paso 5:** commit `Une cada mecanismo con lo que escucha`.

### Task 5: nombres

**Archivos:** modificar `links.rs` y `scanner.rs`.

**Usa:** `name_spot`; **produce:** `Selection::ranked(&self) -> &[Entity]`, `NameTag(Entity)`.

Cada objeto de la lista que no sea el elegido, en orden de cercanía, muestra `shown_id` a 14 px si `name_spot` encuentra lugar sin tocar tarjeta, etiquetas, nombres anteriores, objetos ni `HUD`. Si subió, lleva una línea hasta su objeto.

- [ ] **Paso 1: pruebas que fallan:** `every_reachable_object_but_the_selected_has_a_name`; `names_do_not_overlap` (cinco juntos); `a_name_without_room_is_not_shown`; `out_of_reach_and_hidden_objects_have_no_name`; `closing_removes_the_names`.
- [ ] **Paso 2:** `cargo test -p codex_hack name`. Esperado: fallan.
- [ ] **Paso 3:** implementar.
- [ ] **Paso 4:** repetir. Esperado: pasan.
- [ ] **Paso 5:** commit `Muestra el nombre de los objetos al alcance`.

### Task 6: contorno, revisión en el juego y documentos

**Archivos:** `scanner.rs` (contorno del elegido a `SELECTED`), `docs/03-systems/hacker-mode.md`, `CHANGELOG.md` y los que señale `doc-audit`.

- [ ] **Paso 1:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Esperado: sin avisos ni fallos.
- [ ] **Paso 2:** capturar a 960×540 y con `F11`: un objeto, cinco juntos, la compuerta antes y después de abrirse, y un objeto junto a un borde. Comparar con `hm-a-real-1`, `-3` y `hm-a-caso-dificil`, anotando cada diferencia con su motivo.
- [ ] **Paso 3:** documentar en presente y anotar en `[Sin publicar]`.
- [ ] **Paso 4:** commit `Documenta la tarjeta y las conexiones del Hacker Mode`. Mostrar las capturas a Horacio.
