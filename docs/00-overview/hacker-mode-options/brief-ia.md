# Encargo: nuevo diseño del Hacker Mode de THE CODEX

## Qué tenés que hacer

Reemplazar el panel del Hacker Mode por el diseño de las imágenes adjuntas. El código de cada objeto se lee junto al objeto, se escribe en una consola debajo del suelo y los objetos se ven hechos de caracteres de su propio HTML, al estilo Matrix.

Es un cambio de **presentación**. No cambian las reglas: costos, resultados, alcance del Scanner, pausa, creación de elementos ni teclas.

THE CODEX es un juego 2D que enseña HTML, CSS y JavaScript. Está hecho en Rust con Bevy 0.17.3. Antes de tocar nada, leé `CLAUDE.md`, `docs/README.md` y `docs/03-systems/hacker-mode.md`. Los textos del juego y los documentos van en español; los identificadores, en inglés.

## Imágenes

| Archivo | Para qué sirve |
|---|---|
| `hm-a-real-1-compuerta.png` | **Referencia principal**, a 960×540: objeto elegido y línea válida escrita |
| `hm-a-real-2-error.png` | **Referencia principal**: error al escribir |
| `hm-a-real-3-amontonados.png` | **Referencia principal**: varios objetos juntos y NAVI callada |
| `hm-a-momentos.png` | Los cuatro estados: explorar, elegir, error y resultado |
| `hm-a-caso-dificil.png` | Cómo se ubican los nombres y la tarjeta |

Si hay diferencias, mandan las tres `real`, y este texto manda sobre todas. Las láminas de cuatro cuadros están al doble de tamaño: no copies sus medidas. Los títulos debajo de cada cuadro y el recuadro rojo «acá no» son explicativos, no van en el juego.

## Diseño

Medidas en unidades de la escena, que siempre es de 960×540. El suelo está en `y = 366` desde arriba (`FLOOR_TOP = -96`). La fuente es la que ya se usa, JetBrains Mono. **Nada que haya que leer baja de 14 px.**

### 1. Consola, debajo del suelo

- Fondo casi opaco desde `y = 369` hasta abajo. Las cajas van en `y = 378`, con 114 de alto y 20 de margen lateral.
- **Izquierda, NAVI:** 316 de ancho cuando habla y 84 cuando calla (solo retrato y nombre). Texto de 14 px.
- **Derecha, `ESCRIBIR`:** ocupa el resto, con 10 de separación. Tiene la línea `> ` a 18 px con colores por tipo de token y, debajo, el resultado a 14 px.
- **Teclas**, en `y = 503`: `Ctrl+Enter` Aplicar (solo si hay algo escrito), `↑ ↓` Objeto, `/scan` Escanear, `Esc` Reanudar.
- **Resultado:** ícono existente, nombre del resultado y costo real. Los errores muestran el mensaje completo del juego, hasta dos renglones. Un error no borra la línea.
- **Línea larga:** `MAX_LINE` es 80, pero entran unos 48 caracteres con NAVI hablando. La línea se desplaza en horizontal siguiendo al cursor.

### 2. Tarjeta de código, junto al objeto elegido

- Hay una sola, para el objeto con `Inspected`. Fondo casi negro, borde menta de 2 px y una línea que la une al objeto.
- **Arriba:** el HTML, con un atributo por renglón. A 18 px si es corto y a 16 px si es largo.
- **Abajo:** etiquetas de 14 px en dos renglones: `material` en el primero; `dureza` y, si hay, `script ???` en el segundo.
- **Posición en la lista**, por ejemplo `1 de 5`.
- El `id` no se repite aparte si ya está en el HTML. Si el objeto no tiene `HtmlSource`, mostrá su `id`.
- **`escucha` y `evento`** salen de la tarjeta y pasan a etiquetas magenta con una línea punteada hacia el objeto: `escucha #gate-btn` y `click → abrir`. Cuando existe el elemento esperado, la línea se vuelve menta y continua, y los une.

