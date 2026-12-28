# Feedback del código en tres niveles: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que cada resultado de aplicar código o pulsar un botón se vea con un ícono, lo comente NAVI y lo explique el Codex.

**Architecture:** El editor avisa el resultado con `Happened::CodeRun` en `codex_core`; el botón ya avisa con `ButtonWithoutEffect` y `ControlHandled`. Un módulo nuevo de `codex_hack` dibuja los íconos y desbloquea entradas escuchando esos avisos, y `codex_navi` decide sus frases por su cuenta.

**Tech Stack:** Rust 2024, Bevy 0.17.3.

**Spec:** [2026-12-28-code-feedback-design.md](../specs/2026-12-28-code-feedback-design.md)

## Global Constraints

- Rama `feat/code-feedback`, salida de `dev`. No se toca `codex_world`.
- **Antes de la tarea 1:** acordar con Arturo el cambio en `codex_core`.
- Sin dependencias nuevas y sin sonido.
- Textos y comentarios en español; identificadores en inglés.
- Las frases de NAVI se copian exactas de la spec. Ningún texto dice qué escribir para resolver un mecanismo (R-16).
- `apply_code` ya tiene 16 parámetros, el máximo de un sistema de Bevy: no se le agrega ninguno.
- Cada commit termina con `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`. En cada uno se agregan solo los archivos de la tarea; `docs/07-audit/universe-sketch.html` y `universe-brief.pdf` quedan afuera.
- Antes del PR: `cargo fmt --all -- --check`, `cargo check --workspace --locked` y `cargo test --workspace --locked`.

## Review Focus

1. Pulsar `E` muchas veces sobre el mismo botón equivocado: un solo ícono a la vez y una sola frase (tareas 2 y 4).
2. Fallar con el globo de NAVI ocupado: la frase sale al cerrarlo (tarea 4).
3. Corregir el error antes de que salga la frase: no sale (tarea 4).
4. `Ctrl+Enter` con la línea vacía: ni aviso, ni ícono, ni frase (tarea 1).
5. Morir con la frase de trabado en la fila: vuelve en el fallo siguiente (tarea 4).

## Archivos

| Archivo | Responsabilidad |
|---|---|
| `crates/codex_core/src/lib.rs` | `CodeResult` compartido y `Happened::CodeRun` |
| `crates/codex_hack/src/feedback.rs` (nuevo) | Dibujos, ícono del mundo, ícono del panel y entradas que se descubren |
| `crates/codex_hack/src/editor.rs` | Emite `CodeRun` |
| `crates/codex_hack/src/panel.rs` | Lugar del ícono en la fila `resultado:` |
| `crates/codex_navi/src/lines.rs` | Las ocho frases |
| `crates/codex_navi/src/script.rs`, `lib.rs` | Cuentas y reglas |
| `crates/codex_book/content/result-*.txt`, `src/content.rs` | Las cuatro entradas |

---

### Task 1: El aviso común

**Files:**
- Modify: `crates/codex_core/src/lib.rs`, `crates/codex_hack/src/{editor,button,panel,scan_command}.rs`, `crates/codex_navi/src/script.rs`
- Test: módulos `tests` de `editor.rs`

**Interfaces:**
- Produces: `codex_core::CodeResult { Applied, NoEffect, Unsupported, SyntaxError, Denied }` con `pub fn label(self) -> &'static str` y derives `Debug, Clone, Copy, PartialEq, Eq`; `codex_core::Happened::CodeRun(CodeResult)`: se aplicó una línea de HTML con ese resultado. Nunca lleva `NoEffect`.

- [ ] **Step 1: Escribir las pruebas que fallan** en `editor.rs`

```rust
#[test]
fn every_applied_line_reports_its_result_once() {
    for (line, result) in [
        ("<button>Luz", CodeResult::SyntaxError),
        ("<p>Hola</p>", CodeResult::Unsupported),
        ("<div data-material=\"wood\"></div>", CodeResult::Denied),
    ] {
        let mut app = app();
        watch_happened(&mut app);
        apply(&mut app, line);
        assert_eq!(told(&app), [Happened::CodeRun(result)], "{line}");
    }
}

#[test]
fn an_empty_line_and_a_command_report_nothing() {
    for line in ["", "   ", "/scna", "/scan"] {
        let mut app = app();
        watch_happened(&mut app);
        apply(&mut app, line);
        assert_eq!(told(&app), [], "{line:?}");
    }
}
```

