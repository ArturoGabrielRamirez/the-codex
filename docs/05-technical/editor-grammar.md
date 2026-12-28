# Gramática del editor por mundo

> Estado: `PROPUESTA` (borrador completo para revisar) · Resuelve [G-06](../07-audit/gaps.md#g-06) · Base: [D-009](../07-audit/decision-log.md#d-009) (código real + `world.*` aparte), [D-075](../07-audit/decision-log.md#d-075), [D-084](../07-audit/decision-log.md#d-084), [D-085](../07-audit/decision-log.md#d-085)

## Principios

1. **Sintaxis real**: todo lo que se escribe es HTML, CSS o JS válido y funciona igual en un navegador, salvo lo que está bajo `world.*` ([D-009](../07-audit/decision-log.md#d-009)).
2. **Subconjunto que crece**: cada mundo **agrega** gramática; nada se quita.
3. **Fuera del subconjunto ≠ error**: lo real que todavía no se habilitó devuelve `Unsupported` con un mensaje del tipo "todavía no sabés cómo funciona esto" (nunca `SyntaxError`, porque el código es válido).
4. **El modo del editor también progresa** ([escalera A–F](../02-pedagogy/philosophy.md#escalera-de-interacción-con-código)): bloques guiados → completar fragmentos → escritura libre. Cada concepto nuevo empieza guiado aunque el jugador ya escriba libre en los anteriores.
5. **Sala = documento** ([D-010](../07-audit/decision-log.md#d-010)): el código siempre actúa sobre el documento de la sala actual.

## Resumen por mundo

| Mundo | Lenguaje nuevo | Modo de editor inicial | Herramienta de Hacker Mode |
|---|---|---|---|
| W0 | — (solo inspección) | — | Scanner |
| W1 | HTML | Bloques → completar → libre | HTML Access |
| W2 | CSS | Bloques → completar → libre | CSS Override |
| W3 | JavaScript | Completar → libre | JS Injection |
| W4 | Todo + avanzado | Libre | Root Access ([D-076](../07-audit/decision-log.md#d-076)) |

## World 0 — solo inspección

- Scanner: ver `id`, `type`, `class`, propiedades visibles y capacidades. Lo que requiere herramientas futuras se ve `???` ([D-090](../07-audit/decision-log.md#d-090)).
- El jugador **lee** HTML de los objetos (vista de solo lectura): primera exposición a la sintaxis sin tener que escribirla.

## World 1 — HTML

### Elementos habilitados (en orden de aparición)

| Grupo | Elementos | Qué hacen en el mundo |
|---|---|---|
| Contenedores | `div`, `section`, `span` | Agrupan objetos; un contenedor con `Solid` es una plataforma o estructura |
| Texto | `h1`–`h3`, `p` | Carteles, mensajes, señales; los de NAVI/NULL son inspeccionables |
| Interacción | `button` | Activa mecanismos que ya tienen su listener ([D-008](../07-audit/decision-log.md#d-008)) |
| Conexión | `a` | Repara conexiones entre salas (sitemap, [D-010](../07-audit/decision-log.md#d-010)) |
| Medios | `img` | Revela imágenes/recuerdos (`src` apunta a recursos existentes del mundo) |
| Listas | `ul`, `ol`, `li` | `ol` = secuencias (el orden importa); `ul` = conjuntos |
| Formularios | `input`, `label`, `form` | Terminales que piden datos |

### Atributos habilitados

`id`, `class`, `href`, `src`, `alt`, `type` (en `input`/`button`), `for`, `value`, `hidden`, `data-*`.

### No habilitados en W1

`<style>`, `style="…"`, `<script>`, `on…="…"` (atributos de evento) → `Unsupported` hasta W2/W3. Cualquier etiqueta fuera de la lista → `Unsupported`.

### Límites

| Límite | Valor | Al superarlo |
|---|---|---|
| Nodos por sala | **Sin tope de diseño** ([D-100](../07-audit/decision-log.md#d-100)); solo un límite técnico alto e invisible de rendimiento | `Overloaded` |
| Profundidad de anidamiento | 8 niveles (legibilidad) | `Denied` |
| Clonar | Copia estructura y estilo, no contenido ([D-088](../07-audit/decision-log.md#d-088)) | — |

### Construir con materiales

> [D-099](../07-audit/decision-log.md#d-099), [D-100](../07-audit/decision-log.md#d-100): saber el código no alcanza; lo físico siempre cuesta algo.

| Cómo lo creás | Qué es en el mundo | Qué consume |
|---|---|---|
| `<div>` dentro de un contenedor (andamio, estante, grilla) | Hereda la solidez del contenedor | Energy (poca) |
| `<div>` suelto en el aire | Solo estructura, no sólido | Nada |
| Texto: `h1`–`h3`, `p`, `label`, `ul`/`ol`/`li`, `span` | Información | Nada ([D-102](../07-audit/decision-log.md#d-102)) |
| Interactivos: `button`, `a`, `input` | Un **objeto** que aparece en el mundo y se puede usar | **Poca Energy** ([D-102](../07-audit/decision-log.md#d-102)) |
| `<div data-material="wood">` | **Objeto de madera** con sus propiedades ([materials-matrix](../03-systems/materials-matrix.md)): sólido, hueco (flota), arde y se moja ([D-175](../07-audit/decision-log.md#d-175)) | 3 de Energy y 1 madera del inventario ([D-181](../07-audit/decision-log.md#d-181)); sin madera, `Denied`: «No tenés madera.» |
| `<div data-material="stone">` | **Objeto de piedra**: sólido, se hunde, no se rompe a patadas ([D-183](../07-audit/decision-log.md#d-183)) | 3 de Energy y 1 piedra del inventario; sin piedra, `Denied`: «No tenés piedra.» |
| `<div data-material="metal">`, `"glass"`… | Objeto de ese material, después de la slice; el editor lo rechaza | Ese material |
| `<div data-material="water">` / `"sand"` / `"ash"` | **Se derrama** en la simulación y el `div` desaparece ([D-147](../07-audit/decision-log.md#d-147)); la ceniza flota en el agua ([D-182](../07-audit/decision-log.md#d-182)) | 3 de Energy y hasta 256 gotas del recipiente **en la mano**: el frasco (agua) o la bolsa (arena, ceniza), un tercio del recipiente. Con menos, derrama lo que haya ([D-181](../07-audit/decision-log.md#d-181)). Se descuenta solo lo que el mundo llega a derramar. Sin ese material en la mano, `Denied`: «Necesitás agua en el frasco.», «Necesitás arena en la bolsa.» o «Necesitás ceniza en la bolsa.» |

`data-*` es un atributo **real** de HTML, así que la sintaxis sigue siendo válida en un navegador ([D-009](../07-audit/decision-log.md#d-009)). Lo que se construye con material se recupera **rompiéndolo** y devuelve como máximo el material usado, nunca la Energy ([D-098](../07-audit/decision-log.md#d-098), [D-103](../07-audit/decision-log.md#d-103), [D-181](../07-audit/decision-log.md#d-181)); lo derramado se vuelve a juntar con el frasco o la bolsa.

Si una sala **exige** construir algo para salir, el validador garantiza que el costo sea alcanzable ([R-53](../07-audit/game-breaking-risks.md#r-53)).

## World 2 — CSS

### Selectores

Tipo (`div`), clase (`.puente`), id (`#gate-03`), descendiente (`a b`), hijo (`a > b`), agrupación (`a, b`), `:hover` ([D-077](../07-audit/decision-log.md#d-077)), `:first-child`/`:last-child`, `:not()` (tardío en W2). La **cascada y la especificidad son reales**: los estilos de NULL compiten con los del jugador por especificidad ([css-world-effects](../03-systems/css-world-effects.md)).

### Propiedades por bloque

| Bloque | Propiedades |
|---|---|
| Color | `color`, `background-color`, `border-color`, `opacity` |
| Caja | `width`, `height`, `min-*`, `max-*`, `margin`, `padding`, `border`, `box-sizing` |
| Flujo | `display` (`block`, `inline`, `none`, `flex`, `grid`), `visibility` |
| Posición | `position` (`static`, `relative`, `absolute`), `top`/`left`/`right`/`bottom`, `z-index` |
| Flex | `flex-direction`, `justify-content`, `align-items`, `gap`, `flex-wrap` |
| Grid | `grid-template-columns`, `grid-template-rows`, `grid-column`, `grid-row`, `gap` |
| Visual | `transform` (`translate`, `rotate`, `scale`): solo visual, **no mueve colisiones** |
| Movimiento | `transition`, `@keyframes` + `animation` (plataformas móviles, [D-011](../07-audit/decision-log.md#d-011)) |
| Condicional | `@media (max-width / min-width)` sobre el tamaño de la sala ([D-077](../07-audit/decision-log.md#d-077)) |

Unidades: `px` (1 px = 1 unidad de mundo), `%`, `em`, `rem`. `vw`/`vh` se refieren a la sala, no a la pantalla.

### Estado del mundo en CSS, sin inventar sintaxis

Decidido en [D-097](../07-audit/decision-log.md#d-097) (resuelve [C-22](../07-audit/contradictions.md#c-22)): todo es CSS real.

| Estado | Cómo lo escribe el jugador (CSS real) |
|---|---|
| Tamaño de la sala | `@media (max-width: 300px) { … }` |
| Noche | `@media (prefers-color-scheme: dark) { … }` |
| Otros estados (poca Energy, alarma, corrupción) | El juego pone **clases** en la raíz del documento: `.low-energy .puente { … }`, `.alarm #puerta { … }` |

### Límites

- Valores con topes por entidad (`LayoutBound`): p. ej. un puente puede ir de 40 a 400 px de ancho. Fuera de rango → se aplica el tope y el resultado lo dice.
- `!important` habilitado recién en W4 (NULL lo usa antes: el jugador lo ve y aprende qué hace).

### Más CSS real integrable al mundo ([D-101](../07-audit/decision-log.md#d-101))

| Feature (real) | Qué significa en el mundo | Ejemplo | Riesgo / regla | Mundo |
|---|---|---|---|---|
| `:active` | El jugador está **presionando** el objeto (mantener interactuar) | Una palanca que solo funciona mientras la sostenés | — | W2 |
| `:checked` | Un `input type="checkbox"` es un **interruptor**; su estado es estilable | Encender una luz cambia el estilo de toda la sala (`#luz:checked ~ .sala`) | — | W2 |
| `:empty` | Un contenedor **sin nada adentro** | Un estante vacío brilla para indicar qué falta | — | W2 |
| `:has()` | Selector "padre": el contenedor **reacciona a lo que tiene** | `.balanza:has(.piedra)` baja la plataforma | Potente: llega tarde (W4) | W4 |
| `:nth-child()` | Elegir elementos por **posición** | Activar cada tercera plataforma de una fila | — | W2 |
| Variables CSS `--x` y `var()` | El juego expone valores del mundo como variables: `--temperature`, `--energy` | `width: calc(var(--energy) * 2px)`: un puente que crece con tu Energy | El jugador las **lee**, nunca las escribe en el juego ([D-086](../07-audit/decision-log.md#d-086)) | W2 |
| `calc()` | Cálculos en valores | Puente del ancho exacto del hueco | — | W2 |
| `order` (flex/grid) | **Reordenar** piezas sin tocar el HTML | Reordenar plataformas para formar una escalera | — | W2 |
| `overflow: hidden` | Lo que sale del contenedor **no se ve** | Esconder un objeto tras el borde (sigue existiendo: no lo borra) | Solo visual: no quita colisión ([D-011](../07-audit/decision-log.md#d-011)) | W2 |
| `filter` (`brightness`, `blur`, `invert`) | Visual: ver mejor en salas oscuras, revelar mensajes ocultos | `filter: invert(1)` revela un texto escondido de NULL | Solo visual | W2 |
| `::before` / `::after` | Agregar decoración visual sin crear objetos | Marcar con un símbolo los objetos peligrosos | No crea objetos físicos | W2 |
| `pointer-events: none` | El objeto **no recibe interacción** del jugador | Desactivar un botón trampa de NULL | Solo interacción: **no** quita colisión ([R-12](../07-audit/game-breaking-risks.md#r-12)) | W2 |
| `aspect-ratio` | Mantener proporciones al cambiar tamaño | Una plataforma que crece sin deformarse | — | W2 |
| `writing-mode` | Cambiar la dirección del flujo | Una fila de bloques se vuelve **columna**: escalera | — | W4 |
| `@container` | Reglas según el tamaño de **un contenedor**, no de la sala | Cada habitación reacciona a sus propias paredes que se cierran | — | W4 |

## World 3 — JavaScript

### Lenguaje

| Grupo | Habilitado |
|---|---|
| Variables | `let`, `const` (`var` → `Unsupported` con explicación) |
| Tipos | number, string, boolean, `null`, `undefined`, arrays, objetos |
| Operadores | aritméticos, `===`/`!==` (`==` funciona pero NAVI advierte), lógicos, ternario |
| Control | `if`/`else`, `switch`, `for`, `while`, `for…of`, `break`, `continue` |
| Funciones | declaraciones, arrow functions, `return`, parámetros por defecto |
| Strings | template literals, `length`, `includes`, `toUpperCase`… |
| Arrays | `push`, `pop`, `length`, `includes`, `indexOf`, `forEach`, `map`, `filter`, `find` |
| Errores | `try`/`catch`, `throw` |
| Depuración | `console.log` (se ve en la consola del editor y sobre el objeto) |
| Tiempo | `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval` |
| DOM | `document.getElementById`, `querySelector(All)`, `addEventListener`, `removeEventListener`, `classList`, `style`, `textContent`, `createElement`, `appendChild`, `remove`, `cloneNode`, `setAttribute`/`getAttribute` |
| Juego | `world.*` ([world-api](world-api.md)) |

### Nunca habilitados (seguridad)

`eval`, `new Function`, `import`/`require`, `fetch`/red, `localStorage`, acceso a `window` fuera del documento de la sala, `Proxy`, modificar prototipos de objetos del juego ([runtime-security](runtime-security.md)).

### Presupuesto de ejecución ([D-085](../07-audit/decision-log.md#d-085))

| Recurso | Límite propuesto | Al superarlo |
|---|---|---|
| Operaciones por ejecución | 100 000 | `Overloaded` |
| Profundidad de llamadas | 64 | `Overloaded` |
| Timers activos por sala | 8 | `Denied` |
| Listeners activos por sala | 32 | `Denied` |
| Intervalo mínimo de `setInterval` | 100 ms de juego | Se ajusta al mínimo |
| Scripts activos a la vez | Según **Memory** ([D-022](../07-audit/decision-log.md#d-022)) | `Denied` |

El mundo está **pausado mientras se edita** ([D-007](../07-audit/decision-log.md#d-007)); los timers cuentan tiempo de juego, no tiempo real.

## World 4 — síntesis

Se agregan: `class`, `async`/`await` con `world.wait(ms)`, desestructuración, spread, `Object.keys`/`entries`, `reduce`, `!important`, container queries (`@container`), y Root Access ([D-076](../07-audit/decision-log.md#d-076)): `world.sudo(...)` y el acceso al código de NULL en el final.

## Notas de auditoría

- [C-22](../07-audit/contradictions.md#c-22): estado del mundo en media queries vs. no inventar CSS.
- Los números (límites y topes) son punto de partida: se ajustan en el spike S2 y en playtests.
