# Elementos múltiples y `div` sin material — diseño

> Estado: aprobado por Horacio, registrado como [D-139](../../07-audit/decision-log.md#d-139); ejecutado; la presentación (borde, fila `html:`, costo, línea libre) la ajustan [D-140](../../07-audit/decision-log.md#d-140) y [D-141](../../07-audit/decision-log.md#d-141) · Tercera pieza de S3 · Cambia [D-138](../../07-audit/decision-log.md#d-138) · Rama `feat/s3-multi-elements`, que sale de `feat/s3-button-editor`.

## Qué y por qué

El jugador puede crear **tantos elementos como quiera, mientras tenga los recursos**: botones, y ahora `div` sin material. Nada se reemplaza ni se borra: lo creado queda en el mundo donde se creó, hasta que algo lo recoja, lo rompa o le pase algo (todavía no existe nada de eso). Si dos botones quedan uno encima del otro, es problema del jugador.

Esto sustituye la regla de [D-138](../../07-audit/decision-log.md#d-138) «un único botón; reemplazarlo es gratis». Motivo (Horacio): la creación tiene que sentirse como construir, y equivocarse tiene que costar algo.

## Alcance

**Entra**
- Cada `Ctrl+Enter` válido crea un elemento **nuevo**; el anterior queda.
- Un `id` equivocado cuesta como cualquier creación: **1 de Energy**. Corregirlo es crear otro botón (otro Energy); el equivocado queda en el mundo.
- `div` sin material: el parser lo acepta (hoy `Unsupported`). Es **estructura sin cuerpo** ([editor-grammar](../../05-technical/editor-grammar.md#construir-con-materiales), V-6): se ve, se escanea, **se atraviesa**, y **no cuesta Energy** (un `div` suelto no la consume). Atributos admitidos: los mismos que el botón (`id`, `class`, `type`, `data-*`); `data-material` sigue sin efecto.
- **Apilado:** todo elemento creado se apoya en lo primero que tenga debajo, sea un sólido del mundo **o cualquier elemento creado**. Los `div` se apilan entre sí aunque no sean sólidos; por eso no sirven para subirse (el jugador los atraviesa), pero se ven apilados.
- `E` pulsa **un solo botón** dentro de 80 px (`PRESS_RADIUS`): el más cercano **en horizontal** y, con la misma distancia (una pila de botones), **el más reciente**. No se mide la altura, porque los apilados quedan a distinta altura y el jugador los atraviesa; con la distancia normal, tras dos errores `E` pulsaba un botón viejo (hallazgo de la revisión final).

**No entra:** borrar, recoger o romper elementos; `data-material`, inventario, solidez heredada de un contenedor ([D-100](../../07-audit/decision-log.md#d-100)); tope de elementos (queda en la pregunta Q-123); texto dibujado; recarga de Energy; CSS.

## Reglas que cambian respecto de [D-138](../../07-audit/decision-log.md#d-138)

| Antes ([D-138](../../07-audit/decision-log.md#d-138)) | Ahora |
|---|---|
| Un único botón del jugador | Los que quiera |
| Reemplazarlo es gratis | No se reemplaza; cada creación de botón cuesta 1 |
| Corregir el `id` = reemplazar en su sitio | Corregir el `id` = crear otro botón; el viejo queda |
| La Energy del camino S3 termina en 9 | Termina en 8 si el jugador se equivoca una vez |
| Una línea = un solo elemento (otro → «dos elementos») | Igual: una línea, un elemento. Más de uno por línea sigue siendo error (regla de la grilla; no se toca) |

## Cómo se ve para el jugador

`<div>` → aparece un borde menta brillante y translúcido de 48×48 px (provisional; el botón mide 40×20) con el cuerpo casi invisible, delante del jugador y apoyado. Si es el objeto marcado, el borde se enciende; el Scanner no le pone su contorno de relleno ([D-140](../../07-audit/decision-log.md#d-140)). Pasa a través. Resultado `Applied (sin costo)`, Energy sin cambio.
`<button id="light-btn">Luz</button>` → como hoy, cuesta 1, y ahora no borra otro botón.
`<div>` y `<button>` en el mismo lugar: el segundo se apoya encima del primero.

## Aproximaciones consideradas

1. **Entidad única parametrizada** (recomendada): un componente `Created { tag }` para todo lo que crea el jugador; botón y `div` solo difieren en tamaño/color/solidez/costo. Apilado y selección salen de una sola regla. Costo: tocar la lógica de botón existente.
2. **Un tipo por etiqueta** (`CreatedButton`, `CreatedDiv`): menos cambio hoy, pero duplica el apilado y la colocación y se encarece con `p`, `span`, `h1`.
3. **Solo ampliar el botón y dejar el `div` para después**: separa riesgos pero dos entregas para repetir las reglas de apilado.

Elijo la 1: cada etiqueta nueva futura (`p`, `span`) entra como una fila de una tabla.

## Llamadas que hago yo (provisionales)
- `div` de 48×48 px (el botón mide 40×20); borde propio brillante y cuerpo casi invisible; el Scanner no le pone contorno de relleno ([D-140](../../07-audit/decision-log.md#d-140)).
- Apilado: el elemento nuevo se apoya en la **cara superior más alta** entre sólidos y elementos creados bajo su ancho; el jugador ya no se apoya en lo creado (los `div` no son sólidos; los botones tampoco lo eran).
- `E` elige un solo botón (más cercano en horizontal; empate: el más reciente) y emite una sola `ControlPressed`.
- Sin tope ni límite de Energy por `div`; el riesgo de saturar la sala queda en **Q-123** y se revisa contra `game-breaking-risks.md`.

## Riesgos
- Sin borrar, un error o un exceso quedan visibles para siempre. Aceptado por Horacio; el reinicio de sala ([D-016](../../07-audit/decision-log.md#d-016)) sigue siendo la salida diegética cuando exista en el prototipo.
- Con Energy base 10 y sin recarga, en el prototipo solo hay 10 botones. Es provisional hasta la Energy real (frente de Arturo).
- `div` gratis y sin tope: puede crecer sin límite. Q-123.
