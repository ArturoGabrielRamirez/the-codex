# Changelog

Todos los cambios relevantes de THE CODEX se anotan acá. El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones siguen [SemVer](https://semver.org/lang/es/) con tags `vX.Y.Z`.

Mientras el juego esté en prototipo la versión es `0.x`: `v1.0.0` queda para el lanzamiento oficial. Cómo y cuándo se versiona: ver [Flujo de ramas y versiones](CLAUDE.md#flujo-de-ramas-y-versiones).

## [Sin publicar]

### Agregado
- Scanner de S3, primera pieza ([D-137](docs/07-audit/decision-log.md#d-137)): el Hacker Mode inspecciona el objeto más cercano al jugador dentro de un radio provisional de 280 px, lo resalta con un contorno menta y permite cambiar de objeto con `↓`/`↑` ([D-142](docs/07-audit/decision-log.md#d-142), [D-144](docs/07-audit/decision-log.md#d-144)). Vive en `codex_hack` (`scanner.rs`). Para leer `Player` usa `codex_core`, no `codex_world`.
- Elementos múltiples y `div` sin material, tercera pieza de S3 ([D-139](docs/07-audit/decision-log.md#d-139)): cada `Ctrl+Enter` crea un elemento nuevo, sin reemplazar ni borrar. El `div` es estructura sin cuerpo: se ve, se escanea, se atraviesa y no cuesta Energy. Los elementos creados se apilan sobre sólidos y sobre otros elementos creados, y `E` pulsa un solo botón: el más cercano en horizontal y, en una pila, el más reciente. `codex_html` acepta `div`.
- I-20 en ideas: el mundo entero cambia de estilo al abrir el Hacker Mode.
- I-21 e I-22 en ideas (lo que se crea depende de dónde se crea; los elementos creados caen con gravedad) y Q-122, resuelta en D-143: `<button>` sin cerrar y `<button />` se rechazan con pista.
- Q-124 en preguntas abiertas: recoger o borrar lo creado sin material. Q-125: la tecla `R` del backup choca con escribir en la línea.
- Crate `codex_html` (sin Bevy, sobre `html5ever`): parsea una línea de HTML real y valida el subconjunto de esta pieza, la etiqueta `button` con `id`, `class`, `type` y `data-*`. Lo válido pero no habilitado da `Unsupported`; el HTML roto, `SyntaxError` con mensaje en español ([D-138](docs/07-audit/decision-log.md#d-138)).
- Editor de HTML en el Hacker Mode (`codex_hack`, `editor.rs`), segunda pieza de S3 ([D-138](docs/07-audit/decision-log.md#d-138)): `Ctrl+Enter` aplica la línea a la sala en el orden validar, cobrar, crear. Crea un botón delante del jugador (desde D-139 ya no hay un único botón ni reemplazo gratis); los errores no cobran. Energy provisional: base 10, crear cuesta 1, sin recarga. El panel suma las filas `resultado:` y `energy:`.
- Botón del mundo (`codex_hack`, `button.rs`): con el modo cerrado, `E` a 80 px o menos lo pulsa y emite `ControlPressed`. Si el mundo responde con `ControlHandled` parpadea en menta; si no, el resultado es `NoEffect`, parpadea en el color de fallo y la pista muestra `<id>: NoEffect` dos segundos. Con `light-btn` enciende el panel de luz y revela la sala; con un `id` equivocado no pasa nada más.
- Pruebas de integración en `codex_game` con los plugins reales: `id` equivocado da `NoEffect`, corregirlo crea otro botón (cuesta 1 y el viejo queda) y enciende la luz, y el camino directo.
- El botón del jugador se apoya en lo primero sólido que hay debajo, delante del jugador, al crearlo: ya no queda flotando si se aplica en pleno salto o sobre la caja; queda apoyado y se alcanza bajando hasta él.
- El panel muestra bajo `resultado:` el motivo del último error, en español, con el mensaje del parser; se borra al aplicar con éxito.
- La línea de código se conserva al cerrar el Hacker Mode con `Esc` mientras no haya creado nada; al crear un elemento válido la línea queda libre, y un error la conserva para corregirla. Al cerrar el panel se olvidan el último resultado y su mensaje, así no describen el objeto que se inspeccione después.
- Fila `html:` en el panel del Hacker Mode ([D-140](docs/07-audit/decision-log.md#d-140)): muestra el elemento HTML que forma el objeto marcado. Componente `HtmlSource` en `codex_core`; el editor lo llena con lo escrito y `codex_world` lo da a la caja de madera y al panel de luz (este muestra `???` hasta que el jugador crea el botón `light-btn` que escucha, y entonces se completa: `HtmlReveal`) y la fila `escucha: id "light-btn"` (`Listens`), que da el `id` que espera sin revelar la estructura. `resultado:` suma el costo (`Applied (-1 energy)` o `Applied (sin costo)`).
- El `div` sin material se dibuja solo con un borde menta brillante y translúcido, con el cuerpo casi invisible; el Scanner lo resalta encendiendo el borde, sin su contorno de relleno.
- Un botón sin `id` se ve como `(sin id)` en el panel, en la pista y en el aviso `NoEffect`.
- `Ctrl+NumpadEnter` también aplica el código.

### Cambiado
- Un `id` equivocado ya no se corrige reemplazando el botón gratis: crear otro cuesta 1 de Energy y el equivocado queda en el mundo ([D-139](docs/07-audit/decision-log.md#d-139), que modifica D-138).
- La línea de entrada admite hasta 80 caracteres (antes 40) y el panel del Hacker Mode se ensancha a 440 px; la ayuda suma `[CTRL+ENTER] Aplicar`.
- `Collider` y `Solid` pasan de `codex_world` a `codex_core` (`codex_world` los re-exporta) para que `codex_hack` pueda apoyar el botón sin depender de `codex_world`.
- `Tab` abre el Hacker Mode aunque no haya objeto al alcance, para poder escribir y crear elementos en lugares vacíos ([D-141](docs/07-audit/decision-log.md#d-141), que sustituye esa parte de D-137): los campos del objeto muestran `-` y la pista dice "nada que inspeccionar aquí    [TAB] Escribir".
- La pista y el panel siguen al objeto marcado aunque su `Inspectable` no cambie.
- Cursor en la línea del Hacker Mode ([D-142](docs/07-audit/decision-log.md#d-142), que modifica D-137): `←`/`→`, `Inicio`/`Fin`, `Supr` y `Retroceso` editan en el cursor, y se escribe donde está (`|` en el medio, `_` al final). El objeto marcado se cambia con `↓` (siguiente) y `↑` (anterior), teclas firmes ([D-144](docs/07-audit/decision-log.md#d-144)). Sin tope de elementos creados, por ahora ([D-145](docs/07-audit/decision-log.md#d-145)); Q-125 suma la propuesta `/restore`.
- Panel del Hacker Mode rediseñado en secciones, cada una con su fondo, borde y color: `ELEMENTO` (verde: id, material, dureza, escucha, html), `CÓDIGO` (azul: la línea en el texto más claro, el resultado y el error en rojo suave), `energy` (ámbar) y las ayudas al pie, más chicas y apagadas, con `[↑/↓] Objeto`. Entre secciones hay 14 px de aire, y el panel pasa de 440 a 520 px.
- Lo recién creado con el panel abierto queda seleccionado y primero en la lista, y se puede seguir con `↓`/`↑` desde ahí ([D-146](docs/07-audit/decision-log.md#d-146), que modifica D-137).
- Un `id` largo en las filas `id:` y `escucha:` del panel se parte en varias líneas en vez de salirse.
- Pulsar `E` con éxito borra un `NoEffect` anterior de `resultado:`; antes quedaba desactualizado.
- Contrato de `codex_core` ampliado para el editor de HTML de S3: `Player` se mueve ahí desde `codex_world` (que lo re-exporta), se suma el mensaje `ControlHandled` (el panel de luz lo emite al recibir su id) e `Inspectable.id` pasa a `Cow<'static, str>` para admitir ids creados en tiempo de ejecución. `codex_hack` deja de depender de `codex_world`. `codex_hack` lo usa para el editor y el botón ([D-138](docs/07-audit/decision-log.md#d-138)).
- Tabla de controles de la [especificación](docs/06-production/vertical-slice-spec.md#controles): seleccionar objeto en el Hacker Mode pasa a ser por cercanía automática, con `↓`/`↑` para cambiar ([D-137](docs/07-audit/decision-log.md#d-137), teclas por [D-142](docs/07-audit/decision-log.md#d-142)).

## [0.4.0] - 2026-12-18

El panel de luz entra al mundo de S0, con el contrato que desbloquea el trabajo del frente de código, y se suma la guía de estilo de arte.

### Agregado
- Contrato del panel de luz en `codex_core`: `LIGHT_BUTTON_ID` (`"light-btn"`), el mensaje `ControlPressed { id }` que emite el frente de código (S3), el componente `LightPanelState` (`Off`/`On`) y el marcador `Inspected`, que indica qué objeto muestra el panel del Hacker Mode. Todavía nada los usa: el panel llega en el PR siguiente.
- I-06 (apps del Hacker Mode como poderes, con las mejoras como actualizaciones), I-07 (elegir personaje jugable) e I-08 (hackear el juego para cambiar de personaje) en ideas, y la regla en `CLAUDE.md` de anotar ahí las ideas de mecánica que surjan.
- Pendientes del panel de luz en el roadmap de prototipado.
- Panel de luz en el mundo (`codex_world`): entidad `light-panel` en la zona segura, con arte provisional y estado inicial `Off`. La sala empieza oscura; `ControlPressed` con el id `light-btn` enciende el panel, quita el velo oscuro y se queda `On`. Cualquier otro id no hace nada.
- Guía de estilo de arte (`docs/00-overview/art-style-guide.md`) y D-135: estilo, paleta, escala de personajes (~24–32 px sobre un canvas de 320×180) y proceso para los casos sin assets. Resuelve Q-87.
- I-05 en ideas: Hacker Mode como libro de magia, tableta o dispositivo digital.

## [0.3.0] - 2026-12-18

Segunda mitad de la entrega D de S0: el Hacker Mode con panel, línea de entrada y estilo de terminal. Con esto S0 queda armado a la espera de la prueba conjunta.

### Agregado
- Hacker Mode con estado abierto/cerrado (`HackMode`, `codex_hack`): `Tab` abre y `Esc` cierra (con el panel abierto `Tab` es una tecla más); la pausa de `Simulation` se deriva de ese estado. Sin cambios en el contrato de `codex_core`.
- Línea de entrada en el panel del Hacker Mode: con el modo abierto lo que se tipea aparece como `> texto_` (hasta 40 caracteres, `Backspace` borra, se vacía al cerrar). El texto todavía no se ejecuta.
- Fuente JetBrains Mono Regular (SIL OFL 1.1) embebida en `codex_hack`, con su licencia en `crates/codex_hack/assets/fonts/OFL.txt` ([D-133](docs/07-audit/decision-log.md#d-133)).
- Panel del Hacker Mode con `bevy_ui` y estilo de terminal de fósforo verde ([D-133](docs/07-audit/decision-log.md#d-133)) (`codex_hack`): con el modo abierto muestra ID, material y dureza del objeto compartido, que se actualizan en vivo; con el modo cerrado queda una pista inferior. Reemplaza la lectura con `Text2d`. Va a la derecha de la pantalla, con borde menta, título violeta, etiquetas apagadas y valores en columna; la pista queda abajo a la derecha. Activa la feature `bevy_ui_render` de Bevy (dependencias nuevas en `Cargo.lock`).
- Decisión [D-134](docs/07-audit/decision-log.md#d-134) (cierra Q-121): `Tab` abre el Hacker Mode y solo `Esc` lo cierra. La selección de objeto y su contorno pasan del S0 al S3 ([prototype-roadmap](docs/06-production/prototype-roadmap.md)).

## [0.2.0] - 2026-12-18

Primera mitad de la entrega D de S0: el jugador se mueve por la sala.

### Agregado
- `CHANGELOG.md` y la descripción del flujo de ramas y versiones en `CLAUDE.md`.
- Movimiento del jugador en S0 (`codex_world`, entrega D): caminar con A/D o flechas, saltar con Espacio/W/flecha arriba, detección de suelo y colisión con el piso, el pedestal, la caja y las paredes. Es física a mano con cajas rectangulares (AABB), sin motor de física: la elección de motor queda para más adelante. Respeta la pausa de `Simulation` y no arrastra teclas pulsadas durante ella.

## [0.1.0] - 2026-12-17

Primera versión etiquetada. Cierra el concepto del juego y deja funcionando la escena S0.

### Agregado
- Escena S0 con Rust 1.93.1 y Bevy 0.17.3: una caja sobre una plataforma con puntos de luz que ascienden. Con **Tab** se pausa la simulación y se inspecciona la caja (`WOOD_BOX_001`, `Madera`, `Dureza: 25`); con **Tab** otra vez la simulación sigue. Mundo e inspección comparten una sola caja.
- Workspace de Cargo con cuatro crates: `codex_core` (contrato compartido `Inspectable` y `Simulation`), `codex_world`, `codex_hack` y `codex_game`.
- Tres misiones del Archivo de rutas propuestas para pruebas de mesa.
- Cierre conceptual y documental de THE CODEX, con la secuencia acordada para S0 y la primera prueba jugable.
- D-108: la amnesia de NAVI es de identidad, no técnica.
- Referencias de arte anotadas como pendiente para Arturo (Q-87).
- Documentación de diseño inicial en `docs/` y los PDFs originales en `THE_CODEX_Paquete_Documentacion/`.

### Cambiado
- `.gitattributes` marca los PDFs y otros binarios para que git no los altere.

[Sin publicar]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.2.0...dev
[0.2.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ArturoGabrielRamirez/the-codex/releases/tag/v0.1.0