- [ ] **Step 2: Actualizar las pruebas que ya existen.** `CodeRun` va **antes** que el aviso de creación, para que NAVI limpie la fila antes de recibir la línea del primer botón:
  - `creating_a_button_reports_it`: `[Happened::CodeRun(CodeResult::Applied), Happened::ButtonCreated]`
  - `a_div_without_material_reports_a_bare_div`: `[Happened::CodeRun(CodeResult::Applied), Happened::BareDivCreated]`
  - `a_div_with_material_reports_nothing` pasa a `a_div_with_material_reports_only_the_result`: `[Happened::CodeRun(CodeResult::Applied)]`
  - `a_denied_line_reports_nothing` pasa a `a_denied_line_reports_only_the_result`: `[Happened::CodeRun(CodeResult::Denied)]`

- [ ] **Step 3: Verificar que fallan.** Run: `cargo test --locked -p codex_hack editor`. Expected: no compila, falta `CodeRun`.

- [ ] **Step 4: Implementar.**
  - Mover `CodeResult` y `label()` de `editor.rs` a `codex_core`, como `pub`, e importarlo en los cuatro archivos de `codex_hack`.
  - Agregar la variante `CodeRun(CodeResult)` a `Happened`.
  - En `apply_code`, escribirla justo después de guardar `LastMessage`, antes del `let Some(new) = decision.element`.
  - En `Script::react`, agregar el brazo `Happened::CodeRun(_) => {}`; la tarea 4 lo completa.

- [ ] **Step 5: Verificar.** Run: `cargo test --workspace --locked`. Expected: PASS.

- [ ] **Step 6: Commit:** `El editor avisa el resultado de cada línea aplicada`

---

### Task 2: El ícono en el mundo

**Files:**
- Create: `crates/codex_hack/src/feedback.rs`
- Modify: `crates/codex_hack/src/lib.rs` (`mod feedback` y `feedback::FeedbackPlugin`)

**Interfaces:**
- Consumes: `CodeResult`, `Happened::ButtonWithoutEffect { button, id }`, `SpawnMaterial { center, size, origin, .. }`, `Created`, `button::{SUCCESS_COLOR, FAILURE_COLOR}`.
- Produces:
  - `pub(crate) const ICON_SIZE: f32 = 14.` (dibujo de 7×7, a 2 píxeles por celda)
  - `pub(crate) fn icon_color(result: CodeResult) -> Color`: `SUCCESS_COLOR` para `Applied`, `FAILURE_COLOR` para el resto
  - `#[derive(Resource)] pub(crate) struct ResultIcons` con `pub(crate) fn get(&self, result: CodeResult) -> Handle<Image>`
  - `#[derive(Component)] pub(crate) struct WorldIcon { pub result: CodeResult, .. }`

Dibujos (`#` blanco, `.` transparente; el color lo da el tinte):

```rust
const CHECK: [&str; 7] = [
    ".......", "......#", ".....#.", "#...#..", ".#.#...", "..#....", ".......",
];
const RING: [&str; 7] = [
    "..###..", ".#...#.", "#.....#", "#.....#", "#.....#", ".#...#.", "..###..",
];
const BANG: [&str; 7] = [
    "...#...", "...#...", "...#...", "...#...", ".......", "...#...", ".......",
];
const LOCK: [&str; 7] = [
    "..###..", ".#...#.", ".#...#.", "#######", "###.###", "###.###", "#######",
];
const CROSS: [&str; 7] = [
    "#.....#", ".#...#.", "..#.#..", "...#...", "..#.#..", ".#...#.", "#.....#",
];
```

- [ ] **Step 1: Escribir las pruebas que fallan** en `feedback.rs`. La app de prueba es la de `button.rs`: `MinimalPlugins`, pasos de 1/60 s, teclado, `Simulation` y `HackPlugin`. Hacen falta dos ayudas: `icons(&mut App) -> Vec<(CodeResult, Vec2)>` y `spawn_button(&mut App, Vec2) -> Entity`, que crea un `Created` de clase `Button` con `BUTTON_SIZE`.

