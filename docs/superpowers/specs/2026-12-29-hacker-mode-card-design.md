# Hacker Mode, etapa 2: tarjeta, nombres y conexiones (diseño)

> Estado: aprobado por Horacio ([D-206](../../07-audit/decision-log.md#d-206)) · [plan](../plans/2026-12-29-hacker-mode-card.md) · Frente B · Rama `feat/hacker-mode-visual` · Continúa la [etapa 1](2026-12-29-hacker-mode-console-design.md) · Fuentes: [encargo](../../00-overview/hacker-mode-options/brief-ia.md), [D-206](../../07-audit/decision-log.md#d-206)

## Intención

Que el código se lea **junto a la cosa que describe**, y que la relación entre un mecanismo y su control se vea en el mundo. Con esta etapa desaparece el panel de arriba a la derecha.

Valen los acuerdos de las tres etapas de la [etapa 1](2026-12-29-hacker-mode-console-design.md#acuerdos-para-las-tres-etapas). Es presentación: costos, resultados, alcance, pausa, creación y teclas quedan igual.

## Alcance

**Entra:** tarjeta del objeto elegido, etiquetas `escucha` y `evento` con sus líneas, nombres de los objetos al alcance, y el retiro del panel.

**No entra:** objetos hechos de código, transición, fondo y lluvia (etapa 3), ni el recuadro del lugar donde aparecerá un elemento.

## La tarjeta

Una sola, para el objeto elegido. Fondo casi negro, borde menta de 2 px y una línea hasta el objeto.

```text
┌──────────────────────────────┐
│ <div id="SKELETON_01"        │
│      class="hostile"         │
│      data-behavior="rebuild">│
│ </div>                       │
│ ──────────────────────────── │
│ material Hueso               │
│ dureza 4               1 de 5│
└───────────────┬──────────────┘
                ● objeto
```

- **HTML:** un atributo por renglón, con los colores de la línea de entrada. Un renglón que no entra en 34 caracteres se corta. A 18 px si el renglón más largo tiene hasta 28 caracteres; si no, a 16 px.
- **Datos:** `material`, `dureza` y, si hay, `script ???`, a 14 px.
- **Posición:** `1 de 5`, el orden de `↑ ↓`.
- Sin `HtmlSource`, muestra `id "…"`. El `id` no se repite si ya está en el HTML.
- El HTML con `???` se muestra tal cual.

### Dónde va

Una función pura recibe el tamaño de la tarjeta, el lugar del objeto y lo que no se puede tapar, y devuelve la posición. Prueba posiciones en una grilla de 4 px y elige la de menor costo: `área tapada × 50 + distancia al objeto + 0,25 × desvío horizontal`.

- No tapa, con 6 px de aire: el jugador, los objetos visibles, los corazones, la fila de Energy, la barra de oxígeno ni la de aguante.
- Queda entera sobre la consola (`y < 369`).
- Si no hay lugar libre, usa la esquina superior que menos tape.
- Se calcula al elegir un objeto o cambiar su contenido, no en cada cuadro.
- **Un objeto oculto o sin escanear no cuenta como obstáculo**, para que la tarjeta no lo delate.

## Escucha, evento y conexión

Salen de la tarjeta y son etiquetas magenta con una línea punteada hacia el mecanismo: `escucha id="gate-btn"` y `click → abrir`. Las líneas son rectas o en L.

Las etiquetas se ven con el mecanismo elegido. Con su control elegido se ven solo después de que el mecanismo respondió: antes, mostrarlas diría que ese `id` es el correcto. Nunca apuntan hacia algo oculto.

**Cuándo la línea se vuelve menta y continua:** cuando el control ya se pulsó y el mecanismo respondió. El encargo pide que cambie apenas existe el elemento esperado; eso diría antes de pulsar si el `id` está bien escrito, y contradice el acuerdo de que el error de `gatebtn` se descubra al pulsar (V-5, R-16). Mientras no se pulsó, un `id` correcto y uno equivocado se ven igual.

## Nombres

Cada objeto que alcanza el Scanner muestra su `id` a 14 px, sin `#`. Como al abrir ya hay uno elegido, el elegido lleva la tarjeta y **los demás muestran su nombre solo donde entra** sin tapar la tarjeta, las etiquetas, otro nombre, un objeto ni el HUD. Si no entra derecho arriba, prueba más arriba, unido por una línea; si tampoco, no se muestra.

El orden de prioridad al ubicar es: tarjeta, etiquetas, nombres del más cercano al más lejano.

## Enfoques considerados

| Enfoque | A favor | En contra |
|---|---|---|
| **A. Todo en `bevy_ui` (recomendado)** | La cámara es fija, así que las coordenadas de la escena son las de la interfaz; se escala sola en pantalla completa y se prueba sin abrir el juego | Solo líneas rectas, que es lo que muestran las referencias |
| B. Tarjeta en `bevy_ui`, líneas como sprites del mundo | Las líneas pasan por detrás de los objetos | Dos sistemas de coordenadas, y la interfaz las tapa de forma distinta |
| C. `Gizmos` | Trae líneas punteadas | Suma una característica de Bevy y se dibuja debajo de la interfaz |

## Partes

| Archivo | Qué hace |
|---|---|
| `codex_html/src/layout.rs` (nuevo) | Parte un elemento en renglones, un atributo por renglón. Pura |
| `codex_hack/src/place.rs` (nuevo) | Ubica un rectángulo según los obstáculos. Pura |
| `codex_hack/src/card.rs` (nuevo) | Dibuja la tarjeta y su línea |
| `codex_hack/src/links.rs` (nuevo) | Etiquetas, líneas de conexión y nombres |
| `codex_hack/src/panel.rs` | Queda con la pista del modo cerrado y los avisos al Codex |
| `codex_hack/src/scanner.rs` | Expone la lista y el cursor; el contorno del elegido pasa a menta `148,255,218` |

`discover_on_inspect` y `discover_rows` no cambian: avisan una sola vez y en el mismo momento.

## Pruebas

- **Renglones:** HTML completo, con `???`, a medio escribir y el más largo que puede escribir el jugador; unidos conservan todo el texto.
- **Ubicación:** no tapa nada con cinco objetos juntos, en los cuatro bordes y con la tarjeta más grande; sin lugar libre usa una esquina.
- **Secretos:** con un objeto oculto en el camino, la tarjeta queda donde quedaría sin él, y no tiene nombre ni línea.
- **Sin pistas:** antes de pulsar, `gatebtn` y `gate-btn` se ven igual.
- **Conexión:** se ve desde cualquiera de los dos extremos y cambia solo después de la respuesta del mecanismo.
- **Datos:** no se pierde `id`, material, dureza, escucha, evento, script ni HTML. Las pruebas del panel se adaptan sin borrar lo que protegen.
- **Codex:** las pruebas de avisos no se tocan.

## Terminado significa

- `cargo fmt --check`, `cargo clippy` y `cargo test` pasan en todo el workspace.
- Capturas a 960×540 y en pantalla completa: un objeto, cinco juntos, la compuerta antes y después de abrirse, y un objeto junto a un borde, comparadas con las referencias.
- Se actualizan [hacker-mode](../../03-systems/hacker-mode.md) y el CHANGELOG.
