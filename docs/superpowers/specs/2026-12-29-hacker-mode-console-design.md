# Hacker Mode, etapa 1: consola y Energy (diseño)

> Estado: aprobado por Horacio ([D-203](../../07-audit/decision-log.md#d-203)) · [plan](../plans/2026-12-29-hacker-mode-console.md) · Frente B, Horacio · Rama `feat/hacker-mode-visual` · Fuentes: [encargo](../../00-overview/hacker-mode-options/brief-ia.md), [D-133](../../07-audit/decision-log.md#d-133), [D-137](../../07-audit/decision-log.md#d-137), [D-140](../../07-audit/decision-log.md#d-140), [D-171](../../07-audit/decision-log.md#d-171), [D-198](../../07-audit/decision-log.md#d-198), [D-201](../../07-audit/decision-log.md#d-201), [R-16](../../07-audit/game-breaking-risks.md#r-16)

## Intención

Que el código se lea junto a la cosa que describe y se escriba en un lugar fijo, debajo del suelo, sin tapar el mundo. Es un cambio de **presentación**: costos, resultados, alcance, pausa, creación y teclas quedan igual.

Son tres etapas en una sola rama, separadas en commits: **1)** consola y Energy, **2)** tarjeta, nombres y conexiones, **3)** objetos hechos de código. El juego queda jugable al final de cada una. Este documento detalla la 1.

## Acuerdos para las tres etapas

Cambian o completan el encargo. Donde difieren, manda esta tabla.

| Tema | Acuerdo | Motivo |
|---|---|---|
| Vista previa | Dice qué se crea y cuánto cuesta. Nunca indica si el `id` es el que espera un mecanismo | Que el error de `gatebtn` se descubra al pulsar (V-5, R-16) |
| Notación | `GATE_01` y `escucha id="gate-btn"`, sin `#` | `#` es de CSS (World 2) e invita a escribir `id="#gate-btn"` |
| Al abrir | El objeto más cercano ya viene elegido (D-137, sin cambios) | La pista promete «Inspeccionar»; NAVI y el Codex avisan en el mismo momento |
| Qué se vuelve código | Todo lo visible en pantalla; elegir sigue siendo solo lo que alcanza el Scanner | El mundo entero se lee como código; lo que se puede elegir lo marcan los nombres |
| Caja de NAVI | Ancho fijo de 316, hable o calle | Que la línea no salte mientras se escribe |
| Conexión | Se ve desde el mecanismo; desde su control, cuando el mecanismo ya respondió. Nunca hacia algo oculto | Antes de pulsar, un `id` correcto y uno equivocado se ven igual |
| Agua, arena, ceniza y fuego | Conservan sus colores | Son peligros y recursos |
| Tarjeta | Corta renglones largos. Esquiva también la barra de aguante | El jugador puede escribir 80 caracteres |
| Etapa 3 | Empieza con una prueba descartable: caja, Naranjoso y compuerta | Varios objetos son rectángulos lisos |

## Alcance de la etapa 1

**Entra:** consola, entrada con colores y desplazamiento, vista previa, resultado, teclas, NAVI abajo, número y costo en la barra de Energy, y los dos choques de interfaz que la consola hace visibles.

**No entra:** tarjeta, nombres, conexiones, recuadro del lugar de creación, objetos de código, fondo violeta y lluvia. Los datos del objeto **siguen arriba a la derecha**, como hoy, hasta la etapa 2. Ese panel pierde las secciones de código, Energy y ayudas; sus rótulos de 12 px se van con él en la etapa 2.

## Cómo se ve

Unidades de la escena, 960×540:

```text
y=369 ┌──────────────────────── fondo casi opaco ────────────────────────┐
y=378 │ ┌ NAVI 316×114 ────────┐ ┌ ESCRIBIR 594×114 ───────────────────┐ │
      │ │ ▒▒  _ _ _ _   Ctrl+Q │ │ ESCRIBIR                            │ │
      │ │ ▒▒  hasta 4 renglones│ │ > <button id="gate-btn">Abrir█      │ │
      │ │     de 27 caracteres │ │ ícono  resultado o vista previa     │ │
      │ └──────────────────────┘ └─────────────────────────────────────┘ │
y=503 │ [Ctrl+Enter] Aplicar  [↑ ↓] Objeto  [/scan] Escanear  [Esc] …    │
      └──────────────────────────────────────────────────────────────────┘
```

- Cajas en `x = 20` y `x = 346`. Texto de 14 px; la línea, de 18 px. Colores del encargo.
- Orden de capas: consola 7, panel de datos 8, aviso del Codex 9.
- Se muestra solo con el modo abierto.

### Línea de entrada

- Colores por tipo: etiqueta, atributo, valor, texto y `???`. Funciona con HTML a medio escribir y **nunca** cambia lo escrito. Un comando (`/scan`) va en color de texto.
- Cursor de bloque. Toma el color de error mientras se muestra un error.
- Entran 50 celdas, con el cursor. La ventana se mueve lo mínimo para que el cursor quede a la vista; `…` marca cada lado con texto oculto. `MAX_LINE` sigue en 80.

### Qué dice debajo de la línea

Se muestra **lo primero que corresponda**:

1. **Vista previa** (magenta), si la línea se puede aplicar ahora:

   | Línea | Texto |
   |---|---|
   | Botón | `Crea un botón delante tuyo · -1 Energy` |
   | `div` solo | `Crea un div delante tuyo · sin costo` |
   | `div` de madera o piedra | `Crea un div de madera delante tuyo · -3 Energy y 1 madera` |
   | `div` de agua, arena o ceniza | `Derrama agua delante tuyo · -3 Energy y agua del frasco` |
   | `/scan` | `Escanea alrededor · sin costo` |

