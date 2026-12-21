# Costos con material y nivel del recipiente en el HUD: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que fabricar con el editor gaste material (unidades o gotas) con conservación exacta, que el editor acepte `stone`, y que el HUD muestre la barra de Energy y el nivel del recipiente en la mano.

**Architecture:** El contrato de `codex_core` suma un tope de gotas a `SpawnMaterial` y la respuesta `MaterialPoured`; el mundo (`pour.rs`) derrama hasta el tope y responde. `codex_hack` valida el material en `decide`, cobra unidades y Energy al aplicar y descuenta gotas al llegar `MaterialPoured`. Un módulo nuevo `hud.rs` en `codex_hack` dibuja la barra y el ícono con `bevy_ui`.

**Tech Stack:** Rust, Bevy 0.17.3 (`Message`, `bevy_ui`), workspace con `codex_core`, `codex_world`, `codex_hack`.

**Spec:** [docs/superpowers/specs/2026-12-21-material-costs-hud-design.md](../specs/2026-12-21-material-costs-hud-design.md)

## Global Constraints

- Rama `feat/material-costs-hud`, sale de `dev` y vuelve a `dev` por PR (CLAUDE.md). Commits con `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Comentarios y textos en español; identificadores en inglés (CLAUDE.md).
- Costos: `div` de madera o piedra = 3 de Energy (`MATERIAL_COST`) y 1 unidad; `div` de agua o arena = 3 de Energy y hasta 256 gotas del recipiente **en la mano** (`Hand::Equipped`) ([D-181]).
- Mensajes exactos: «No tenés madera.», «No tenés piedra.», «Necesitás agua en el frasco.», «Necesitás arena en la bolsa.». Si falta Energy, gana el mensaje de Energy de hoy.
- Material desconocido: el rechazo nombra `water, sand, wood o stone`.
- `ash` sigue rechazado (no existe en la simulación).
- Densidad del `div` de piedra: 2,5 (provisorio), constante del editor; la tabla `Material` no cambia.
- Todo con placeholders, sin arte.
- Verificación de cada tarea: `cargo test --workspace` y `cargo clippy --workspace --all-targets -- -D warnings` en verde.

## Review Focus

1. **Caja medio ocupada:** derramar agua donde ya hay arena llena menos de 256 y el frasco conserva el resto. Test en Task 1 (`pour_cells` con tope y caja ocupada) y Task 2 (descuenta solo lo que responde el mundo).
2. **El frasco cambia antes de la respuesta:** si al llegar `MaterialPoured` la mano ya no tiene ese material, no se toca nada ni entra en pánico. Test en Task 2.
3. **Rechazo sin cobrar:** sin material no se cobra Energy ni se saca nada del inventario, y la línea se conserva. Test en Task 2.
4. **Derrame que vacía el recipiente:** queda `fill: None` y después junta otro material. Test en Task 1 (`Container::remove`).
5. **Energy por encima de la base:** la barra muestra más de 10 segmentos con la marca después del décimo. Test en Task 3.

---

### Task 1: Contrato del derrame con tope y respuesta del mundo

**Files:**
- Modify: `crates/codex_core/src/lib.rs` (`SpawnMaterial`)
- Modify: `crates/codex_core/src/hand.rs` (`DIV_DROPS`, `MaterialPoured`, `Container::remove`)
- Modify: `crates/codex_world/src/pour.rs` (`pour_cells`, `pour_requests`, tests)
- Modify: `crates/codex_world/src/sim_view.rs` (registrar `MaterialPoured`)
- Modify: `crates/codex_hack/src/editor.rs` (solo para compilar: `max_drops: DIV_DROPS` en el `SpawnMaterial` que ya emite)

**Interfaces:**
- Produces:
  - `codex_core::SpawnMaterial { center: Vec2, size: Vec2, material: PourMaterial, max_drops: u16 }`
  - `codex_core::hand::DIV_DROPS: u16 = 256` (re-exportado como los otros de `hand`)
  - `#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)] codex_core::hand::MaterialPoured { material: PourMaterial, drops: u16 }`
  - `Container::remove(&mut self, drops: u16) -> u16`: saca hasta `drops`, devuelve cuántas sacó; en 0 deja `fill: None`.
  - `pour_cells(grid: &mut Grid, center: Vec2, size: Vec2, cell: Cell, max: usize) -> usize`: llena hasta `max` celdas libres **desde la fila de abajo hacia arriba**.
  - `pour_requests` escribe un `MaterialPoured` por pedido cuando llenó más de 0.

- [ ] **Step 1: Tests que fallan**