**Dónde va la tarjeta.** Probá posiciones en una grilla de 4 px y elegí la de menor costo: `área tapada × 50 + distancia al objeto + 0,25 × desvío horizontal`.

- No puede tapar al jugador, a otros objetos visibles, los corazones, la Energy ni las barras de estado. Dejá 6 px de aire.
- Sí puede tapar fondo y plataformas vacías. Tiene que quedar siempre entera sobre la consola.
- Si no hay lugar libre, usá la esquina superior que menos tape y mantené la línea de unión.
- Calculala al elegir un objeto o cambiar su contenido, no en cada cuadro. Hacela una función pura, con pruebas.

### 3. Nombres

- Sin objeto elegido, cada objeto que se puede elegir muestra `#id` a 14 px. Si dos nombres chocan, uno sube y queda unido a su objeto por una línea.
- **Con muchos objetos juntos**, al elegir uno se ocultan los demás nombres. Si hay lugar, pueden quedarse, como en la imagen de la compuerta.

### 4. Energy

Queda en la barra que ya existe bajo los corazones (`codex_hack/src/hud.rs`); la sección del panel desaparece. Sumá el número y, con una línea válida escrita, el costo real en magenta: `-1 al aplicar`.

### 5. Objetos hechos de código

- Todo objeto inspeccionable y visible se dibuja con caracteres de su propio HTML, en verde. El brillo de cada carácter sale del dibujo original y el contorno marca la forma. El elegido va más claro, en menta.
- Celdas de unos 5×8 px; 7×10 en objetos grandes como la compuerta.
- **Tienen que reconocerse.** Naranjoso conserva ojos y boca sólidos. Al abrir, cada objeto se ve normal un instante (0,3 s, a ajustar) y después se convierte en código.
- **El jugador nunca se convierte en código:** conserva sus colores, porque está sellado (R-03, D-086).
- El fondo se oscurece hacia violeta, con una lluvia de caracteres tenue que no compita con el texto. Debe verse aunque el mundo esté en pausa.

### Colores

| Uso | RGB |
|---|---|
| Elegido, borde de la tarjeta | 148, 255, 218 |
| Otros objetos, nombres | 95, 220, 145 |
| Etiquetas HTML | 120, 175, 255 |
| Valores entre comillas, Energy | 255, 200, 90 |
| Atributos | 170, 255, 215 |
| Lo que falta: `???`, escucha, evento, costo | 255, 80, 190 |
| Error | 255, 140, 130 |
| Texto secundario | 120, 195, 160 |

El color nunca es la única señal: siempre lo acompaña un ícono, un texto o un tipo de línea.

## Lo que las imágenes no muestran y hay que respetar

- **HUD actual:** la Energy tiene una marca de valor base y puede superarla; a su derecha aparece el recipiente que lleva el jugador; también hay una barra de oxígeno. El número y el costo no pueden pisarlos.
- **Texto de NAVI:** hoy se corta en páginas de 2 renglones de 44 caracteres, que no entran en 316 de ancho. Conservá las mismas páginas y volvé a acomodar cada una en renglones de unos 27 caracteres, hasta 4. Para hacer lugar, poné la tecla `Ctrl+Q` en el renglón del nombre. Agregá una prueba que recorra todas las líneas de NAVI; si alguna no entra, ajustá el ancho. Con el modo cerrado, el globo queda como está.
- **Nombre de NAVI:** es `_ _ _ _` y se completa durante el juego. No lo escribas fijo.
- **Secretos:** un objeto con `Unscanned` o `Visibility::Hidden` no puede tener nombre, efecto de código ni silueta, y no puede delatarse corriendo la tarjeta. El HTML con `???` se muestra tal cual.
- **Avisos al Codex:** `discover_on_inspect` y `discover_rows` registran lo que el jugador vio. Tienen que seguir funcionando, una sola vez y en el mismo momento.
- **Pistas del modo cerrado:** `[TAB] Inspeccionar` y los avisos (`Notice`) siguen igual.
- **Destellos de `/scan` y pulso:** siguen funcionando sobre el nuevo dibujo.