```rust
#[test]
fn a_created_element_shows_a_check_above_it() {
    let mut app = app();
    spawn_button(&mut app, Vec2::new(40., 0.));
    app.update();
    app.update();
    let [(result, at)] = icons(&mut app)[..] else { panic!("un solo ícono") };
    assert_eq!(result, CodeResult::Applied);
    assert_eq!(at.x, 40.);
    assert!(at.y - ICON_SIZE / 2. > BUTTON_SIZE.y / 2.);
}

#[test]
fn a_poured_div_shows_a_check_but_pouring_by_hand_does_not() {
    // Un SpawnMaterial con origin Div da un `Applied`; con el otro origen de PourOrigin, ninguno.
}

#[test]
fn pressing_a_wrong_button_many_times_keeps_one_icon() {
    let mut app = app();
    let button = spawn_button(&mut app, Vec2::ZERO);
    for _ in 0..5 {
        app.world_mut().write_message(Happened::ButtonWithoutEffect {
            button,
            id: "lightbtn".into(),
        });
        app.update();
        app.update();
    }
    let shown = icons(&mut app);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].0, CodeResult::NoEffect);
}

#[test]
fn the_icon_leaves_after_a_second_even_with_the_world_paused() {
    let mut app = app();
    *app.world_mut().resource_mut::<Simulation>() = Simulation::Paused;
    spawn_button(&mut app, Vec2::ZERO);
    for _ in 0..50 { app.update(); }
    assert_eq!(icons(&mut app).len(), 1);
    for _ in 0..20 { app.update(); }
    assert!(icons(&mut app).is_empty());
}

#[test]
fn a_missing_button_shows_no_icon_and_does_not_panic() {
    // ButtonWithoutEffect con un Entity ya despawneado: icons() vacío.
}

#[test]
fn every_result_has_its_own_seven_by_seven_drawing() {
    // Las cinco constantes: 7 filas de 7 caracteres, solo '#' o '.', todas distintas entre sí.
}
```

- [ ] **Step 2: Verificar que fallan.** Run: `cargo test --locked -p codex_hack feedback`. Expected: no compila.

- [ ] **Step 3: Implementar `FeedbackPlugin`.**
  - `init_resource::<Assets<Image>>()`, como hace `PanelPlugin` con `Assets<Font>`, y registrar los mensajes que lee.
  - En `Startup`, crear una `Image` RGBA de 7×7 por resultado, con `ImageSampler::nearest()`, y guardarlas en `ResultIcons`.
  - `show_world_icons` (`Update`): fuentes `Added<Created>`, `SpawnMaterial` con `PourOrigin::Div` y `ButtonWithoutEffect`. Un ícono nuevo reemplaza al anterior: hay como mucho uno en el mundo. Si en el mismo fotograma hay una creación y un `NoEffect`, gana el `NoEffect`.
  - Posición: centro del objeto, `ICON_GAP = 8.` por encima de su borde superior, `z = 4.` (sobre el velo oscuro). Queda quieto aunque el objeto caiga.
  - `fade_world_icons` (`Update`): dura `ICON_SECS = 1.` con `Time`, que avanza aunque `Simulation` esté en pausa. Opaco la primera mitad; en la segunda baja a 0 y se quita.

- [ ] **Step 4: Verificar.** Run: `cargo test --workspace --locked`. Expected: PASS. Si una prueba vieja cuenta `Sprite` y ahora encuentra el ícono, se acota su consulta con `Without<WorldIcon>` o por tamaño, sin cambiar lo que comprueba.

- [ ] **Step 5: Commit:** `Ícono del resultado sobre lo creado y el botón sin efecto`

---

### Task 3: El ícono en el panel

**Files:**
- Modify: `crates/codex_hack/src/panel.rs`, `crates/codex_hack/src/feedback.rs`

**Interfaces:**
- Consumes: `ResultIcons`, `icon_color`, `ICON_SIZE`, `LastResult`.
- Produces: `#[derive(Component)] pub(crate) struct ResultIcon` en `panel.rs`.

- [ ] **Step 1: Escribir la prueba que falla** en `panel.rs`

