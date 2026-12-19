# Scanner: selección por cercanía y contorno Implementation Plan

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado. Vigente: [D-137](../../07-audit/decision-log.md#d-137). Superado por: [D-141](../../07-audit/decision-log.md#d-141) (se abre sin objeto), [D-142](../../07-audit/decision-log.md#d-142) y [D-144](../../07-audit/decision-log.md#d-144) (↓/↑ cambian de objeto).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que el Hacker Mode inspeccione el objeto más cercano al jugador (dentro de un radio), lo muestre con un contorno menta, permita cambiar con `←`/`→` y no se abra si no hay nada cerca.

**Architecture:** Todo en `codex_hack`. Un módulo nuevo `scanner.rs` con tres piezas: funciones puras de orden y vuelta, un sistema que mueve la marca `Inspected` (`scan` con el modo cerrado, `cycle` con el abierto) y un sistema que dibuja el contorno como sprite hijo. `lib.rs` y `panel.rs` se ajustan en dos puntos (cerrar `Tab` sin objeto y la pista). `codex_core` y el código de `codex_world` no cambian.

**Tech Stack:** Bevy 0.17.3 (`bevy_sprite_render`, `bevy_ui`). Sin dependencias nuevas de terceros.

**Spec:** [scanner-selection-design](../specs/2026-12-18-scanner-selection-design.md). Continúa [el estilo terminal](2026-12-17-hack-terminal-style.md).

## Global Constraints

- `SCAN_RADIUS = 280.` px de mundo, valor provisional (spec, "Llamadas que hice yo").
- Contorno de `3.` px en pantalla, color menta del panel (`BORDER`, `Color::srgb_u8(60, 200, 140)`).
- Empate de distancia: gana el `id` menor. Las flechas dan la vuelta al llegar al final.
- `Tab` solo abre y `Esc` solo cierra; con el panel abierto `Tab` es una tecla más ([D-134](../../07-audit/decision-log.md#d-134)).
- Texto de la pista sin objeto: `nada que inspeccionar aquí`.
- No tocar `codex_core` ni el código de `codex_world`. Documentos en español, identificadores en inglés.
- `cargo test --workspace --locked` en verde antes de cada commit.

## Review Focus

- **Sin jugador en la escena** (las pruebas de `codex_hack` no lo crean): `scan` no toca ninguna marca. Prueba en Task 1.
- **Un solo objeto en el radio:** las flechas no cambian nada y no fallan. Prueba en Task 1.
- **Ambas flechas en el mismo fotograma:** efecto neto cero. Prueba en Task 1.
- **El objeto marcado desaparece** (se destruye): al siguiente fotograma `scan` marca otro o ninguno, sin pánico. Prueba en Task 1.
- **El sprite aún no tiene tamaño** (imagen sin cargar y sin `custom_size`): no hay contorno ni pánico, y aparece cuando hay tamaño. Prueba en Task 3.
- **Contorno duplicado** tras muchos fotogramas o tras mover la marca de ida y vuelta: siempre hay uno solo. Prueba en Task 3.

---

### Task 1: Selección por cercanía

**Files:**
- Modify: `crates/codex_hack/Cargo.toml` (agregar `codex_world.workspace = true` en `[dependencies]`)
- Create: `crates/codex_hack/src/scanner.rs`
- Modify: `crates/codex_hack/src/lib.rs` (`mod scanner;` y `.add_plugins(scanner::ScannerPlugin)` en `HackPlugin::build`)

**Interfaces:**
- Consumes: `codex_core::{Inspectable, Inspected}`, `codex_world::Player`, `crate::HackMode`.
- Produces (todo en `scanner.rs`):
  - `pub const SCAN_RADIUS: f32 = 280.;`
  - `fn rank<K: Copy>(origin: Vec2, radius: f32, items: &[(K, Vec2, &str)]) -> Vec<K>`: las claves cuya posición está a distancia `<= radius`, ordenadas por distancia y luego por `id`.
  - `fn step(len: usize, cursor: usize, delta: i32) -> usize`: nuevo índice con vuelta; `0` si `len == 0`.
  - `#[derive(Resource, Default)] pub(crate) struct Selection { ranked: Vec<Entity>, cursor: usize }`
  - `pub(crate) struct ScannerPlugin` que registra `Selection` y los sistemas `scan` y `cycle` en `Update`.

La dependencia de `codex_hack` hacia `codex_world` es solo para leer `Player`. Es una llamada mía: no cambia código de Arturo y mover `Player` a `codex_core` queda como limpieza futura.

- [ ] **Step 1: Escribir las pruebas puras en `scanner.rs`** (módulo `tests`, claves `u32`):
  - `rank_orders_by_distance`: tres items a 10, 50 y 30 px → `[a, c, b]`.
  - `rank_excludes_outside_radius`: un item a `SCAN_RADIUS + 1` queda fuera y uno a exactamente `SCAN_RADIUS` entra.
  - `rank_tie_breaks_by_id`: dos items a igual distancia con ids `"B"` y `"A"` → `A` primero.
  - `step_wraps_both_ways`: `step(3, 2, 1) == 0` y `step(3, 0, -1) == 2`.
  - `step_with_zero_or_one_item_stays`: `step(0, 0, 1) == 0` y `step(1, 0, -1) == 0`.

- [ ] **Step 2: Correr y ver que falla.** Run: `cargo test -p codex_hack --locked scanner` · Expected: no compila (`rank` y `step` no existen).

- [ ] **Step 3: Implementar `rank` y `step`** como funciones puras (distancia con `Vec2::distance`, orden con `sort_by` sobre `(distance, id)` usando `total_cmp`).

- [ ] **Step 4: Escribir las pruebas de ECS** (mismo módulo; app con `MinimalPlugins`, `ButtonInput<KeyCode>`, `Simulation` y `HackPlugin`, como `app()` en `lib.rs`). Spawnear `Player` con `Transform` y objetos con `(Inspectable, Transform)`. Un helper `marked(app) -> Vec<&'static str>` con los ids marcados:
  - `scan_marks_the_nearest_object`: jugador en x=0, objetos en x=50 y x=100 → solo el de x=50 está marcado.
  - `scan_moves_the_mark_when_the_player_moves`: se mueve el jugador junto al otro → la marca pasa.
  - `scan_clears_the_mark_when_nothing_is_in_range`: objeto a `SCAN_RADIUS + 1` → ninguna marca.
  - `scan_without_a_player_leaves_marks_untouched`: sin `Player` y con un objeto ya marcado → sigue marcado. *(Review Focus)*
  - `scan_survives_the_marked_object_despawning`: se destruye el marcado → en el siguiente `update` queda marcado el otro, sin pánico. *(Review Focus)*
  - `scan_does_not_run_while_open`: con el modo abierto y el jugador movido, la marca no cambia.
  - `arrows_cycle_while_open_and_wrap`: con tres objetos en el radio, abrir con `Tab`, `→` marca el 2.º, `→` el 3.º, `→` el 1.º, `←` el 3.º.
  - `arrows_with_one_object_change_nothing`. *(Review Focus)*
  - `both_arrows_together_cancel_out`. *(Review Focus)*
  - `arrows_do_nothing_while_closed`.

- [ ] **Step 5: Correr y ver que fallan.** Run: `cargo test -p codex_hack --locked scanner` · Expected: FAIL (el plugin y los sistemas no existen).

- [ ] **Step 6: Implementar `Selection`, `scan`, `cycle` y `ScannerPlugin`.**
  - `scan` corre en `Update` con `run_if(|m: Res<HackMode>| *m == HackMode::Closed)`. Obtiene la posición del jugador con `Query<&Transform, With<Player>>` y `.single()`; si falla, `return` sin tocar nada. Calcula `rank` sobre los `Inspectable` con `Transform` (usar `Transform.translation.truncate()`, no `GlobalTransform`: `MinimalPlugins` no lo propaga), guarda `ranked` y pone `cursor = 0`.
  - `cycle` corre en `Update` con el modo `Open`. Lee `just_pressed` de `ArrowLeft` y `ArrowRight`, suma `+1`/`-1` (ambas a la vez da `0`) y aplica `step`. Solo cambia la marca si el cursor cambió y la entidad destino aún existe.
  - Un helper `mark(commands, target: Option<Entity>, current: &Query<Entity, With<Inspected>>)` quita `Inspected` a toda entidad que no sea `target` e inserta en `target` solo si todavía no la tiene (no reinsertar cada fotograma).

- [ ] **Step 7: Correr y ver que pasan.** Run: `cargo test -p codex_hack --locked` · Expected: PASS en todo `codex_hack`. Si falla alguna prueba previa de `panel.rs` o `lib.rs`, es porque tocan `Inspected` sin jugador: debe cubrirlo la rama "sin jugador" de `scan`.

- [ ] **Step 8: Commit.**

```bash
git add crates/codex_hack/Cargo.toml Cargo.lock crates/codex_hack/src/scanner.rs crates/codex_hack/src/lib.rs
git commit -m "Elegir el objeto a inspeccionar por cercania al jugador"
```

---

### Task 2: `Tab` sin objeto y pista

**Files:**
- Modify: `crates/codex_hack/src/lib.rs` (`next_mode`, `update_mode` y sus pruebas)
- Modify: `crates/codex_hack/src/panel.rs` (`fill_ui` y pruebas)
- Modify: `crates/codex_game/src/main.rs` (la prueba `inspection_reads_the_live_object`)

**Interfaces:**
- Consumes: `Inspected` (Task 1 la mueve).
- Produces: `fn next_mode(mode: HackMode, tab: bool, esc: bool, has_target: bool) -> HackMode`; `update_mode` recibe además `Query<(), With<Inspected>>` y pasa `!target.is_empty()`.

- [ ] **Step 1: Pruebas.**
  - En `lib.rs`: actualizar las 7 pruebas de `next_mode` al nuevo parámetro (`true`) y agregar `tab_without_target_does_not_open` (`next_mode(Closed, true, false, false) == Closed`) y `esc_closes_even_without_target` (`next_mode(Open, false, true, false) == Closed`).
  - En `lib.rs` (ECS): `tab_with_nothing_marked_keeps_the_world_running`: destruir el objeto marcado, `Tab` → `HackMode::Closed` y `Simulation::Running`.
  - En `panel.rs`: `hint_says_nothing_to_inspect_without_a_target` (texto `nada que inspeccionar aquí`) y `hint_follows_the_mark_when_it_moves`: dos objetos, mover `Inspected` del uno al otro sin cambiar sus `Inspectable` → la pista muestra el `id` del nuevo. Este es el caso que la detección de cambios por sí sola no ve.
  - En `main.rs`: `inspection_reads_the_live_object` pasa a esperar `light-panel` (el jugador nace a ~90 px del panel y a ~250 px de la caja), con `hardness` 10 → 40 y comprobación de que el texto contiene `Circuito` y `40`.

- [ ] **Step 2: Correr y ver que fallan.** Run: `cargo test --workspace --locked` · Expected: FAIL (firma de `next_mode` y textos).

- [ ] **Step 3: Implementar.** `next_mode` abre solo con `has_target`. En `fill_ui`, guardar con `Local<Option<Entity>>` la entidad mostrada y refrescar cuando cambie, además de cuando cambie el `Inspectable` o el modo; sin objeto, escribir `nada que inspeccionar aquí` en la pista.

- [ ] **Step 4: Correr.** Run: `cargo test --workspace --locked` · Expected: todo en verde.

- [ ] **Step 5: Commit.**

```bash
git add crates/codex_hack/src crates/codex_game/src/main.rs
git commit -m "No abrir el Hacker Mode sin objeto cerca y mostrar la pista"
```

---

### Task 3: Contorno

**Files:**
- Modify: `crates/codex_hack/src/scanner.rs`
- Modify: `crates/codex_hack/src/panel.rs` (`pub(crate)` en la constante `BORDER`)

**Interfaces:**
- Consumes: `Inspected` (Task 1), `Sprite`, `Transform`, `Assets<Image>`.
- Produces: `pub const OUTLINE_PX: f32 = 3.;`; `#[derive(Component)] struct Outline;`; `fn outline_size(base: Vec2, scale: f32) -> Vec2` = `base + Vec2::splat(2. * OUTLINE_PX / scale)`; sistema `sync_outline` registrado en `ScannerPlugin` (`Update`) y `init_resource::<Assets<Image>>()` en el plugin, igual que se hace con `Assets<Font>`.

- [ ] **Step 1: Pruebas.**
  - `outline_size_compensates_the_parent_scale`: `outline_size(Vec2::splat(32.), 3.) == Vec2::splat(34.)` y `outline_size(Vec2::new(36., 54.), 1.) == Vec2::new(42., 60.)`.
  - `marked_object_gets_exactly_one_outline`: objeto con `Sprite::from_color(..)` (con `custom_size`) y `Inspected` → tras varios `update`, un hijo con `Outline`. *(Review Focus)*
  - `outline_moves_with_the_mark`: pasar `Inspected` a otro objeto → el primero queda sin hijo `Outline` y el segundo tiene uno; repetir de ida y vuelta no acumula. *(Review Focus)*
  - `outline_has_the_mint_color_and_sits_behind`: el hijo usa `BORDER` y su `Transform.translation.z < 0`.
  - `no_outline_while_the_sprite_has_no_size`: `Sprite` con imagen inexistente y sin `custom_size` → no hay `Outline` ni pánico; al darle `custom_size` aparece. *(Review Focus)*

- [ ] **Step 2: Correr y ver que fallan.** Run: `cargo test -p codex_hack --locked outline` · Expected: no compila.

- [ ] **Step 3: Implementar `outline_size`, `Outline` y `sync_outline`.** Cada fotograma: destruir los `Outline` cuyo padre ya no tiene `Inspected`; para cada `Inspected` sin hijo `Outline`, calcular el tamaño base (`custom_size` o, si no, el tamaño de la imagen en `Assets<Image>`; si no hay ninguno, saltar) y crear el hijo con `Sprite::from_color(BORDER, outline_size(base, transform.scale.x))` en `Transform::from_xyz(0., 0., -0.5)`. Una comparación por fotograma, sin observadores: es idempotente.

- [ ] **Step 4: Correr.** Run: `cargo test --workspace --locked` · Expected: todo en verde.

- [ ] **Step 5: Verificación a mano.** Run: `cargo run -p codex_game` · Expected: caminando hacia el panel de luz se marca con contorno menta; alejándote hacia la caja pasa a ella; lejos de ambos desaparece. `Tab` cerca abre el panel; `Tab` lejos no hace nada y la pista dice `nada que inspeccionar aquí`; con el panel abierto `←`/`→` cambian de objeto.

- [ ] **Step 6: Commit.**

```bash
git add crates/codex_hack/src
git commit -m "Dibujar el contorno menta sobre el objeto seleccionado"
```

---

### Task 4: Registro de la decisión y del cambio

**Files:**
- Modify: `docs/07-audit/decision-log.md` ([D-137](../../07-audit/decision-log.md#d-137) al final)
- Modify: `docs/07-audit/README.md` (contador de decisiones: 135 → 136)
- Modify: `CHANGELOG.md` (en `[Sin publicar]`)
- Modify: `docs/06-production/prototype-roadmap.md` (en "Pendientes del panel de luz", nota de que el Scanner de selección ya existe; el panel sigue visible desde el inicio hasta la siguiente pieza)

- [ ] **Step 1: [D-137](../../07-audit/decision-log.md#d-137) — El Scanner elige por cercanía y se dibuja con contorno.** Con el formato de [D-135](../../07-audit/decision-log.md#d-135) (Fecha 2026-12-18, Responde, Decisión, Alternativas descartadas, Motivo, Documentos actualizados). Decisión: selección automática por cercanía con cambio por flechas, `Tab` sin objeto no abre, contorno como sprite hijo menta, radio provisional de 280 px. Descartadas: cursor con mouse, retículo con teclado, gizmos, shader. Enlazar R-04/D-012 y el [diseño](../specs/2026-12-18-scanner-selection-design.md).
- [ ] **Step 2: CHANGELOG** bajo `[Sin publicar]` → `### Agregado`: el Scanner de selección; `### Cambiado`: `Tab` no abre sin objeto cercano. Anotar también I-20 en ideas.
- [ ] **Step 3: Actualizar el contador y el roadmap** como indican los archivos de arriba.
- [ ] **Step 4: Verificar.** Run: `cargo test --workspace --locked` · Expected: todo en verde (los docs no deberían afectarlo).
- [ ] **Step 5: Commit.**

```bash
git add docs CHANGELOG.md
git commit -m "Registrar [D-137](../../07-audit/decision-log.md#d-137): el Scanner elige por cercania y se dibuja con contorno"
```

---

## Self-review

- **Cobertura del diseño:** selección por cercanía y radio (T1), flechas con vuelta (T1), `Tab` sin objeto y pista (T2), contorno menta de 3 px (T3), registro D-xxx y `SCAN_RADIUS` provisional (T4). "Jugando se ve el contorno" lo da `scan` en modo cerrado más `sync_outline`.
- **Tipos consistentes:** `Selection`, `rank`, `step`, `Outline`, `outline_size` y `SCAN_RADIUS`/`OUTLINE_PX` se definen en `scanner.rs` y se usan con esos nombres en las tareas siguientes.
- **Riesgo conocido:** `inspection_reads_the_live_object` cambia de objeto esperado (Task 2): ya no es la caja sino el panel de luz, porque el jugador nace junto a él.
