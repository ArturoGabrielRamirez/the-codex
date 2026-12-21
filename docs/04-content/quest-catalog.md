# Catálogo de quests semilla

> Estado: `PROPUESTA` — son **semillas de contenido**, no una lista cerrada [00 §12] · Fuentes: [00 §12], [02 §4–§6]

## Catálogo

| ID | Quest | Mundo | Concepto | Aprendizaje / posibles soluciones | Estado de diseño | Alertas |
|---|---|---|---|---|---|---|
| Q-HTML-01 | **Missing Button** | W1 | `button` | Crear un control que active un mecanismo. | Semilla | [curriculum-html](../02-pedagogy/curriculum-html.md#aplicación-al-diseño): un `button` no hace nada sin JS |
| Q-HTML-02 | [Broken Connection](quests/broken-connection.md) | W1 | `href` | Llegar al Archivo y poder regresar. | Propuesta de mesa | R-09, R-49 |
| Q-HTML-03 | **Forgotten Memories** | W1 | `img` | Insertar/revelar imágenes que contienen pistas o recuerdos. | Semilla | ¿De dónde salen los `src`? (assets descubiertos) |
| Q-HTML-04 | **Container** | W1 | `div`, jerarquía | Agrupar objetos y comprender anidación. | Semilla | [C-02](../07-audit/contradictions.md#c-02) |
| Q-CSS-01 | [Growing Bridge](quests/growing-bridge.md) | W2 | Selectores y `width` | Alcanzar el balcón sin abrir otro camino por accidente. | Propuesta de mesa | Q-118 |
| Q-CSS-02 | **Alignment Problem** | W2 | Flexbox | Organizar elementos dentro de un contenedor. | Semilla | Solo `LayoutBound` ([D-011](../07-audit/decision-log.md#d-011)) |
| Q-CSS-03 | **Grid Temple** | W2 | CSS Grid | Distribuir piezas en una cuadrícula. | Semilla | Solo `LayoutBound` ([D-011](../07-audit/decision-log.md#d-011)) |
| Q-JS-01 | **Energy Core** | W3 | Variables y operadores | Administrar energía como estado. | Semilla | [C-07](../07-audit/contradictions.md#c-07) |
| Q-JS-02 | **Reactive Button** | W3 | Eventos | Responder a una interacción. | Semilla | Buen cierre de Missing Button (el botón de W1 ahora tiene comportamiento) |
| Q-JS-03 | **Intelligent Gate** | W3 | Condicionales | Evaluar condiciones antes de abrir. | Semilla | [R-02](../07-audit/game-breaking-risks.md#r-02): `gate.open = true` lo trivializa |
| Q-JS-04 | **Repeating Machine** | W3 | Loops | Ejecutar una secuencia repetida. | Semilla | [R-07](../07-audit/game-breaking-risks.md#r-07), [R-14](../07-audit/game-breaking-risks.md#r-14) |
| Q-JS-05 | **Inventory** | W3 | Arrays | Representar una colección de objetos. | Semilla | ¿Existe un inventario del jugador? [G-16](../07-audit/gaps.md#g-16) |
| Q-JS-06 | **Guardian** | W3 | Funciones | Encapsular acciones reutilizables. | Semilla | — |
| Q-JS-07 | [The Way Home](quests/the-way-home.md) | W3 → W1 | Eventos | Volver al Archivo y salir por el arco superior. | Propuesta de mesa | Q-119, Q-120 |
| Q-SYS-01 | Unbreakable Floor | W3 | Inspección y materiales | Superar la pared por una ruta propia. | [Desarrollada](quests/unbreakable-floor.md) | Fuera de la slice ([D-093](../07-audit/decision-log.md#d-093)) |
| Q-SYN-01 | **Energy Reactor** | W4 | Síntesis | Construir un panel y activar un reactor combinando HTML, CSS y JS. | Semilla | — |

## Archivo de rutas: prueba en papel

`PROPUESTA` fuera de la slice. Recorrer cada ficha en solitario sin Tokens. Mostrar solo el croquis y la situación, guardar los resultados previstos hasta que el jugador diga qué espera. Usar una ficha por intento:

| Sala y posición | Vida, Energy e inventario | Pasos transitables y criatura | Hipótesis y acción | Predicción | Observación real | Pérdida y segundo intento |
|---|---|---|---|---|---|---|
| | | | | | Sin playtest | |

**Control previo:** en la [compuerta](../06-production/vertical-slice-spec.md), después de encender la luz, crear `gatebtn` en vez de `gate-btn`. Aparece el botón, pero al pulsar no abre. Corregir el `id` o resolver por fuego, bloque débil o escalera. Si se corta la gotera y arde la madera seca, el humo interrumpe la visión de Naranjoso; al disiparse puede volver a perseguir. Una patada lo daña y lo desvía, y puede eliminarlo ([D-189](../07-audit/decision-log.md#d-189)); la sala se reinicia al morir. No agregar enlaces editables, JS ni adaptación de NULL aquí.

**Preguntas para revisar:** ¿qué cambió realmente al editar el enlace? ¿Por qué llegó la criatura al rellano y qué probarías ahora? ¿Qué pista permite reconocer la adaptación posterior? Las fichas predicen consecuencias; sin sesiones observadas no se puede concluir nada sobre diversión o balance.

## Conceptos del currículo sin quest asignada

- **HTML**: `h1`/`p`, `input`, `label`, `ul`/`li`, `form`, `section`.
- **CSS**: selectores, `color`/`background`, `margin`/`padding`, `display`, `position`, `:hover`, `transform`, media queries.
- **JS**: objetos, DOM, timers/async.
- **World 0**: no tiene quests listadas (solo objetivos de diseño en [world-structure](../01-narrative/world-structure.md#world-0--the-awakening-prólogo-01-3)).

## Plantilla para nuevas quests

Toda quest nueva se documenta en `04-content/quests/<slug>.md` con:

```markdown
# <Nombre>
> Estado · Mundo · Conceptos · Fuentes
## Situación (lo que ve el jugador, sin revelar la solución)
## Objetivo verificable (condición de estado que el motor evalúa)
## Entidades involucradas (id, type, properties, capabilities)
## Rutas de solución (mínimo 3 para quests abiertas) — conocimiento usado — qué aprende
## Consecuencias colaterales posibles
## Protecciones anti-softlock / anti-trivialización
## Ruta manual sin Tokens
## Fase del ciclo (Discovery…Unlock) y etapa de la escalera (A–F)
## Unlock (qué gana)
```