```rust
#[test]
fn the_result_icon_follows_the_last_result() {
    let mut app = app();
    assert_eq!(result_icon(&mut app), None);
    for result in [
        CodeResult::Applied,
        CodeResult::NoEffect,
        CodeResult::SyntaxError,
        CodeResult::Denied,
        CodeResult::Unsupported,
    ] {
        app.world_mut().resource_mut::<LastResult>().0 = Some(result);
        app.update();
        let expected = app.world().resource::<ResultIcons>().get(result);
        assert_eq!(result_icon(&mut app), Some((expected, icon_color(result))));
    }
    app.world_mut().resource_mut::<LastResult>().0 = None;
    app.update();
    assert_eq!(result_icon(&mut app), None);
}
```

`result_icon(&mut App) -> Option<(Handle<Image>, Color)>` devuelve `None` si el nodo tiene `Display::None`. En `each_part_of_the_panel_has_its_own_section`, `up::<ResultText>` pasa de 1 a 2 niveles, porque el texto queda dentro de una fila.

- [ ] **Step 2: Verificar que falla.** Run: `cargo test --locked -p codex_hack panel`. Expected: no compila, falta `ResultIcon`.

- [ ] **Step 3: Implementar.** En `spawn_ui`, envolver `ResultText` en una fila (`column_gap: 6 px`, centrada en vertical) con un `ImageNode` marcado `ResultIcon` delante, de `ICON_SIZE` por lado y oculto al inicio. En `feedback.rs`, `show_panel_icon` corre con `resource_changed::<LastResult>` y pone imagen, color y `Display`. El texto `resultado: …` no cambia.

- [ ] **Step 4: Verificar.** Run: `cargo test --workspace --locked`. Expected: PASS.

- [ ] **Step 5: Commit:** `Ícono del resultado en el panel del Hacker Mode`

---

### Task 4: Las frases de NAVI

**Files:**
- Modify: `crates/codex_navi/src/lines.rs`, `crates/codex_navi/src/script.rs`, `crates/codex_navi/src/lib.rs`

**Interfaces:**
- Consumes: `Happened::CodeRun(CodeResult)`, `Happened::ButtonWithoutEffect`, `ControlHandled`.
- Produces: `pub enum Failure { Syntax, Denied, Unsupported, NoEffect }`, con `pub fn of(result: CodeResult) -> Option<Failure>` (`None` para `Applied`); `LineId::First(Failure)` y `LineId::Stuck(Failure)`; `Trigger::ControlAnswered`.

- [ ] **Step 1: Escribir las pruebas que fallan** en `script.rs`, con la ayuda `run(result) -> Trigger`

