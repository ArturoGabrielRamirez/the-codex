# Estilo terminal del Hacker Mode Implementation Plan

> **Estado** ([D-162](../../07-audit/decision-log.md#d-162)): ejecutado (fase 0). Vigente: [hacker-mode](../../03-systems/hacker-mode.md), [D-133](../../07-audit/decision-log.md#d-133), [D-134](../../07-audit/decision-log.md#d-134).

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Que el panel y la pista del Hacker Mode parezcan una terminal de fósforo verde (estilo A elegido por Horacio) y se distingan del mundo en pixel art, con JetBrains Mono como fuente.

**Architecture:** Solo cambia la presentación en `crates/codex_hack/src/panel.rs`: paleta, fuente embebida (`include_bytes!`, igual que los sprites de `codex_world`), borde fino, barra de título y filas en minúscula con dos puntos. El comportamiento (`HackMode`, `InputLine`) no cambia. Las animaciones (escaneo, parpadeo, tipeo, lluvia de caracteres) quedan para planes posteriores.

**Tech Stack:** Bevy 0.17.3 (`bevy_ui`, `bevy_text`). Fuente JetBrains Mono Regular, licencia SIL OFL 1.1.

**Spec:** sin documento aparte. Decisión de la conversación del 2026-12-17: estilo A "terminal fósforo" con JetBrains Mono. Marco de color en [art-direction](../../00-overview/art-direction.md) (`PROPUESTA`: hackeado = menta, violeta y magenta). Continúa [la línea de entrada](2026-12-17-hack-panel-input-line.md).

## Global Constraints

- Rama `feat/s0-inspector-ui`. Documentos en español, identificadores en inglés.
- Fuente: `JetBrainsMono-Regular.ttf` v2.304 (OFL 1.1) en `crates/codex_hack/assets/fonts/`, junto con `OFL.txt`. Se carga con `Font::try_from_bytes` y se agrega a `Assets<Font>`; no depende de `AssetServer`.
- Paleta (todas `Color::srgb_u8`): fondo `srgba_u8(3, 10, 8, 248)`, borde `(60, 200, 140)`, valores `(150, 255, 210)`, etiquetas `(70, 140, 110)`, título violeta `(214, 130, 255)` (existente), texto sobre la barra de título `(3, 10, 8)`.
- Borde de 1 px; ancho del panel 280 px y posición a la derecha, sin cambios. Se mantiene el tope de 40 caracteres de la línea.
- Textos que otros tests comparan y no cambian: la pista `"{id}    [TAB] Inspeccionar"`, los valores (`"TEST_001"`, `"Madera"`, `"25"`), la línea `"> texto_"` y `"[ESC] Reanudar"`.
- Sin cambios en `codex_core`, `codex_world` ni `codex_game` (salvo que un test de `codex_game` compare textos que cambien; se ajusta con `Ruling:`).
- Verificación final: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, `cargo test --workspace --locked` (base: 61 tests).
- Commits en español, con la línea `Co-Authored-By` de la sesión.

## Review Focus

1. Todo texto del panel y de la pista usa JetBrains Mono, no la fuente por defecto.
2. Una línea de 40 caracteres sigue dentro del panel con la fuente nueva (más ancha o más angosta que la anterior).
3. El texto sobre la barra de título tiene contraste suficiente (oscuro sobre menta).
4. La licencia viaja con la fuente (`OFL.txt` en el repo) y queda registrada en el CHANGELOG.
5. Los tests sin ventana (`MinimalPlugins`) siguen funcionando: no hay `AssetServer` ni `Assets<Font>` obligatorios.

## File Structure

- Create: `crates/codex_hack/assets/fonts/JetBrainsMono-Regular.ttf`, `crates/codex_hack/assets/fonts/OFL.txt`.
- Modify: `crates/codex_hack/src/panel.rs` — paleta, `HackFont`, barra de título, filas.
- Modify: `CHANGELOG.md`, `README.md` (comprobación manual), `docs/07-audit/decision-log.md`, `docs/07-audit/open-questions.md`.

Boceto del resultado:

```
┌──────────────────────────────┐   borde 1 px verde
│ HACKER_MODE                  │   barra: fondo verde, texto oscuro
├──────────────────────────────┤
│ id:                WOOD_BOX_001│  etiqueta apagada, valor claro
│ material:                Madera│
│ dureza:                      25│
│ > ls -la_                    │   prompt y línea de entrada
│ [ESC] Reanudar               │
└──────────────────────────────┘
          (cerrado)   WOOD_BOX_001    [TAB] Inspeccionar
```

---

### Task 1: Fuente, paleta y estructura de terminal

**Files:**
- Create: `crates/codex_hack/assets/fonts/JetBrainsMono-Regular.ttf`, `crates/codex_hack/assets/fonts/OFL.txt`
- Modify: `crates/codex_hack/src/panel.rs`

**Interfaces:**
- Consumes: `Panel`, `Hint`, `Field`, `RowLabel`, `InputText`, `InputLine`, `spawn_ui`, `label` de T2/T4 (mismos marcadores).
- Produces: `pub(crate) struct HackFont(pub Handle<Font>)` (Resource) y marcador `TitleBar` (Component) en `panel.rs`. `label(text, size, color, font: &Handle<Font>) -> impl Bundle`.

- [x] **Step 1: Conseguir la fuente.** Descargar `JetBrainsMono-2.304.zip` del release oficial de JetBrains en GitHub y copiar `fonts/ttf/JetBrainsMono-Regular.ttf` y `OFL.txt` a `crates/codex_hack/assets/fonts/`. No se versiona el zip ni el resto de la familia.

- [x] **Step 2: Captura "antes".** Con `shot_type.ps1`, guardar cerrado y abierto con texto en el scratchpad.

- [x] **Step 3: Tests primero** (deben fallar) en `panel.rs`:
  - `all_text_uses_the_hack_font`: todo `TextFont` de `Panel` (y descendientes) y de `Hint` tiene `font == HackFont.0` y ese handle no es el por defecto.
  - `font_file_is_a_valid_font`: `Font::try_from_bytes(include_bytes!(..).to_vec())` es `Ok`.
  - `panel_has_a_title_bar`: existe una entidad `TitleBar` hija del `Panel`, con texto `"HACKER_MODE"`.
  - `panel_border_is_one_pixel`: el `Node` del `Panel` y el de la `Hint` tienen `border == UiRect::all(Val::Px(1.))`.
  - `labels_name_each_row`: ajustar a `["dureza:", "id:", "material:"]` (ordenadas).
  Run: `cargo test -p codex_hack --locked panel`
  Expected: fallan por no existir `HackFont`/`TitleBar` (error de compilación) y luego por aserción.

- [x] **Step 4: Implementar** en `panel.rs`:
  - `PanelPlugin` hace `init_resource::<Assets<Font>>()` si falta y un sistema de `Startup`, antes de `spawn_ui`, crea `HackFont` con `Font::try_from_bytes(include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf").to_vec())`. `spawn_ui` toma `Res<HackFont>` y pasa el handle a `label`.
  - Constantes nuevas según Global Constraints; `BORDER` y `BACKDROP` cambian de valor, `VALUE` y `LABEL` también.
  - Barra de título: nodo `TitleBar` con `BackgroundColor(BORDER)`, padding 2 × 8, y texto `"HACKER_MODE"` oscuro, 18 px, que reemplaza al título violeta. El violeta se usa en el prompt `>` de la línea de entrada solo si se puede sin romper `"> texto_"` (si no, queda para el plan de animaciones: `Ruling:`).
  - Borde de 1 px en `Panel` y `Hint`. Filas con etiquetas `"id:"`, `"material:"`, `"dureza:"` en `LABEL`; tamaño de texto 18 px en filas y línea de entrada.
  - Cualquier ajuste de la API de `bevy_text` 0.17.3 (por ejemplo `TextFont::from(handle)`) se confirma al compilar y va como `Ruling:`.

- [x] **Step 5: Verificar.**
  Run: `cargo test --workspace --locked`, `cargo fmt --all -- --check`, `cargo check --workspace --locked`
  Expected: todo en verde (61 + los tests nuevos).

- [x] **Step 6: Captura "después".** Con `shot_type.ps1`, abrir y tipear `ls -la`. Revisar: fuente JetBrains Mono, barra verde con texto oscuro, el panel y la línea de 40 caracteres (escribir 45 `x`) dentro de los 280 px, nada solapado con la caja ni el jugador. Si algo no entra, ajustar tamaño de texto o ancho con `Ruling:`.

- [x] **Step 7: Commit.** "Dar al Hacker Mode un estilo de terminal con JetBrains Mono".

---

### Task 2: Registro de decisiones y documentación

**Files:**
- Modify: `CHANGELOG.md`, `README.md`, `docs/07-audit/decision-log.md`, `docs/07-audit/open-questions.md`

**Interfaces:**
- Consumes: el resultado de la Task 1.
- Produces: la entrada `D-xxx` del estilo, y el renumerado de la pregunta de `Tab`/`Esc`.

- [x] **Step 1: Renumerar la pregunta de `Tab`/`Esc`.** El `Q-118` agregado en T1 choca con otro `Q-118` que ya existe en `open-questions.md` ("Propuestas para la revisión en papel", viene de `upstream/dev`). Con `git fetch upstream` y `Grep`, buscar el primer `Q-xxx` libre en `dev` y `upstream/dev`; renombrar la fila propia y actualizar cada referencia a ella (`README.md`, `CHANGELOG.md`, planes en `docs/superpowers/plans/`, comentarios en `crates/`). Dejar el otro `Q-118` intacto. Registrar `Ruling:` con el número elegido.
  Run: `Grep "Q-118"` en todo el repo.
  Expected: las únicas apariciones son las del Q-118 original de revisión en papel.

- [x] **Step 2: Registrar la decisión de estilo.** Agregar al final de `decision-log.md` la entrada `D-xxx` (siguiente libre, mismo formato que las vecinas): el Hacker Mode usa estilo terminal de fósforo verde en `bevy_ui`, con JetBrains Mono (OFL 1.1) como fuente del panel; las animaciones se deciden aparte. Citar que es decisión de Horacio y que `art-direction.md` sigue como `PROPUESTA`, sin cambios en ese documento.

- [x] **Step 3: CHANGELOG y README.** CHANGELOG, `Cambiado`: panel y pista con estilo terminal y JetBrains Mono; `Agregado`: fuente JetBrains Mono con su licencia OFL. README, comprobación manual: describir el aspecto (barra verde, texto en menta, filas `id:`, `material:`, `dureza:`).

- [x] **Step 4: Verificar y commit.**
  Run: `cargo test --workspace --locked`
  Expected: todo en verde. Commit: "Registrar el estilo terminal del Hacker Mode y corregir el numero de la pregunta Tab/Esc".

---

## Fuera de alcance

- Animaciones: escaneo, parpadeo, tipeo letra por letra, cursor parpadeante, tinte del escenario, lluvia de caracteres, contorno de la caja.
- Cambiar `art-direction.md` y cerrar su pregunta sobre glitches de corrupción frente a hackeo.
- Cambiar la fuente de otras interfaces del juego.