En `hand.rs`:
```rust
#[test]
fn remove_takes_up_to_what_there_is_and_empties_at_zero() {
    let mut c = Container { kind: ContainerKind::Jar, fill: Some(Fill { material: PourMaterial::Water, drops: 300 }) };
    assert_eq!(c.remove(256), 256);
    assert_eq!(c.fill, Some(Fill { material: PourMaterial::Water, drops: 44 }));
    assert_eq!(c.remove(256), 44);
    assert_eq!(c.fill, None);
    assert_eq!(c.add(PourMaterial::Water, 10), 10); // vacío, vuelve a juntar
}
```
En `pour.rs`:
```rust
#[test]
fn pour_cells_stops_at_the_cap_and_fills_from_the_bottom() {
    let mut grid = room();
    let filled = pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Water, 100);
    assert_eq!(filled, 100);
    assert_eq!(count(&grid, Cell::Water), 100);
    // La fila de abajo de la caja está llena; la de arriba, vacía.
}

#[test]
fn pour_cells_in_a_half_occupied_box_fills_only_the_free_cells() {
    let mut grid = room();
    pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Sand, 100);
    let filled = pour_cells(&mut grid, Vec2::ZERO, Vec2::splat(48.), Cell::Water, 256);
    assert_eq!(filled, 256 - 100);
}

#[test]
fn the_system_answers_with_what_it_poured() {
    // Como `the_system_pours_what_the_editor_asks`, con `max_drops: 256` en una caja con
    // 100 de arena: un solo `MaterialPoured { material: Water, drops: 156 }`.
}
```
Actualizar `the_system_pours_what_the_editor_asks` y los usos de `pour_cells` en tests con el tope (`256`).

- [ ] **Step 2: Correr y ver que fallan**

Run: `cargo test -p codex_core -p codex_world`
Expected: no compila (`remove`, `max_drops`, `MaterialPoured` no existen).

- [ ] **Step 3: Implementar**

Los campos y tipos de Interfaces. `pour_cells` recorre `y` de `y1-1` hasta `y0` y corta al llegar a `max`. `pour_requests` recibe `MessageWriter<MaterialPoured>`. Registrar `MaterialPoured` en `sim_view.rs` junto a `MaterialCollected`. Actualizar la tabla de mensajes y la doc de `SpawnMaterial` en los comentarios del código.

- [ ] **Step 4: Correr y ver que pasan**

Run: `cargo test --workspace` y `cargo clippy --workspace --all-targets -- -D warnings`
Expected: todo en verde.

- [ ] **Step 5: Commit**

`git commit -m "El derrame tiene tope y el mundo responde cuanto puso (MaterialPoured)"`

---

### Task 2: El editor cobra el material y acepta piedra

**Files:**
- Modify: `crates/codex_hack/src/editor.rs`
- Modify: `crates/codex_hack/src/hand.rs` (sistema `pay_poured`)

**Interfaces:**
- Consumes: `SpawnMaterial.max_drops`, `MaterialPoured`, `DIV_DROPS`, `Container::remove` (Task 1); `Inventory::take_unit` (existente).
- Produces:
  - `pub(crate) struct Stock { pub units: Vec<(Material, u16)>, pub hand: Option<Fill> }`: lo que el jugador tiene, para que `decide` siga siendo pura. `hand` es el `fill` de `Hand::Equipped`; con cualquier otra mano, `None`.
  - `pub(crate) fn decide(source: &str, energy: u32, stock: &Stock) -> Decision`
  - `NewElement` suma `pour_drops: u16`: cuántas gotas pedir (`min(DIV_DROPS, fill.drops)`); 0 si no derrama.
  - `pub(crate) const SINKING_DENSITY: f32 = 2.5;` y `pub(crate) const STONE_COLOR: Color = Color::srgb_u8(130, 130, 140);`
  - `pay_poured` en `hand.rs`: lee `MaterialPoured` y hace `container.remove(drops)` sobre `Hand::Equipped` si su `fill` es de ese material; si no, no hace nada.

- [ ] **Step 1: Tests que fallan** (en `editor.rs`, con un helper `stock(units, hand)`)