```rust
#[test]
fn the_third_failure_in_a_row_says_the_stuck_line_and_then_nothing() {
    for (result, failure) in [
        (CodeResult::SyntaxError, Failure::Syntax),
        (CodeResult::Denied, Failure::Denied),
        (CodeResult::Unsupported, Failure::Unsupported),
    ] {
        let mut script = Script::new(7);
        script.react(run(result));
        assert_eq!(said(&mut script), [LineId::First(failure)]);
        script.react(run(result));
        assert_eq!(said(&mut script), []);
        script.react(run(result));
        assert_eq!(said(&mut script), [LineId::Stuck(failure)]);
        script.react(run(result));
        assert_eq!(said(&mut script), []);
    }
}

#[test]
fn a_success_or_another_failure_restarts_the_writing_count() {
    for between in [CodeResult::Applied, CodeResult::Denied] {
        let mut script = Script::new(7);
        for result in [CodeResult::SyntaxError, CodeResult::SyntaxError, between,
                       CodeResult::SyntaxError, CodeResult::SyntaxError] {
            script.react(run(result));
        }
        assert!(!said(&mut script).contains(&LineId::Stuck(Failure::Syntax)));
        script.react(run(CodeResult::SyntaxError));
        assert_eq!(said(&mut script), [LineId::Stuck(Failure::Syntax)]);
    }
}

#[test]
fn three_silent_buttons_say_both_lines_even_if_creating_succeeds_between() {
    let mut script = Script::new(7);
    script.react(wrong(1, "lightbtn"));
    assert_eq!(said(&mut script), [LineId::First(Failure::NoEffect)]);
    for n in 2..=3 {
        script.react(run(CodeResult::Applied));
        script.react(run(CodeResult::SyntaxError));
        said(&mut script);
        script.react(wrong(n, "lightbtn"));
    }
    assert_eq!(said(&mut script), [LineId::Stuck(Failure::NoEffect)]);
}

#[test]
fn the_same_silent_button_counts_once() {
    let mut script = Script::new(7);
    for _ in 0..5 { script.react(wrong(1, "lightbtn")); }
    assert_eq!(said(&mut script), [LineId::First(Failure::NoEffect)]);
}

#[test]
fn an_answer_restarts_the_silent_count() {
    let mut script = Script::new(7);
    script.react(wrong(1, "a"));
    script.react(wrong(2, "b"));
    said(&mut script);
    script.react(Trigger::ControlAnswered);
    script.react(wrong(3, "c"));
    script.react(wrong(4, "d"));
    assert_eq!(said(&mut script), []);
    script.react(wrong(5, "e"));
    assert_eq!(said(&mut script), [LineId::Stuck(Failure::NoEffect)]);
}

#[test]
fn a_failure_waits_for_the_bubble_and_is_dropped_if_solved_first() {
    let mut script = Script::new(7);
    script.react(Trigger::Start);
    script.next_line();
    script.react(run(CodeResult::SyntaxError));
    script.react(wrong(1, "a"));
    script.react(run(CodeResult::Applied));
    script.screen_free();
    assert_eq!(said(&mut script), [LineId::First(Failure::NoEffect)]);
    script.react(run(CodeResult::SyntaxError));
    assert_eq!(said(&mut script), [LineId::First(Failure::Syntax)], "no se dio por dicha");
}

#[test]
fn an_answer_drops_the_waiting_silent_line() {
    let mut script = Script::new(7);
    script.react(wrong(1, "a"));
    script.react(Trigger::ControlAnswered);
    assert_eq!(said(&mut script), []);
}

#[test]
fn death_keeps_the_count_and_the_stuck_line_comes_back() {
    let mut script = Script::new(7);
    script.react(run(CodeResult::Denied));
    said(&mut script);
    script.react(run(CodeResult::Denied));
    script.react(run(CodeResult::Denied));
    script.drop_queue();
    script.react(run(CodeResult::Denied));
    assert_eq!(said(&mut script), [LineId::Stuck(Failure::Denied)]);
}

#[test]
fn forget_restarts_failures() {
    let mut script = Script::new(7);
    for _ in 0..3 { script.react(run(CodeResult::Denied)); }
    said(&mut script);
    script.forget();
    script.react(run(CodeResult::Denied));
    assert_eq!(said(&mut script), [LineId::First(Failure::Denied)]);
}
```

En `lib.rs`, dos pruebas con la app completa: `CodeRun(SyntaxError)` con el globo libre muestra una página que contiene `"Eso no llegó a ser código"`; y un `ButtonWithoutEffect` seguido de un `ControlHandled` de `light-btn`, los dos con el saludo en pantalla, no deja ninguna página después de `silence`.

- [ ] **Step 2: Actualizar tres pruebas** que fijaban el silencio de antes:
  - `light_ids_do_not_count` pasa a `light_ids_use_the_general_lines`: después de los dos botones, `[First(NoEffect)]`, sin ningún `Attempt`.
  - `nothing_before_marking_the_gate` pasa a `before_marking_the_gate_the_general_line_speaks`: el primer `wrong(1, "gatebtn")` da `[First(NoEffect)]`; después de marcar, el mismo botón da `[Attempt(1)]`.
  - `an_open_gate_ends_the_comments` pasa a `an_open_gate_ends_the_gate_comments`: con la compuerta abierta, `wrong(2, "gate")` da `[First(NoEffect)]`; después de `forget` y de volver a marcarla, `wrong(3, "gate")` da otra vez `[First(NoEffect)]`.

- [ ] **Step 3: Verificar que fallan.** Run: `cargo test --locked -p codex_navi`. Expected: no compila, falta `Failure`.

- [ ] **Step 4: Escribir las frases** en `LineId::text`

```rust
Self::First(Failure::Syntax) => "Eso no llegó a ser código. Algo quedó a medio escribir.",
Self::Stuck(Failure::Syntax) => {
    "Miralo de a pares: lo que se abre, se cierra. Las comillas también."
}
Self::First(Failure::Denied) => "Está bien escrito. Lo que falta es con qué hacerlo.",
Self::Stuck(Failure::Denied) => {
    "Las palabras no alcanzan. Fijate qué te queda y qué llevás encima."
}
Self::First(Failure::Unsupported) => {
    "Eso puede existir, pero acá todavía no lo entienden."
}
Self::Stuck(Failure::Unsupported) => {
    "Probá con algo que este lugar ya conozca. El Codex tiene anotado qué se puede."
}
Self::First(Failure::NoEffect) => "El botón está. Pero nadie contestó.",
Self::Stuck(Failure::NoEffect) => {
    "Los mecanismos contestan a un nombre exacto. Mirá las cosas por dentro."
}
```

