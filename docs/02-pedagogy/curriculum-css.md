# Currículo CSS — The Appearance

> Estado: `PROPUESTA` · Fuentes: [02 §5], [00 §6, §12]

**CSS enseña cómo se presenta y organiza visualmente el contenido.** El mundo interpreta estilos como cambios de **renderizado o layout**, sin confundirlos con alteraciones físicas de materiales.

> **Regla técnica (FIRME, [D-004](../07-audit/decision-log.md))**: CSS **no** es una API para alterar dureza, temperatura o composición física. Si CSS afecta la representación de una roca, cambia su presentación; para modificar dureza o destructibilidad se necesita una interfaz de comportamiento, normalmente expuesta a JavaScript. [00 §6]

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

## Notas de auditoría

- 🔴 **Contradicción central**: Growing Bridge, Alignment Problem y Grid Temple solo tienen sentido si el layout CSS afecta dónde puede pararse el jugador. Eso choca con la regla técnica de arriba y con la lección de Unbreakable Floor ("un cambio visual no necesariamente altera colisiones"). Ver [C-01](../07-audit/contradictions.md#c-01) y [Q-06](../07-audit/open-questions.md).
- ⚠️ Nota técnica a favor de una resolución intermedia: en la web real, CSS **sí** cambia geometría (layout: tamaño y posición de cajas), lo que no cambia es el **material**. `transform` en cambio no afecta el layout (es puramente visual). Esa distinción real puede ser la regla del juego.
- ⚠️ `:hover` y media queries presuponen un **puntero** y un **viewport**. En un plataformero hay que definir sus equivalentes ("el jugador está encima", "tamaño de la sala/contenedor"). Ver [C-15](../07-audit/contradictions.md#c-15).
- ⚠️ Riesgos de bypass si CSS afecta colisión: `width: 9999px`, `display: none` sobre muros, `position` para mover obstáculos — [R-12](../07-audit/game-breaking-risks.md#r-12).
- Faltan conceptos clave: **cascada/especificidad**, `visibility` vs `display: none`, `opacity`, `z-index`, unidades (`px`, `%`, `em`), `box-sizing`. Especialmente `display: none` vs `visibility: hidden` es un excelente puzzle (uno libera espacio de layout, el otro no).