2. **Último resultado**, con su ícono: `Applied · -1 Energy`, `Applied · sin costo` o `NoEffect`. Los errores dicen `SyntaxError · no gastó Energy` y debajo el mensaje del juego, completo, en hasta dos renglones de 65 caracteres. Corta entre palabras; si así no entra, corta en cualquier carácter (el más largo posible tiene 127).
3. **Nada.**

Mientras la línea no se pueda aplicar no se anticipa el error: el resultado anterior queda a la vista para corregir leyendo. Si falta Energy o material, tampoco hay vista previa; lo explica `Denied` al aplicar.

La vista previa sale de `decide`, la misma función que usa `Ctrl+Enter`, y de `parse_command`. Solo lee: no cobra, no avisa a NAVI ni al Codex y no cambia el último resultado.

### Teclas

`Ctrl+Enter` Aplicar aparece solo si la línea tiene algo más que espacios. Siempre están `↑ ↓` Objeto, `/scan` Escanear y `Esc` Reanudar.

### NAVI

- Con el modo abierto habla en su caja; con el modo cerrado, el globo queda **exactamente** como está. Es el mismo diálogo: abrir o cerrar no cambia de página.
- Callada, muestra retrato y nombre. El nombre sale de `Script::name()`.
- Conserva las páginas de hoy y reacomoda cada una en renglones de 27 caracteres, hasta 4. Los textos actuales entran.
- La tecla va en el renglón del nombre: `▸ [Ctrl+Q]`, `[Ctrl+Q]` o `[Ctrl+Q] Comenzar`.

### HUD

- Orden de la fila: barra, número, recipiente, costo. El costo va al final para que el recipiente no se mueva al escribir.
- `-1 al aplicar`, en magenta, solo si la vista previa cuesta Energy. Los puntos que se gastarían llevan borde magenta.
- El número se ve siempre, también con el modo cerrado.
- **Barra de oxígeno:** baja de `y = 50` a `y = 70`, porque hoy se dibuja sobre la Energy. Es un archivo del frente de Arturo (`codex_world/src/asphyxia.rs`): hay que avisarle.
- **Aviso `Codex: nueva entrada`:** con el modo abierto pasa a la derecha del renglón de teclas. Con el modo cerrado no se mueve.

## Enfoques considerados

| Enfoque | A favor | En contra |
|---|---|---|
| **A. Consola nueva y panel recortado (elegido)** | Cada etapa queda jugable; la 2 borra el resto del panel sin tocar la consola | Entre las etapas 1 y 2 conviven dos estilos |
| B. Mover las secciones actuales dentro de `panel.rs` | Menos archivos nuevos | Casi 2000 líneas en un archivo que igual hay que partir |
| C. Las tres etapas de una vez | Sin estado intermedio | Difícil de probar y revisar por partes |

## Partes

| Archivo | Qué hace |
|---|---|
| `codex_html/src/highlight.rs` (nuevo) | Corta una línea en tramos con su tipo. Pura, sin Bevy; la tarjeta la reutiliza |
| `codex_hack/src/theme.rs` (nuevo) | Colores y función `label` compartidos |
| `codex_hack/src/input.rs` (nuevo) | `InputLine`, `Caret`, `capture_input`, sacados de `panel.rs`, y la ventana visible |
| `codex_hack/src/preview.rs` (nuevo) | Recurso `Preview`: texto y costo. Se recalcula al cambiar línea, Energy, mano, inventario o modo |
| `codex_hack/src/console.rs` (nuevo) | Dibuja fondo, caja `ESCRIBIR` y teclas |
| `codex_hack/src/panel.rs` | Queda con los datos del objeto, la pista y los avisos al Codex |
| `codex_hack/src/hud.rs` | Número, costo y puntos marcados; lee `Preview` |
| `codex_navi/src/console_box.rs` (nuevo) | Caja de NAVI; lee `Bubble` y `Script` |
| `codex_navi/src/pages.rs` | Suma la función que reacomoda una página |
| `codex_book/src/notice.rs` | Lugar del aviso según el modo |

`codex_navi` ya depende de `codex_hack`; no se invierte esa dependencia ni se agregan otras.

## Pruebas

- **Tramos:** unidos dan siempre el texto original, con acentos, comillas abiertas y etiquetas cortadas.
- **Ventana:** el cursor queda visible en 0, 49, 50, 51 y 80 caracteres, y al moverse a ambos extremos.
- **Vista previa:** coincide en costo con lo que cobra `Ctrl+Enter` en cada caso de la tabla. Escribir sin aplicar no cambia Energy, inventario ni último resultado, y no emite `Happened` ni `Discovered`.
- **Sin pistas:** `gatebtn` y `gate-btn` dan la misma vista previa.
- **Resultado:** el error queda hasta que la línea se pueda aplicar. El mensaje más largo posible entra en dos renglones.
- **NAVI:** se recorren todas las líneas y páginas; ninguna pasa de 4×27. Callada se ve el nombre. Con el modo cerrado, el globo no cambia.
- **HUD:** Energy por encima de la base, recipiente en la mano y costo, sin pisarse. El oxígeno no toca la Energy.
- **Codex:** `discover_on_inspect` y `discover_rows` avisan una sola vez, al abrir. Sus pruebas no se tocan.
- Las pruebas del panel que cambian de lugar conservan lo que protegen.

## Terminado significa

- `cargo fmt --check`, `cargo clippy` y `cargo test` pasan en todo el workspace.
- Capturas del juego a 960×540 y en pantalla completa: línea válida, error, resultado y NAVI callada, comparadas con las imágenes, con las diferencias explicadas.
- Se actualizan [hacker-mode](../../03-systems/hacker-mode.md) y el CHANGELOG.

## Decisión

Registrada como [D-203](../../07-audit/decision-log.md#d-203).