- [ ] **Step 5: Implementar las reglas** en `Script`.
  - `const STUCK_AT: u8 = 3`.
  - Escritura: guardar la clase del último fallo y cuántos van seguidos. `Applied` la borra y saca de la fila `First` y `Stuck` de las tres clases de escritura.
  - `NoEffect`: un conjunto de botones ya contados, aparte del `tried` de la compuerta, y una cuenta. `ControlAnswered` pone la cuenta en cero, conserva el conjunto y saca de la fila las dos líneas de `NoEffect`.
  - Cada fallo hace `push(First)` y, con la cuenta en `STUCK_AT` o más, también `push(Stuck)`. `push` ya evita repetir. Ninguna entra en `of_the_moment`: esperan su turno.
  - En `wrong_button`, si no es un intento con la compuerta (sin marcar, ya abierta o id con `light`), va a la cuenta general en vez de volver sin hacer nada.
  - En `listen` (`lib.rs`), cualquier `ControlHandled` dispara `ControlAnswered`, además del `GateOpened` que ya existe para la compuerta.

- [ ] **Step 6: Verificar.** Run: `cargo test --workspace --locked`. Expected: PASS.

- [ ] **Step 7: Commit:** `NAVI comenta los fallos la primera vez y al trabarse`

---

### Task 5: Las entradas del Codex

**Files:**
- Create: `crates/codex_book/content/result-{syntax-error,denied,unsupported,no-effect}.txt`
- Modify: `crates/codex_book/src/content.rs`, `crates/codex_book/content/skill-write-code.txt`, `crates/codex_hack/src/feedback.rs`
- Test: `feedback.rs`, `content.rs`, `crates/codex_game/src/main.rs`

**Interfaces:**
- Consumes: `Happened::CodeRun`, `Happened::ButtonWithoutEffect`, `Discovered::new`.
- Produces: ids `result.syntax-error`, `result.denied`, `result.unsupported` y `result.no-effect`.

- [ ] **Step 1: Escribir las pruebas que fallan.**
  - `content.rs`: `ALL_IDS` y `SOURCES` pasan de 13 a 17, con los cuatro ids al final, en el orden de arriba.
  - `feedback.rs`, con `crate::seen`: cada resultado fallido descubre su id; `Applied` no descubre ninguno `result.*`.

```rust
#[test]
fn each_failure_discovers_its_entry() {
    for (happened, ids) in [
        (Happened::CodeRun(CodeResult::SyntaxError), vec!["result.syntax-error"]),
        (Happened::CodeRun(CodeResult::Denied), vec!["result.denied"]),
        (Happened::CodeRun(CodeResult::Unsupported), vec!["result.unsupported"]),
        (Happened::CodeRun(CodeResult::Applied), vec![]),
        (Happened::ButtonWithoutEffect { button: Entity::PLACEHOLDER, id: "x".into() },
         vec!["result.no-effect"]),
    ] {
        let mut app = app();
        crate::seen::watch(&mut app);
        app.world_mut().write_message(happened);
        app.update();
        app.update();
        assert_eq!(crate::seen::ids(&app), ids);
    }
}
```

  - `main.rs`, junto a `the_wrong_id_gives_no_effect_and_the_light_stays_off`: `a_wrong_id_teaches_no_effect_in_the_codex` hace `write_and_apply(&mut app, WRONG_ID)`, `press_e` y comprueba `app.world().resource::<codex_book::Codex>().is_unlocked("result.no-effect")`.

- [ ] **Step 2: Verificar que fallan.** Run: `cargo test --workspace --locked`. Expected: FAIL en las tres.

- [ ] **Step 3: Escribir las entradas.** Todas con `kind: concept` y `lang: world`.

`result-syntax-error.txt`

