# Elementos múltiples y `div` sin material — Plan de implementación

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado. Vigente: [D-139](../../07-audit/decision-log.md#d-139), [D-145](../../07-audit/decision-log.md#d-145).

> **Para agentes:** SUB-HABILIDAD REQUERIDA: usar superpowers:subagent-driven-development o superpowers:executing-plans para implementar este plan tarea por tarea. Los pasos usan casillas (`- [ ]`).

**Objetivo:** que el jugador cree tantos botones y `div` sin material como quiera (sin reemplazar), con apilado y pulsación del botón más cercano.

**Arquitectura:** `codex_html` admite `div`. En `codex_hack` un componente `Created { kind: Kind }` reemplaza a `CreatedButton`; una tabla `Kind` (botón, `div`) da tamaño, color, costo y si se puede pulsar. `decide` ya no conoce "el botón existente": cada creación es nueva. La colocación apoya el elemento en sólidos y en otros elementos creados.

**Tecnologías:** Rust 1.93, Bevy 0.17.3, `html5ever` (ya en `codex_html`).

**Spec:** [2026-12-18-multi-element-design.md](../specs/2026-12-18-multi-element-design.md) · Decisión [D-139](../../07-audit/decision-log.md#d-139) (modifica [D-138](../../07-audit/decision-log.md#d-138)). Parte de la rama `feat/s3-button-editor`; trabajar en `feat/s3-multi-elements`.

## Restricciones globales

- Documentos en español; identificadores técnicos en inglés. Mensajes al jugador en español.
- Commits con el pie exacto: `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. Sin push.
- `cargo test --workspace --locked` verde al final de cada tarea. No tocar `cargo fmt` fuera de lo propio (hay deuda en `codex_hack/lib.rs`, `scanner.rs`, `codex_world/lib.rs`).
- Una línea = un elemento (más de uno sigue siendo «Solo se puede crear un elemento por vez.»).
- Orden validar → cobrar → crear. Errores, `Denied` y línea vacía no cobran.
- Costos: botón `APPLY_COST` = 1 siempre (ya no hay reemplazo gratis); `div` 0.
- El jugador **no** se apoya en lo creado ni choca con ello: nada creado lleva `Solid` ni `Collider`.
- Valores provisionales: `div` 48×48 px; botón 40×20 (`BUTTON_SIZE`); distancia 48 px (`BUTTON_DISTANCE`); `PRESS_RADIUS` 80.
- `ControlPressed`/`ControlHandled` no cambian (contrato de `codex_core`).

## Enfoque de la revisión

Entradas que la spec implica y que ningún test de tarea cubre solo:
- Muchos elementos creados en el mismo punto (apilado repetido): sin pánico y sin que el apilado entre en un bucle infinito.
- Un `div` o botón creado con otros ya apilados más arriba que los pies del jugador (la pila crece hacia arriba).
- `E` cerca de un botón y de un `div`: solo el botón responde; `E` cerca de dos botones: solo el más cercano, una sola `ControlPressed`.
- Dos botones con el mismo `id`: ambos pueden pulsarse; el que parpadea es el más cercano.
- `<div>` sin `id` (id vacío) se ve `(sin id)` en panel y pista; no es pulsable.

---

### Tarea 1: `codex_html` admite `div`

**Archivos:** Modificar `crates/codex_html/src/lib.rs` (constante `ALLOWED_TAGS`, pista de autocierre, pruebas).

**Interfaces:**
- Produce: `parse(&str) -> Result<Vec<Element>, CodeError>` acepta `div` además de `button`, con los mismos atributos (`id`, `class`, `type`, `data-*`). `Element.tag` es `"div"` o `"button"`.

- [ ] **Paso 1: pruebas que fallan.** En `mod tests`: `div_is_accepted` (`<div id="a"></div>` → un elemento con `tag == "div"`, `attr("id") == Some("a")`, `text == ""`); `div_with_text_and_data_attrs` (`<div data-x="1">hola</div>` → texto `"hola"`); `div_nested_elements_are_unsupported` (`<div><b>x</b></div>` → `Unsupported`; también `<div><div></div></div>`); `unclosed_div_is_a_syntax_error` (`<div>x` → `SyntaxError`); `self_closing_div_has_its_own_hint` (`<div/>` → `SyntaxError` con mensaje que contiene `</div>`); `button_hint_unchanged` (`<button/>` sigue conteniendo `</button>`).
- [ ] **Paso 2: verificar que fallan.** `cargo test -p codex_html --locked` → fallan las nuevas (hoy `div` da `Unsupported`).
- [ ] **Paso 3: implementar.** `ALLOWED_TAGS = ["button", "div"]`. La pista de `<x/>` pasa a depender de la etiqueta: `fn self_closing_hint(tag: &str) -> String` («los botones se cierran con </button>, no con />» para `button`; «los div se cierran con </div>, no con />» para `div`), y `self_closing_button: Cell<bool>` pasa a guardar la etiqueta (`Cell<Option<&'static str>>`). Actualizar el texto del módulo y de la documentación de `parse` («solo `button`» → «`button` y `div`»). El mensaje de `Unsupported` para etiquetas no habilitadas no cambia salvo que menciona las habilitadas, si lo hace.
- [ ] **Paso 4: verificar.** `cargo test -p codex_html --locked` → todo verde (14 anteriores + 6 nuevas; ninguna anterior debe cambiar de resultado salvo las que usan `div` como ejemplo de «no habilitado»: cambiarlas a `<p></p>` y anotar el motivo en el commit).
- [ ] **Paso 5: commit.** `git add crates/codex_html && git commit -m "Aceptar el div en codex_html"` con el pie.

---

### Tarea 2: elementos creados múltiples, tabla `Kind` y apilado

**Archivos:** Modificar `crates/codex_hack/src/editor.rs` (casi todo), `crates/codex_hack/src/button.rs` (solo lo que usa `CreatedButton`: ver Tarea 3; aquí basta con que compile). Pruebas en `editor.rs`.

**Interfaces:**
- Consume: `parse` y `Element { tag, attrs, text }` (Tarea 1).
- Produce (todo `pub(crate)`):
  - `enum Kind { Button, Div }` con `fn from_tag(&str) -> Option<Kind>`, `fn size(self) -> Vec2` (botón `BUTTON_SIZE`, div `DIV_SIZE`), `fn color(self) -> Color` (botón `BUTTON_COLOR`, div `DIV_COLOR`), `fn cost(self) -> u32` (botón `APPLY_COST`, div `0`), `fn pressable(self) -> bool` (solo botón), `fn tag(self) -> &'static str`.
  - `const DIV_SIZE: Vec2 = Vec2::new(48., 48.)`, `const DIV_COLOR: Color = Color::srgba_u8(60, 200, 140, 70)`.
  - `#[derive(Component)] struct Created { pub kind: Kind }` (reemplaza `CreatedButton`; borrar `CreatedButton`).
  - `struct NewElement { pub kind: Kind, pub id: String, pub text: String }` (reemplaza `NewButton`; el `#[allow(dead_code)]` de `text` se mantiene).
  - `Decision { result: Option<CodeResult>, element: Option<NewElement>, cost: u32, message: Option<String> }` (campo `button` → `element`).
  - `fn decide(source: &str, energy: u32) -> Decision` (sin `has_button`).
  - `fn stack_base(feet: f32, x: f32, half_width: f32, solids: &[(Vec2, Vec2)], created: &[(Vec2, Vec2)]) -> f32` y `fn element_position(player_x: f32, feet: f32, facing: f32, size: Vec2, solids: &[(Vec2, Vec2)], created: &[(Vec2, Vec2)]) -> Vec2` (reemplazan `drop_base` y `button_position`). Los pares son (centro, mitad de la caja).

- [ ] **Paso 1: pruebas puras que fallan.** Reemplazar las pruebas de `decide` que usan `has_button`:
  - `decide_button_costs_one_every_time`: `decide(SPEC_EXAMPLE, 10)` → `Applied`, costo 1, `element.kind == Kind::Button`, id `"light-btn"`, texto `"Luz"`; la misma llamada repetida cobra 1 otra vez (no hay estado).
  - `decide_div_is_free`: `decide("<div></div>", 10)` → `Applied`, costo 0, `Kind::Div`; con `energy = 0` también `Applied` costo 0.
  - `decide_button_without_energy_is_denied`: `decide(SPEC_EXAMPLE, 0)` → `Denied`, costo 0, sin elemento.
  - Mantener (adaptando la firma) `decide_errors_never_charge` (con `<p></p>` como `Unsupported` en vez de `div`, y `<button id="a"` como `SyntaxError`), `decide_blank_is_a_no_op`, `decide_two_elements_is_unsupported`, `decide_does_not_panic_with_odd_input`. Borrar `decide_replacing_is_free` y la mitad `has_button = true` de `decide_without_energy_is_denied` (ya no existen).
  - `kind_table_matches_the_design`: tamaños, costos y `pressable` de cada `Kind`.
  - `stack_base_rests_on_floor_when_nothing_below` (sin sólidos ni creados → `feet`), `stack_base_rests_on_a_created_element` (un par creado con base en `feet` y mitad 24 en la misma `x` → su cara superior), `stack_base_stacks_repeatedly` (tres creados contiguos en la misma `x`, uno sobre otro → cara superior del tercero), `stack_base_ignores_created_elements_off_to_the_side`, `stack_base_ignores_a_created_element_floating_above_the_base` (base del creado por encima de la base actual → no cuenta), `stack_base_with_many_created_terminates` (200 elementos en el mismo punto, sin pánico y en un tiempo razonable; el bucle de apilado avanza como máximo `created.len()` veces).
- [ ] **Paso 2: verificar que fallan.** `cargo test -p codex_hack --locked editor::` → no compila o falla (símbolos inexistentes).
- [ ] **Paso 3: implementar.** `decide` valida igual que hoy; el elemento admitido es el de `Kind::from_tag(&element.tag)`; si la etiqueta no es un `Kind` conocido (no ocurre con `codex_html` actual) devuelve `Unsupported`. El costo sale de `kind.cost()`; `Denied` con el mensaje existente para botón («No alcanza la Energy para crear el botón.») solo si `energy < cost`. `stack_base`: primero la base de los sólidos como hoy (cara superior más alta que no pase de `feet + 0.001`, solapando el ancho `half_width`); después, repetir hasta que no cambie y como máximo `created.len()` veces: tomar el elemento creado cuyo ancho solape, cuya base (`center.y - half.y`) esté a `≤ base + 0.001` y cuya cara superior esté estrictamente por encima de `base`, y subir `base` a esa cara. `element_position` coloca `x = player_x ± BUTTON_DISTANCE` y `y = stack_base(...) + size.y / 2`.
- [ ] **Paso 4: sistema.** `apply_code` ya no tiene la consulta `buttons` ni el ramal de reemplazo: consulta `created: Query<(&Transform, &Created), Without<Player>>` y arma los pares con la mitad de `kind.size()`; siempre `spawn`. Spawna `Created { kind }`, `Inspectable { id, material: "Interfaz", hardness: 0 }` (el `div`: `material: "Estructura"`, `hardness: 0`), `Sprite::from_color(kind.color(), kind.size())`, `Transform` en `BUTTON_Z`. Actualizar los comentarios del módulo y de `apply_code` («crea o reemplaza el único botón» → «crea un elemento nuevo»; «La línea no se vacía…» se mantiene). `APPLY_COST` queda y su comentario pasa a «Costo de crear un botón».
- [ ] **Paso 5: pruebas de sistema que fallan y pasan** (usar el helper de pruebas que ya existe en `editor::tests`): `two_applies_make_two_buttons_and_charge_twice` (energy 10 → 8, dos entidades `Created`); `an_old_button_stays_when_a_new_one_is_made`; `div_is_created_free_and_without_solid` (un `Created { kind: Div }`, sin `Solid` ni `Collider`, Energy intacta); `second_div_stacks_on_the_first` (dos `div` seguidos con el jugador quieto: la `y` del segundo = `y` del primero + 48); `button_stacks_on_a_div`; `player_does_not_stand_on_created` (ningún `Created` tiene `Solid`/`Collider`). Reescribir `replacing_*`, `correcting_*` y cualquier prueba antigua que supusiera un único botón: borrarlas si ya no tienen sentido y dejar en el mensaje del commit cuáles.
- [ ] **Paso 6: verificar.** `cargo test -p codex_hack --locked editor::` verde; si `button.rs` aún no compila, aplicar el cambio mínimo de la Tarea 3, paso 3, y dejar sus pruebas para la Tarea 3.
- [ ] **Paso 7: commit.** `git commit -m "Crear elementos nuevos sin reemplazar y apilarlos"` con el pie.

---

### Tarea 3: pulsar el botón más cercano

**Archivos:** Modificar `crates/codex_hack/src/button.rs`; pruebas en el mismo archivo.

**Interfaces:**
- Consume: `Created`, `Kind::pressable`, `shown_id` (Tarea 2).
- Produce: `fn nearest_pressable(player: Vec2, candidates: &[(Entity, Vec2)]) -> Option<Entity>` (función pura: el más cercano dentro de `PRESS_RADIUS`; empate → menor `Entity`); `PendingPress` guarda además el `Entity` del botón pulsado.

- [ ] **Paso 1: pruebas que fallan.** `nearest_pressable_picks_the_closest`, `nearest_pressable_ignores_out_of_range`, `nearest_pressable_ties_pick_the_lowest_entity`, `nearest_pressable_empty_is_none`; de sistema: `e_near_a_div_does_nothing` (un solo `div` a 10 px, `E` → ningún `ControlPressed`), `e_picks_the_closest_of_two_buttons` (dos botones con `id` distintos a 30 y 60 px → un solo `ControlPressed` con el `id` del primero), `only_the_pressed_button_flashes` (dos botones, uno responde `ControlHandled` → solo ese cambia de color), `no_effect_flashes_the_pressed_button_not_another`, `same_id_buttons_both_work` (dos con el mismo `id`: se pulsa el más cercano).
- [ ] **Paso 2: verificar que fallan.** `cargo test -p codex_hack --locked button::`.
- [ ] **Paso 3: implementar.** `press_button` consulta `Query<(Entity, &Transform, &Inspectable, &Created)>`, filtra `kind.pressable()`, usa `nearest_pressable` y guarda el `Entity` en `PendingPress`. `resolve_press` y el parpadeo usan ese `Entity` (`Query<&mut Sprite, With<Created>>` + `get_mut`), no `single()`. El parpadeo vuelve al `kind.color()` del elemento (hoy vuelve a `BUTTON_COLOR`). El aviso `NoEffect` usa `shown_id`. Lo demás (`PRESS_RESOLVE_FRAMES`, `collect_handled`, `Notice`) no cambia.
- [ ] **Paso 4: verificar.** `cargo test -p codex_hack --locked` → verde.
- [ ] **Paso 5: commit.** `git commit -m "Pulsar el boton mas cercano cuando hay varios"` con el pie.

---

### Tarea 4: integración, documentos y cierre

**Archivos:** Modificar `crates/codex_game/src/main.rs` (pruebas de integración), `docs/07-audit/decision-log.md` (nota en [D-138](../../07-audit/decision-log.md#d-138)), `docs/06-production/vertical-slice-spec.md` (fila de controles), `docs/06-production/prototype-roadmap.md`, `CHANGELOG.md`.

- [ ] **Paso 1: pruebas de integración que fallan** (plugins reales, estilo de las 3 existentes): `the_wrong_id_costs_one_and_the_old_button_stays` (escribir `lightbtn`, aplicar → Energy 9; `E` → `NoEffect`; escribir `light-btn`, aplicar → Energy 8 y dos `Created`; con el jugador cerca solo del nuevo, `E` enciende la luz); `a_div_costs_nothing_and_can_be_walked_through` (aplicar `<div></div>`: Energy intacta; el jugador puede ocupar su posición sin que se mueva); reescribir `correcting_the_id_replaces_the_button_for_free_and_lights_the_room` en esa primera (borrar la antigua) y adaptar `the_right_id_first_try_lights_the_room` si cuenta entidades `Created`.
- [ ] **Paso 2: verificar rojo.** `cargo test -p codex_game --locked`.
- [ ] **Paso 3: arreglar lo que falte** (solo el helper de pruebas si hace falta; no tocar producción en esta tarea salvo un hallazgo real, registrado en el reporte).
- [ ] **Paso 4: documentos.** [D-138](../../07-audit/decision-log.md#d-138): agregar al final de su entrada «Nota: la regla de un único botón con reemplazo gratis fue sustituida por [D-139](../../07-audit/decision-log.md#d-139).» `vertical-slice-spec.md`: en la tabla de controles, la fila «Abrir editor… | Enter» gana la nota de que el editor se aplica con `Ctrl+Enter` y crea un elemento nuevo cada vez ([D-138](../../07-audit/decision-log.md#d-138), [D-139](../../07-audit/decision-log.md#d-139)). `prototype-roadmap.md`: «Avance de S3» pasa a mencionar la tercera pieza (varios elementos y `div` sin material); queda pendiente `data-material`. `CHANGELOG.md`, `[Sin publicar]`: bajo *Cambiado*, que ya no se reemplaza el botón ([D-139](../../07-audit/decision-log.md#d-139)); bajo *Agregado*, `div` sin material, apilado, `E` al más cercano, Q-123 y [D-139](../../07-audit/decision-log.md#d-139). Corregir si algún párrafo anterior de `[Sin publicar]` sigue diciendo «único botón» o «reemplazar sin cobrar».
- [ ] **Paso 5: suite completa.** `cargo test --workspace --locked` y `cargo clippy --workspace --all-targets --locked` sin advertencias nuevas.
- [ ] **Paso 6: commit.** `git commit -m "Pruebas de integracion y documentos de los elementos multiples"` con el pie.

---

## Autorrevisión del plan

- **Cobertura de la spec:** creación múltiple y costo (T2), `div` sin material (T1, T2), atravesable (T2: sin `Solid`), apilado (T2), `E` al más cercano (T3), Energy 8 al equivocarse (T4), D-139/Q-123 (ya registrados), documentos (T4).
- **Consistencia de tipos:** `Kind`, `Created`, `NewElement`, `decide(&str, u32)`, `stack_base`, `element_position`, `nearest_pressable` se definen una vez y se usan igual en T3 y T4.
- **Proporción:** las pruebas están nombradas con sus aserciones clave y los cuerpos los escribe el implementador.
