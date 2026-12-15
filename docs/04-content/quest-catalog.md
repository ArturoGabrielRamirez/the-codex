# Catálogo de quests semilla

> Estado: `PROPUESTA` — son **semillas de contenido**, no una lista cerrada [00 §12] · Fuentes: [00 §12], [02 §4–§6]

## Catálogo

| ID | Quest | Mundo | Concepto | Aprendizaje / posibles soluciones | Estado de diseño | Alertas |
|---|---|---|---|---|---|---|
| Q-HTML-01 | **Missing Button** | W1 | `button` | Crear un control que active un mecanismo. | Semilla | [curriculum-html](../02-pedagogy/curriculum-html.md#notas-de-auditoría): un `button` no hace nada sin JS |
| Q-HTML-02 | **Broken Connection** | W1 | `a` (anchor) | Restablecer una conexión entre zonas/documentos. | Semilla | ¿El `a` es un teletransporte? ¿Puede crearse a cualquier sala? → [R-01](../07-audit/game-breaking-risks.md#r-01) |
| Q-HTML-03 | **Forgotten Memories** | W1 | `img` | Insertar/revelar imágenes que contienen pistas o recuerdos. | Semilla | ¿De dónde salen los `src`? (assets descubiertos) |
| Q-HTML-04 | **Container** | W1 | `div`, jerarquía | Agrupar objetos y comprender anidación. | Semilla | [C-02](../07-audit/contradictions.md#c-02) |
| Q-CSS-01 | **Growing Bridge** | W2 | `width` / `height` | Ajustar dimensiones visuales de una estructura. | Semilla | 🔴 [C-01](../07-audit/contradictions.md#c-01) |
| Q-CSS-02 | **Alignment Problem** | W2 | Flexbox | Organizar elementos dentro de un contenedor. | Semilla | 🔴 [C-01](../07-audit/contradictions.md#c-01) |
| Q-CSS-03 | **Grid Temple** | W2 | CSS Grid | Distribuir piezas en una cuadrícula. | Semilla | 🔴 [C-01](../07-audit/contradictions.md#c-01) |
| Q-JS-01 | **Energy Core** | W3 | Variables y operadores | Administrar energía como estado. | Semilla | [C-07](../07-audit/contradictions.md#c-07) |
| Q-JS-02 | **Reactive Button** | W3 | Eventos | Responder a una interacción. | Semilla | Buen cierre de Missing Button (el botón de W1 ahora tiene comportamiento) |
| Q-JS-03 | **Intelligent Gate** | W3 | Condicionales | Evaluar condiciones antes de abrir. | Semilla | [R-02](../07-audit/game-breaking-risks.md#r-02): `gate.open = true` lo trivializa |
| Q-JS-04 | **Repeating Machine** | W3 | Loops | Ejecutar una secuencia repetida. | Semilla | [R-07](../07-audit/game-breaking-risks.md#r-07), [R-14](../07-audit/game-breaking-risks.md#r-14) |
| Q-JS-05 | **Inventory** | W3 | Arrays | Representar una colección de objetos. | Semilla | ¿Existe un inventario del jugador? [G-16](../07-audit/gaps.md#g-16) |
| Q-JS-06 | **Guardian** | W3 | Funciones | Encapsular acciones reutilizables. | Semilla | — |
| Q-SYS-01 | **Unbreakable Floor** | Transversal | Inspección + hacking | Encontrar una solución no predeterminada para atravesar un obstáculo. | **Desarrollada** → [quests/unbreakable-floor.md](quests/unbreakable-floor.md) | [C-10](../07-audit/contradictions.md#c-10) |
| Q-SYN-01 | **Energy Reactor** | W4 | Síntesis | Construir un panel y activar un reactor combinando HTML, CSS y JS. | Semilla | — |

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