```text
id: result.syntax-error
kind: concept
lang: world
title: SyntaxError: no se pudo leer

## Qué es
El código está mal escrito y no se puede leer. No se ejecuta nada.

## En el juego
No cuesta Energy ni material. La línea se conserva para que la corrijas.

## Errores frecuentes
Dejar una etiqueta sin cerrar, olvidar una comilla o cortar la etiqueta por la mitad.

## Relacionado
Elemento y etiqueta, Escribir código.
```

`result-denied.txt`

```text
id: result.denied
kind: concept
lang: world
title: Denied: no alcanza

## Qué es
El código está bien escrito, pero falta algo para poder hacerlo.

## En el juego
Falta Energy, o el material que pide el elemento. No se cobra nada. La madera y la piedra salen del inventario; el agua y la arena, del recipiente que llevás en la mano.

## Relacionado
Atributo data-*, Escribir código.
```

`result-unsupported.txt`

```text
id: result.unsupported
kind: concept
lang: world
title: Unsupported: no se entiende

## Qué es
El código se pudo leer, pero pide algo que el Hacker Mode todavía no acepta. Puede ser HTML válido.

## En el juego
Se acepta un elemento por vez: button o div. Los atributos son id, class, type y data-*. En data-material, los materiales son water, sand, wood y stone.

## Errores frecuentes
Escribir texto fuera de una etiqueta, o un elemento dentro de otro.

## Relacionado
Elemento y etiqueta, Atributo.
```

`result-no-effect.txt`

```text
id: result.no-effect
kind: concept
lang: world
title: NoEffect: nadie respondió

## Qué es
El botón existe y se pulsó, pero ningún objeto estaba esperando su id.

## En el juego
Un objeto que espera un botón lo dice en su fila escucha: del Hacker Mode. El id tiene que ser exactamente el mismo.

## Errores frecuentes
Cambiar una letra, una mayúscula o un guion. También, dejar el botón sin id.

## Relacionado
Atributo id, Mecanismos que esperan.
```

En `skill-write-code.txt`, `Relacionado` queda: `Hacker Mode, Botón, Contenedor (div), SyntaxError, Denied, Unsupported, NoEffect.`

- [ ] **Step 4: Implementar `discover_failures`** en `feedback.rs`: lee `Happened` y escribe `Discovered`. El Codex ya ignora lo que está desbloqueado.

- [ ] **Step 5: Verificar.** Run: `cargo test --workspace --locked`. Expected: PASS.

- [ ] **Step 6: Commit:** `El Codex explica cada resultado que falla`

---

### Task 6: Prueba en la sala y documentación

**Files:**
- Modify: `docs/07-audit/decision-log.md`, `docs/07-audit/open-questions.md`, `docs/06-production/slice-plan.md`, `docs/06-production/vertical-slice-spec.md`, `docs/02-pedagogy/codex.md`, `CHANGELOG.md`

- [ ] **Step 1: Controles.** Correr los tres comandos de Global Constraints. Expected: sin diferencias, sin errores y todas las pruebas en PASS.

- [ ] **Step 2: Recorrido en la sala.** Run: `cargo run --locked -p codex_game`. Hacer cada fila de la tabla «Cómo se prueba» de la spec. Mirar además que los íconos se distingan sin color, que no los tape el panel y que los títulos nuevos entren en la lista del Codex.

- [ ] **Step 3: Documentos**, en presente y sin historia:
  - `decision-log`: decisión nueva. Hacer `git fetch upstream` y mirar el último número de `upstream/dev` antes de elegirlo.
  - `open-questions`, Q-205: nota de que ya hay frases automáticas y gratis al tercer fallo; la pregunta sigue abierta.
  - `slice-plan`, B-FB: sigue Parcial; falta el sonido (Q-146).
  - `vertical-slice-spec`: las ocho frases en «Diálogos de NAVI» y el ícono en «Interfaz en pantalla».
  - `codex.md`: las cuatro entradas en la nota de lo implementado.
  - `CHANGELOG`, `[Sin publicar]`: Añadido, los tres niveles; Cambiado, NAVI también comenta los botones sin efecto fuera de la compuerta.

- [ ] **Step 4: Auditoría.** Usar la skill `doc-audit` y corregir lo que encuentre.

- [ ] **Step 5: Commit:** `Documenta el feedback del código en tres niveles`

La versión sube a `0.27.0` recién cuando se acepte el PR a `dev`. Subir la rama y abrir el PR los decide Horacio.
