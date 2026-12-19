# Currículo CSS — The Appearance

> Estado: `PROPUESTA` · Fuentes: [02 §5], [00 §6, §12]

**CSS enseña cómo se presenta y organiza visualmente el contenido.** El mundo interpreta estilos como cambios de **renderizado o layout**, sin confundirlos con alteraciones físicas de materiales.

> **Regla técnica (FIRME, [D-004](../07-audit/decision-log.md#d-004))**: CSS **no** es una API para alterar dureza, temperatura o composición física. Si CSS afecta la representación de una roca, cambia su presentación; para modificar dureza o destructibilidad se necesita una interfaz de comportamiento, normalmente expuesta a JavaScript. [00 §6]

## Conceptos

| Concepto | Aprendizaje | Aplicación jugable | Quest semilla |
|---|---|---|---|
| Selectors | Seleccionar elementos por tipo, clase o ID. | Apuntar a componentes específicos. | — |
| `color` / `background` | Cambiar color de texto y fondo. | Alterar señales visuales, superficies o paneles. | — |
| `width` / `height` | Controlar dimensiones de caja. | Ajustar tamaño visual de plataformas o estructuras compatibles. | Growing Bridge |
| `margin` / `padding` | Espacio exterior e interior. | Separar elementos o crear espacio dentro de contenedores. | — |
| `display: block` | Comportamiento de caja y flujo. | Cambiar cómo ocupa espacio un elemento. | — |
| `flex` | Distribución flexible en un eje principal. | Alinear piezas dentro de un contenedor. | Alignment Problem |
| `grid` | Distribución en filas y columnas. | Resolver templos o paneles cuadriculados. | Grid Temple |
| `position` | Posicionamiento y contexto de ubicación. | Superponer o ubicar capas visuales. | — |
| `:hover` | Estado ante puntero o interacción equivalente. | Mostrar una pista o reacción visual. | — |
| `transform` | Transformaciones visuales. | Rotar, escalar o trasladar elementos renderizados. | — |
| media queries | Reglas condicionales según características del viewport. | Adaptar paneles o estructuras a espacios variables. | — |

## Aplicación al diseño

El layout cambia la colisión solo de `LayoutBound`. La materia no cambia y `transform` es visual en el juego ([D-011](../07-audit/decision-log.md#d-011)). La posición del avatar como `:hover` y el tema oscuro como noche son convenciones de THE CODEX, no propiedades físicas de CSS ([D-077](../07-audit/decision-log.md#d-077), [D-097](../07-audit/decision-log.md#d-097)).

Ver [niveles del currículo](philosophy.md) para separar los esenciales de las opciones y los secretos ([D-118](../07-audit/decision-log.md#d-118)).