```rust
#[test]
fn decide_wood_and_stone_need_a_unit() {
    let none = Stock::default();
    let d = decide("<div data-material=\"wood\"></div>", 10, &none);
    assert_eq!(d.result, Some(CodeResult::Denied));
    assert_eq!(d.cost, 0);
    assert_eq!(d.message.as_deref(), Some("No tenés madera."));
    let d = decide("<div data-material=\"stone\"></div>", 10, &none);
    assert_eq!(d.message.as_deref(), Some("No tenés piedra."));
    let some = stock(&[(Material::Stone, 1)], None);
    let d = decide("<div data-material=\"stone\"></div>", 10, &some);
    assert_eq!(d.result, Some(CodeResult::Applied));
    assert_eq!(d.element.unwrap().body, Some(Material::Stone));
}

#[test]
fn decide_a_pour_needs_that_material_in_the_hand() {
    // Mano vacía, frasco vacío o con arena → "Necesitás agua en el frasco."
    // Frasco con agua para sand → "Necesitás arena en la bolsa."
    // Todos Denied con cost 0.
}

#[test]
fn decide_a_pour_asks_for_up_to_256_drops() {
    // fill 768 → pour_drops 256; fill 100 → pour_drops 100; cost MATERIAL_COST en los dos.
}

#[test]
fn decide_without_energy_says_energy_even_without_material() {
    let d = decide("<div data-material=\"wood\"></div>", 0, &Stock::default());
    assert_eq!(d.message.as_deref(), Some("No alcanza la Energy para crear el material."));
}

#[test]
fn unknown_material_lists_the_enabled_ones() {
    // "lava", "ash": mensaje contiene "water, sand, wood o stone".
}

#[test]
fn applying_wood_takes_one_unit_and_denied_takes_nothing() {
    // app() + Inventory del Player con 1 madera: apply wood → 0 madera, energy 7.
    // apply wood otra vez → Denied, energy 7, línea conservada.
}

#[test]
fn a_div_of_stone_sinks_and_is_solid() {
    // Con 1 piedra: el elemento creado tiene Material::Stone, Solid,
    // PhysicalBody { density: SINKING_DENSITY } y el color STONE_COLOR.
}

#[test]
fn a_pour_asks_the_world_for_the_hand_drops_and_pays_what_it_answers() {
    // Hand::Equipped(frasco con 300 de agua): apply water → SpawnMaterial con max_drops 256.
    // Escribir MaterialPoured { Water, 156 } y app.update() → el frasco queda en 144.
}

#[test]
fn a_poured_answer_for_another_material_changes_nothing() {
    // Frasco con agua; MaterialPoured { Sand, 50 } → el frasco no cambia. Mano vacía → nada.
}
```
Actualizar los tests existentes que usan `decide(src, energy)` y los de agua, arena y madera (`a_div_with_material_pours_...`, `a_div_of_wood_stays_...`) para darles material; `"stone"` sale de la lista de rechazados en `decide_div_with_a_material_...`.

- [ ] **Step 2: Correr y ver que fallan**

Run: `cargo test -p codex_hack`
Expected: no compila (`Stock`, firma nueva de `decide`).

- [ ] **Step 3: Implementar**

- `solid_material` acepta `"stone"`.
- En `decide`, después del chequeo de Energy y antes de armar `Decision`: si hay `body`, buscar la unidad en `stock.units`; si hay `material`, exigir `stock.hand` con ese `material` y `drops > 0`. El texto del rechazo depende del material pedido, no de lo que hay en la mano.
- `apply_code` arma el `Stock` desde `Query<(&Hand, &Inventory), With<Player>>` (sumar a la query del jugador), y tras cobrar la Energy hace `take_unit` si hay `body`. El `SpawnMaterial` lleva `max_drops: new.pour_drops`.
- Color y densidad del cuerpo según el material: `WOOD_COLOR` o `STONE_COLOR`; `hollow_density.unwrap_or(SINKING_DENSITY)`.
- `pay_poured` en `HandPlugin`, `Update`, sin condición de `Simulation` (el derrame se atiende en pausa). Registrar `MaterialPoured` con `add_message` en `HandPlugin`.

- [ ] **Step 4: Correr y ver que pasan**

Run: `cargo test --workspace` y `cargo clippy --workspace --all-targets -- -D warnings`
Expected: todo en verde.

- [ ] **Step 5: Probar a mano** (`cargo run -p codex_game`)

`F7` + `G` dan una madera; el `div` de madera la gasta. `F9`, equipar el frasco, juntar en el estanque, `<div data-material="water">` derrama y el frasco baja. Sin material, el panel muestra el mensaje. La piedra se prueba solo con test (no hay forma de conseguir piedra todavía).

- [ ] **Step 6: Commit**

`git commit -m "El editor cobra la unidad o las gotas y acepta piedra (B-ED8)"`

---

### Task 3: Barra de Energy y nivel del recipiente en el HUD

**Files:**
- Create: `crates/codex_hack/src/hud.rs`
- Modify: `crates/codex_hack/src/lib.rs` (`mod hud;` y `hud::HudPlugin` en la lista de plugins)

**Interfaces:**
- Consumes: `Energy` (`editor.rs`), `Hand`, `Container`, `percent()`, `held_color` (hacerla `pub(crate)` en `hand.rs`).
- Produces: `HudPlugin`; marcas `EnergyBar`, `EnergySegment { lit: bool }`, `BaseMark`, `ContainerIcon`, `ContainerLevel`.

