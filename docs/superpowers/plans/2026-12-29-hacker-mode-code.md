# Hacker Mode, etapa 3: objetos hechos de código — plan de implementación

> **Para quien lo ejecute:** SUB-SKILL OBLIGATORIA: superpowers:subagent-driven-development o superpowers:executing-plans, tarea por tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** al abrir el modo, lo que el Scanner alcanza se dibuja con letras de su propio HTML sobre un fondo violeta con lluvia de caracteres.

**Arquitectura:** una función pura arma la imagen de cada objeto a partir de su dibujo y su texto; los sistemas la ponen como hijo del objeto y la quitan al cerrar. No se toca el sprite original.

**Tecnología:** Rust, Bevy 0.17.3, sin dependencias nuevas.

**Diseño:** [2026-12-29-hacker-mode-code-design.md](../specs/2026-12-29-hacker-mode-code-design.md) · **Decisión:** [D-203](../../07-audit/decision-log.md#d-203)

## Restricciones globales

- Rama `feat/hacker-mode-visual`. Sin dependencias nuevas. Todo en `crates/codex_hack`.
- No cambian costos, resultados, alcance, pausa, creación ni teclas. Con el modo cerrado nada cambia.
- Se convierte solo lo que el Scanner alcanza (`Selection::ranked`), con `Sprite` y sin `Hollow`. Nunca el jugador, lo oculto, lo no escaneado ni lo lejano.
- Celdas de 5×8; 7×10 si el objeto mide más de 200 px de alto. Demora al abrir: 0,3 s.
- Colores: borde y letras `95,220,145`; el elegido `148,255,218`; borde de 2 px.
- Capas: fondo de la sala −2 y −1, tinte −0,8, lluvia −0,7, materiales −0,5.
- Textos y comentarios en español; identificadores en inglés.

## Foco de revisión

1. **El jugador encima de un objeto** (comparten z = 1): el jugador se sigue viendo (tarea 2).
2. **Cerrar antes de los 0,3 s** y volver a abrir: no queda nada a medias ni duplicado (tarea 2).
3. **Objeto que cambia** con el modo abierto (cuadro de animación, compuerta que sube, HTML, daño): el dibujo lo sigue (tarea 2).
4. **Sprite sin imagen cargada** o de color liso: no hay pánico (tareas 1 y 2).
5. **Morir o reiniciar la sala** con el modo abierto: no quedan imágenes huérfanas ni el jugador con otra z (tarea 2).

## Archivos

| Archivo, en `crates/codex_hack/` | Responsabilidad | Tarea |
|---|---|---|
| `assets/glyphs-5x8.png`, `assets/glyphs-7x10.png` | Tiras de los caracteres 32 a 126 | 1 |
| `src/code.rs` | Del dibujo y el texto a la imagen. Puro | 1 |
| `src/code_view.rs` | Pone y quita las imágenes | 2 |
| `src/scanner.rs` | No dibuja su contorno sobre lo convertido | 3 |
| `src/backdrop.rs` | Tinte y lluvia | 4 |

---

### Task 1: la imagen de un objeto

**Archivos:** crear `src/code.rs` y las dos tiras; modificar `src/lib.rs`.

**Produce:**
- `struct Art { size: UVec2, pixels: Vec<[u8; 4]> }`
- `struct Glyphs { cell: UVec2, masks: Vec<u8> }` y `Glyphs::load(cell: UVec2) -> Glyphs` (PNG embebido)
- `fn sample(source: Option<&Image>, region: URect, size: UVec2, flip: BVec2, tint: Color) -> Art`: el dibujo en píxeles de pantalla, con `tint` multiplicado; sin `source`, color liso.
- `fn code_image(art: &Art, text: &str, glyphs: &Glyphs, selected: bool) -> Vec<u8>` (RGBA, del tamaño de `art`)

Fuera de la silueta (alfa ≤ 127) es transparente. A 2 px o menos de su borde, el color del borde. Claridad > 0,78 → sólido `225,255,240`; < 0,16 → sólido `0,8,4`. El resto: relleno = color × 0,22 y la letra con nivel `0,55 + 0,9 × claridad` (tope 1); el elegido, nivel 1. Las letras son las del texto ASCII imprimible, repetidas fila tras fila; texto vacío, celdas sin letra.

- [ ] **Paso 1:** generar las tiras con un guion de PIL fuera del repositorio (JetBrains Mono de `assets/fonts`, tamaños 8 y 11, centrado sobre la línea base a 2 px del borde de abajo, gris de 8 bits).
- [ ] **Paso 2: pruebas que fallan:** `outside_the_silhouette_is_transparent`; `the_silhouette_has_a_border`; `very_light_and_very_dark_stay_solid`; `the_rest_shows_letters_of_the_text`; `the_selected_one_is_mint`; `a_flat_color_needs_no_image`; `sample_takes_the_atlas_region_and_mirrors_it`; `an_empty_text_does_not_panic`; `each_strip_has_the_95_characters`.
- [ ] **Paso 3:** `cargo test -p codex_hack code::`. Esperado: no compila.
- [ ] **Paso 4:** implementar.
- [ ] **Paso 5:** repetir el paso 3. Esperado: pasan.
- [ ] **Paso 6:** commit `Arma la imagen de un objeto con las letras de su código`.

### Task 2: poner y quitar

**Archivos:** crear `src/code_view.rs`; modificar `src/lib.rs`.

**Usa:** `code.rs`, `Selection::ranked`, `Hollow`. **Produce:** `Coded` (marca en el objeto convertido), `CodeImage` (hijo con la imagen), `const REVEAL_SECS: f32 = 0.3`.

El hijo va a z +0,01, con `custom_size` igual al tamaño en pantalla dividido la escala, el mismo `Anchor` y muestreo `nearest`. Se rehace solo si cambian la imagen, el índice del atlas, el espejado, el color, el tamaño, el texto o si es el elegido. Texto: `HtmlSource`, si no el `id`. Con el modo abierto el jugador sube a z + 0,1 y al cerrar vuelve. Las imágenes viejas se liberan de `Assets<Image>`.

- [ ] **Paso 1: pruebas que fallan:** `nothing_changes_before_the_delay`; `reachable_objects_turn_into_code`; `never_the_player_hidden_unscanned_far_or_hollow`; `closing_removes_everything_at_once`; `closing_before_the_delay_leaves_nothing`; `it_is_built_again_when_the_frame_html_or_selection_changes`; `it_is_not_built_again_without_changes`; `a_created_element_appears_as_code`; `an_object_that_leaves_takes_its_image`; `the_player_is_drawn_over_code_and_returns`.
- [ ] **Paso 2:** `cargo test -p codex_hack code_view`. Esperado: no compila.
- [ ] **Paso 3:** implementar, en `PostUpdate`. Las pruebas avanzan el tiempo con `TimeUpdateStrategy::ManualDuration`.
- [ ] **Paso 4:** `cargo test --workspace`. Esperado: pasa.
- [ ] **Paso 5:** commit `Dibuja como código lo que el Scanner alcanza`.

### Task 3: el contorno del Scanner

**Archivos:** `src/scanner.rs`.

`Outlinable` suma `Without<Coded>`: el elegido conserva su contorno hasta que se convierte, y con el modo cerrado no cambia.

- [ ] **Paso 1: prueba que falla:** `a_coded_object_has_no_filled_outline` (lo tiene sin `Coded`, lo pierde al ponerlo y lo recupera al quitarlo).
- [ ] **Paso 2:** `cargo test -p codex_hack scanner`. Esperado: falla.
- [ ] **Paso 3:** implementar. **Paso 4:** repetir. Esperado: pasan.
- [ ] **Paso 5:** commit `Reemplaza el contorno del elegido por el borde de su silueta`.

### Task 4: fondo violeta y lluvia

**Archivos:** crear `src/backdrop.rs`; modificar `src/lib.rs`.

**Produce:** `Backdrop` (tinte, 960×540, `18,8,40` al 55 %, z −0,8) y `Drop` (caracteres, `95,220,145` al 12 %, z −0,7). 40 columnas de 8 caracteres de la tira de 7×10; posición y velocidad salen del número de columna, sin azar; al salir por abajo vuelven arriba. Se mueven con `Time`, también en pausa.

- [ ] **Paso 1: pruebas que fallan:** `only_with_the_mode_open`; `it_sits_behind_objects_and_materials`; `the_rain_moves_while_paused_and_stays_on_screen`; `reopening_does_not_duplicate_it`.
- [ ] **Paso 2:** `cargo test -p codex_hack backdrop`. Esperado: no compila.
- [ ] **Paso 3:** implementar. **Paso 4:** repetir. Esperado: pasan.
- [ ] **Paso 5:** commit `Oscurece el fondo a violeta con una lluvia de caracteres`.

### Task 5: revisión en el juego y documentos

**Archivos:** `docs/03-systems/hacker-mode.md`, `CHANGELOG.md` y los que señale `doc-audit`.

- [ ] **Paso 1:** `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Esperado: sin avisos ni fallos.
- [ ] **Paso 2:** capturar a 960×540 y con `F11` la sala, la zona del esqueleto y la sala a oscuras, con un guion temporal que no se commitea. Cada objeto tiene que reconocerse sin su nombre; si uno no, se muestra a Horacio antes de cerrar. Comparar con `hm-a-codigo-en-objeto` y `hm-a-real-1`, anotando cada diferencia.
- [ ] **Paso 3:** documentar en presente y anotar en `[Sin publicar]`.
- [ ] **Paso 4:** commit `Documenta los objetos hechos de código`. Mostrar las capturas a Horacio.
