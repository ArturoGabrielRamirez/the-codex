# Editor y experiencia de autoría

> Estado: `PROPUESTA` — gramática en borrador: [editor-grammar](editor-grammar.md) · Fuentes: [05 §8], [02 §1, §2], [00 §17]

## Evolución del editor

Selección y **bloques guiados** → **fragmentos de código** → **escritura libre**. El jugador no necesita acceso a todas las capacidades del runtime desde el comienzo. Se alinea con la [escalera A–F](../02-pedagogy/philosophy.md#escalera-de-interacción-con-código).

## Conexión código ↔ mundo

- Seleccionar una **línea** → resaltar el **objeto afectado**.
- Seleccionar un **objeto** → mostrar las **reglas que lo modifican**.
- Aplicar un cambio → **comparación antes/después**.

## Decisión abierta declarada en la fuente [00 §17]

¿El editor representa:
- (a) **código real completo**,
- (b) un **subconjunto seguro** de código real, o
- (c) una **progresión desde bloques/guiado hacia código libre**?

Subconjunto real con progresión ([D-009](../07-audit/decision-log.md#d-009)).

## Código real + extensiones del juego ([D-009](../07-audit/decision-log.md#d-009))

Propuesta: todo lo que el jugador escribe es **sintaxis real** de HTML, CSS y JS, y lo que se aprende funciona igual en un navegador. Lo exclusivo del juego existe, pero vive en un espacio **separado y con nombre propio**, igual que un navegador agrega `document` y `window` encima de JavaScript.

| Tipo | Ejemplo | ¿Funciona en un navegador? | Marca en The Codex |
|---|---|---|---|
| Real | `<button id="door-btn">`, `.bridge { width: 200px }`, `if`, `addEventListener` | Sí | 🌐 Web real |
| Del juego | `world.getObject("STONE_042")`, `wall.setProperty("hardness", 40)`, `world.spawn("water")` | ❌ No | 🎮 Solo en THE CODEX |

Regla: **nada del juego se disfraza de real**. Nunca inventar una propiedad CSS falsa (`hardness: 0;` en CSS); lo físico siempre va por `world.*`.

## Persistencia del código

> `FIRME` [D-075](../07-audit/decision-log.md#d-075)

- Lo que el jugador escribe en una sala **queda en esa sala** mientras el tramo exista.
- Al **regenerarse el tramo** (muerte, nueva visita desde el hub) la sala vuelve a su estado original.
- **Recetas**: el jugador puede guardar fragmentos de código en The Codex y reutilizarlos, pero tiene que **pegarlos y adaptarlos** a cada sala (los IDs, propiedades y contexto cambian). No hay soluciones automáticas globales. Bloqueadas en los Mastery ([D-080](../07-audit/decision-log.md#d-080)).

## Pendiente

- Gramática exacta por mundo (qué tags, propiedades y construcciones JS existen en cada etapa) — [G-06](../07-audit/gaps.md#g-06)
- ¿Dónde vive el código? ¿Un archivo global por sala, por objeto, o un "documento" del mundo entero que el jugador ve como HTML + CSS + JS?
- Input: ¿teclado obligatorio? ¿soporte gamepad en etapas A–C? — [G-02](../07-audit/gaps.md#g-02)
- Autocompletado, resaltado de sintaxis y mensajes de error en lenguaje del jugador.