Layout (placeholders, a criterio del implementador si hace falta ajustar): nodo absoluto `left: 12px`, `top: 12px + 30px + 6px` (debajo de los corazones de 10 px × 3), fila con `column_gap: 2px`. Segmento: 6×12 px ámbar (`panel::ENERGY`, hacerlo `pub(crate)`). Marca de base: 2×16 px clara, después del segmento número 10 (`Energy::default().0`). Ícono a la derecha de la barra, con 8 px de separación: 12×18 px del color de `held_color(kind)`, con un hijo `ContainerLevel` anclado abajo de `height: Val::Percent(percent)` del color del material (agua `srgb_u8(70, 130, 220)`, arena `srgb_u8(220, 190, 120)`).

- [ ] **Step 1: Tests que fallan** (en `hud.rs`, app con `MinimalPlugins` + `HackPlugin` como en `editor.rs`)

```rust
#[test]
fn the_bar_has_one_segment_per_energy_point_and_the_mark_after_the_base() {
    // Energy 10 → 10 EnergySegment encendidos y BaseMark como hijo de índice 10.
    // Energy 7 → 7 encendidos + 3 apagados (EnergySegment { lit: false }); BaseMark sigue en el índice 10.
}

#[test]
fn energy_above_the_base_grows_to_the_right() {
    // Energy 13 → 13 segmentos; BaseMark entre el 10.º y el 11.º.
}

#[test]
fn the_icon_follows_the_equipped_container() {
    // Hand::Empty → ContainerIcon Hidden.
    // Hand::Equipped(frasco 384/768) → Visible, ContainerLevel height Percent(50.).
}

#[test]
fn a_grabbed_container_also_shows() {
    // Entidad con Container (bolsa con 768 de arena); Hand::Grabbed(entidad) → Visible, Percent(100.).
    // Hand::Grabbed(entidad sin Container) → Hidden.
}
```

Nota sobre la marca con Energy por debajo de la base: los segmentos que faltan hasta la base se dibujan como huecos (segmento apagado, `ENERGY` con alfa baja) para que la marca quede siempre en el mismo lugar. Así se lee «cuánto falta para la base».

- [ ] **Step 2: Correr y ver que fallan**

Run: `cargo test -p codex_hack hud`
Expected: no compila (`hud` no existe).

- [ ] **Step 3: Implementar**

`spawn_hud` en `Startup`; `sync_energy_bar` con `run_if(resource_changed::<Energy>)` que reconstruye los hijos (como `sync_hearts` en `codex_world/src/health.rs`); `sync_container_icon` cada cuadro, leyendo el `Hand` del jugador y, si es `Grabbed(e)`, el `Container` de `e`.

- [ ] **Step 4: Correr y ver que pasan**

Run: `cargo test --workspace` y `cargo clippy --workspace --all-targets -- -D warnings`
Expected: todo en verde.

- [ ] **Step 5: Probar a mano**

`cargo run -p codex_game`: la barra aparece debajo de los corazones; crear un botón la baja; `F9`, equipar, juntar agua y ver subir el nivel; derramar y verlo bajar.

- [ ] **Step 6: Commit**

`git commit -m "Barra de Energy y nivel del recipiente en el HUD (B-REC)"`

---

### Task 4: Documentación y CHANGELOG

**Files:**
- Modify: `docs/05-technical/editor-grammar.md` (filas de madera, piedra, agua/arena: sin «todavía»; `ash` sigue pendiente)
- Modify: `docs/05-technical/hand-contract.md` (sección 1: nivel en el HUD hecho; sección 3: `SpawnMaterial.max_drops` y `MaterialPoured` en la tabla de mensajes; `Container::remove`)
- Modify: `docs/06-production/slice-plan.md` (B-REC Hecho; B-ED8 Parcial: falta `ash`; S3-WOOD: piedra hecha)
- Modify: `docs/07-audit/decision-log.md` (D-184, línea «Tensiones»: derramar con el recipiente en la mano puede volver a juntarlo; se deja así, se revisa en el playtest)
- Modify: `CHANGELOG.md` (`[Sin publicar]` → Añadido)
- Modify: `docs/superpowers/specs/2026-12-21-material-costs-hud-design.md` (Estado: ejecutado en `feat/material-costs-hud`)

- [ ] **Step 1: Mostrar a Horacio cada cambio de documento antes de aplicarlo**, uno por vez y en tiempo presente, sin historia en los docs (preferencias del proyecto). Usar la skill `doc-audit` para no olvidar ninguno.
- [ ] **Step 2: Commit**

`git commit -m "Documenta costos con material, el derrame con respuesta y el HUD"`

---

## Al cerrar

PR de `feat/material-costs-hud` a `dev`. Pedirle a Arturo que revise el cambio del contrato (`SpawnMaterial.max_drops`, `MaterialPoured`) y `pour.rs`. Al aceptarse, versión **MENOR** (algo nuevo): `v0.24.0`.