## Código que vas a tocar

| Archivo, en `crates/` | Qué tiene |
|---|---|
| `codex_hack/src/panel.rs` | Panel actual, entrada de texto y filas. Conviene separarlo en consola y tarjeta |
| `codex_hack/src/scanner.rs` | `Selection`, orden por cercanía, `↑ ↓` y contorno |
| `codex_hack/src/editor.rs` | Aplicar código, `Energy`, `LastResult`, `LastMessage`, `LastCost` |
| `codex_hack/src/feedback.rs` | Íconos de resultado |
| `codex_hack/src/hud.rs` | Barra de Energy y recipiente |
| `codex_navi/src/bubble.rs`, `pages.rs` | Globo de NAVI y corte en páginas |

- Reutilizá los datos existentes: `Inspectable`, `HtmlSource`, `Listens`, `ListenEvent`, `ListenerScript`, `Inspected`. No escribas los datos de un objeto en la interfaz.
- El costo y la vista previa tienen que salir de la misma validación que usa `Ctrl+Enter`. No dupliques las reglas.
- **Efecto de código, sugerencia:** una imagen por objeto, armada al abrir el modo a partir del cuadro actual de su sprite y de una tira de caracteres ya dibujada (PNG propio). Guardala hasta cerrar el modo. No crees una entidad de texto por carácter. Contemplá sprites con atlas, espejados y de color liso.
- No agregues dependencias sin consultarlo.

## Orden de trabajo

Una rama `feat/...` desde `dev` y un PR por etapa. El juego tiene que quedar jugable en cada una.

1. **Consola y Energy:** escritura, resultado, teclas y NAVI abajo. Los datos del objeto pueden seguir arriba a la derecha por ahora.
2. **Tarjeta, nombres y conexiones:** se elimina el panel viejo.
3. **Objetos hechos de código**, transición y fondo.

El recuadro punteado que muestra dónde aparecerá el botón es opcional y va al final. Aparece solo con una línea válida, usa el `id` que escribió el jugador y el lugar real que calcula el editor. Solo se une a la compuerta si el `id` coincide.

## Preguntame antes de decidir

1. **¿Se abre sin nada elegido?** Hoy el objeto más cercano ya viene elegido (D-137). Las imágenes proponen empezar con la pantalla limpia y elegir con `↑ ↓`. Mi preferencia es la propuesta. Lo recién creado sigue quedando elegido (D-146).
2. **¿Qué objetos se convierten en código?** Propongo todos los visibles en pantalla, pero con nombre solo los que están al alcance del Scanner.
3. **Decisiones a actualizar:** esto modifica la presentación de D-133, D-140, D-171 y D-198. Proponé el texto de la nueva decisión `D-xxx` y esperá mi OK. Antes de numerarla, traé los últimos cambios del repositorio.

## Terminado significa

- A 960×540 se lee todo, y también en pantalla completa.
- No se perdió ningún dato: `id`, material, dureza, escucha, evento, script, HTML, resultado, error, costo, Energy y teclas.
- La tarjeta no tapa a nadie con cinco objetos juntos, junto a los bordes de la pantalla ni con el HTML más largo del juego.
- Pasan las pruebas existentes. Las que describen el panel viejo se adaptan sin borrar lo que protegen.
- Hay pruebas de la ubicación de la tarjeta, los objetos ocultos, el texto de NAVI, la línea larga y los avisos al Codex.
- `cargo fmt --check`, `cargo clippy` y `cargo test` pasan en todo el workspace.
- Abriste el juego y me mostrás capturas de los cuatro estados, comparadas con las imágenes. Decime qué quedó distinto y por qué.

Empezá por leer el código y proponerme un plan de la etapa 1. No programes hasta que lo apruebe.
