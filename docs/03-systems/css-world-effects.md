# Qué puede afectar CSS en el mundo

> Estado: `PROPUESTA` — amplía [Q-06](../07-audit/open-questions.md#q-06) · Respeta [D-004](../07-audit/decision-log.md#d-004)

## Regla general propuesta

> **CSS afecta todo lo que *lee presentación o layout*, y nada que dependa del *material*.**

Quién "lee" presentación/layout en el juego:

1. **El renderizado** (lo que ve el jugador).
2. **El sistema de colisión de entidades `LayoutBound`** (paneles, andamios, plataformas de interfaz).
3. **Dispositivos del mundo diseñados para leer presentación**: sensores de color, cámaras, detectores de luz, enemigos que "ven".

Quién **no** lo lee nunca: dureza, temperatura, combustibilidad, conductividad, peso, salud. Eso es material → simulación o World API.

Esto es fiel a la web real: CSS cambia **cómo se ve y dónde está cada caja**, nunca de qué está hecha.

## Catálogo de efectos

| Propiedad CSS | Efecto en el mundo | Ejemplo de puzzle | Riesgo / límite |
|---|---|---|---|
| `color`, `background-color` | Visual + **sensores de color** | Un sensor abre la compuerta si el panel está en verde | Solo dispositivos marcados leen color |
| `color` sobre texto | Revela/oculta **mensajes** | Cartel con texto del mismo color que el fondo: secreto legible con CSS (**elemento dormido**) | Ninguno |
| `font-size` | Hace legible un texto diminuto | Inscripción microscópica con una pista | Ninguno |
| `width` / `height` | Tamaño de la caja → colisión si es `LayoutBound` | *Growing Bridge* | Topes por contenedor (`max-width` diegético) — [R-12](../07-audit/game-breaking-risks.md#r-12) |
| `margin` / `padding` | Separación entre cajas → abre huecos o crea escalones | Separar dos bloques para pasar entre ellos | El contenedor limita el espacio total |
| `display: none` | **Quita** el elemento del layout y de la colisión | Una barrera de interfaz desaparece | Objetos críticos/protegidos no se pueden ocultar — [R-09](../07-audit/game-breaking-risks.md#r-09) |
| `visibility: hidden` | **Invisible pero sigue sólido** (ocupa su espacio) | Plataformas invisibles; caminos ocultos que ya estaban ahí | Excelente puzzle de contraste con `display: none` |
| `opacity` | Transparencia visual | Ver a través de un panel lo que hay detrás | No deja pasar luz/materia (eso sería física) |
| `display: flex` / `grid`, `order`, `gap`, `justify-content`, `align-items` | Reordena y alinea hijos de un contenedor → cambia dónde están las plataformas | *Alignment Problem*, *Grid Temple*; armar una escalera con bloques sueltos | Solo contenedores con `LayoutContainer` |
| `position` (`relative`, `absolute`) | Mueve la caja dentro de su contenedor | Subir una plataforma unos píxeles | Nunca fuera de la sala; `fixed` no disponible |
| `z-index` | Orden de capas: qué tapa a qué | Traer un panel al frente para poder interactuar con él | Definir si las capas afectan colisión (propuesta: no) |
| `overflow` | Recorta o deja salir contenido de un contenedor | Un contenedor con `overflow: hidden` oculta una plataforma; con `visible` la deja asomar | — |
| `transform` (`rotate`, `scale`, `translate`) | **Solo visual**, no cambia layout ni colisión (como en la web) | Enseñanza: rotar una rampa no la hace caminable → hay que cambiar el layout | Lección clave de la diferencia visual vs. layout |
| `transition` / `@keyframes` / `animation` | **Plataformas móviles**, puertas que se deslizan, ciclos | Sincronizar una plataforma animada para cruzar un abismo | Solo `LayoutBound` transmite movimiento al jugador; duración mínima |
| `:hover` | El jugador está **encima o al lado** del objeto ([D-077](../07-audit/decision-log.md#d-077)) | Plataformas que reaccionan al pisarlas; paneles que revelan pistas al acercarse | W2 |
| `:focus` / `:active` | Estado al interactuar con un control | Botón que cambia al pulsarlo | — |
| media queries | Reglas según el **tamaño de la sala/contenedor** (no la pantalla real) y el **estado del mundo** (noche, poca Energy) ([D-077](../07-audit/decision-log.md#d-077)) | **Paredes que se cierran**: cuando el ancho baja de cierto valor se activa tu `@media (max-width: …)` y la estructura se reorganiza (una plataforma se vuelve escalera, un hueco se abre) | W2–W4 |
| Selectores, cascada, especificidad | Qué regla gana cuando varias apuntan al mismo objeto | NULL deja reglas propias con más especificidad; el jugador tiene que superarlas | Gran mecánica para *The Shapeshifter* y NULL |

## Qué CSS **nunca** hace

- Cambiar dureza, temperatura, peso, combustibilidad, conductividad o salud.
- Afectar celdas de materia simulada (agua, arena, roca de la grilla).
- Mover al jugador directamente.
- Afectar objetos de otra sala.

## Pendientes derivados

- ¿Qué entidades son `LayoutBound`? Propuesta: todo lo que es "interfaz/estructura" del mundo (paneles, andamios, puentes de datos); nunca la roca o el terreno natural.
- ¿El color también lo leen los **enemigos** (camuflaje)? Interesante, pero agrega complejidad: decidir más adelante.
- Topes de valores (rangos) → ver [property-permissions](property-permissions.md).
