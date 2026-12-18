# Changelog

Todos los cambios relevantes de THE CODEX se anotan acá. El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones siguen [SemVer](https://semver.org/lang/es/) con tags `vX.Y.Z`.

Mientras el juego esté en prototipo la versión es `0.x`: `v1.0.0` queda para el lanzamiento oficial. Cómo y cuándo se versiona: ver [Flujo de ramas y versiones](CLAUDE.md#flujo-de-ramas-y-versiones).

## [Sin publicar]

## [0.12.1] - 2026-12-18

Se puede salir del agua: saltar desde el fondo y desde la superficie.

### Corregido
- En el agua poco profunda (el charco de la demo) el jugador no podía salir: la brazada era proporcional a cuánto cuerpo estaba sumergido y con medio cuerpo no vencía a la gravedad. Ahora saltar desde el fondo funciona y la brazada es la misma con poca o mucha agua; así se sale por la orilla.
- Tampoco se podía saltar desde la superficie del agua cuando no hay piso bajo los pies (cuerpo casi seco, agua debajo): ahora hay un salto también ahí. Saltar repetido dentro del agua sirve de brazada.

## [0.12.0] - 2026-12-18

El jugador pisa la arena y flota o se hunde en el agua en vez de apartarlos.

### Agregado
- El jugador pisa la arena en lugar de apartarla: la arena es suelo (sube escalones de hasta 4 celdas, una pared más alta lo frena, camina al 60 % sobre ella) y desde ella se puede saltar. En el agua el empuje lo hace hundirse de a poco, el agua lo frena y mantener salto nada hacia arriba. `contact.rs` mide lo que toca el cuerpo en la grilla; `Grid::count_in` y `Grid::first_row_with` consultan rectángulos.

### Cambiado
- El jugador ya no se marca como sólido en la grilla (no empuja el material) y nace en x = −400, fuera del montículo de arena de la demo.

## [0.11.0] - 2026-12-18

S1 paso 6 y escala de ventana: medición con las reglas completas, resolución 320×180 (D-136) y pantalla completa con `F11`.

### Agregado
- I-19 en ideas: quemarse con el fuego (depende del HP; se diseña junto con I-15 e I-18).
- D-136: la grilla de simulación queda en 320×180 (Q-16, resolución; provisoria hasta medir en el equipo de Horacio).
- Escala de ventana: la ventana se puede redimensionar; la escena se dibuja con el mayor factor entero del lienzo 320×180 (×3 en 960×540, ×6 en 1920×1080), centrada y con barras negras, y la interfaz escala con ella. `F11` alterna pantalla completa sin bordes.
- S1, paso 6: medición de rendimiento con las reglas completas. `cargo run --release -p codex_sim --example bench` mide el costo de cada paso de la simulación sin Bevy; `CODEX_STRESS=1` (junto con `CODEX_BENCH`) mide el juego con lluvia continua de agua y arena. Resultados y propuesta para la Q-16 en `docs/06-production/s1-simulation-plan.md`: a 512×288 la simulación usa menos del 9 % del presupuesto de un paso.

## [0.10.0] - 2026-12-18

S1 paso 5: el humo cambia la visibilidad con una neblina que se oscurece según cuánto humo hay.

### Agregado
- I-18 en ideas: oxígeno y asfixia cuando el humo, la arena, el agua u otro material cubre al jugador.
- S1, paso 5: el humo cambia la visibilidad. La grilla resume el humo en bloques de 6×6 celdas (`Grid::write_haze`) y una neblina oscura, con filtro suave y delante del jugador y la caja, se vuelve más opaca cuanto más humo hay, hasta casi tapar la escena. Detrás del velo del panel de luz.

## [0.9.0] - 2026-12-18

S1 paso 4: fuego, humo y combustión de la caja de madera, con la arena y el agua que la apagan.

### Agregado
- S1, paso 4: fuego y humo en la grilla. La llama sube, dura poco sin combustible, se apaga al tocar agua y se vuelve humo; el humo sube, se desparrama bajo el techo y se disipa; el agua y la arena lo atraviesan al caer.
- Combustión de objetos rígidos (`Burnable`, en `codex_world`): el agua que toca a un objeto lo moja; el fuego lo calienta (primero evapora la humedad); seco y a 300° arde, suelta llamas y se consume hasta desaparecer; el agua lo apaga. La caja `WOOD_BOX_001` es de madera: arde si está seca y no arde si el agua la rodea.
- La arena sofoca el fuego ([materials-matrix]): si cae sobre una llama o la cubre por arriba, la apaga; un objeto en llamas se apaga si la arena cubre al menos un tercio de su contorno (proporción propuesta).
- I-16 en ideas: qué le pasa a un objeto consumido (ceniza, quebrarse, desintegrarse o partirse por píxeles).
- I-17 en ideas: mucho fuego sobre arena hace vidrio.
- Pendiente anotado en el plan de S1: el jugador pisa la arena y flota en el agua en vez de apartar el material (ampliación de I-15).
- Herramienta de prueba: el botón del medio del mouse enciende fuego.

## [0.8.0] - 2026-12-18

S1 paso 3: el piso, el pedestal, la caja y el jugador son sólidos para la grilla de materiales.

### Agregado
- I-14 (terreno hecho de materiales que se ablanda como tierra floja) e I-15 (el jugador interactúa distinto según lo que pisa) en ideas.
- S1, paso 3: el piso, el pedestal, la caja y el jugador son sólidos para la grilla (`Grid::add_solid`): el agua y la arena no los atraviesan, se apoyan y se acumulan contra ellos. Si un cuerpo se mueve hacia el material, lo empuja hacia arriba sin perderlo. Todo cuerpo con `Collider` cuenta, así que lo que cambie el Hacker Mode también empuja el material.

### Cambiado
- El piso y el pedestal ya no son paredes escritas en la grilla: salen de sus `Collider`, igual que la caja y el jugador.

## [0.7.0] - 2026-12-18

S1 paso 2: la arena y el agua caen, se apilan y fluyen con reglas propias, y el jugador queda apoyado en el piso.

### Agregado
- I-13 en ideas: arena mojada que filtra el agua.
- S1, paso 2: reglas de caer y fluir en `codex_sim` (`Grid::step`): la arena cae, se apila y se hunde en el agua; el agua cae, resbala en diagonal y se corre hacia huecos (hasta 64 celdas, pasando por encima de escalones de agua a su altura) hasta aquietarse y quedar pareja; la arena a veces resbala dos celdas, para que el montículo no quede empinado. Reglas deterministas y con tests. Corren en `FixedUpdate`, con pausa. El piso y el pedestal son sólidos invisibles de la grilla; la caja y el jugador, todavía no (paso 3).
- Herramienta de prueba: con el mouse, botón izquierdo vierte agua y derecho arena.
- Paleta de personajes `docs/00-overview/codex-character-palette.gpl` (contorno gris, pieles clara y morocha, pelo, telas, cuero, metal y acentos).

### Corregido
- El sprite del jugador tenía una fila vacía bajo las botas y flotaba 3 px sobre el piso: las piernas se alargan una fila y apoya.

## [0.6.0] - 2026-12-18

Empieza S1: la grilla de celdas con arena y agua de muestra, dibujada en una textura, y la medición de FPS.

### Agregado
- S1, paso 1: crate `codex_sim` con la grilla de celdas (`Grid`, `Cell`: vacío, pared, arena, agua), sin dependencias; vista en `codex_world` (`SimViewPlugin`) que dibuja la grilla en una sola textura sin suavizado, con arena y agua de muestra apoyadas en el piso.
- Medición de rendimiento en `codex_game`: FPS en el título de la ventana, y `CODEX_GRID=ANCHOxALTO` y `CODEX_BENCH=SEGUNDOS` para medir sin límite de FPS. Resultados en `docs/06-production/s1-simulation-plan.md`.
- Piskel anotado como herramienta de pruebas en `docs/06-production/art-workflow.md`.
- Plan de S1 (`docs/06-production/s1-simulation-plan.md`): simulación de agua, fuego y humo en seis pasos, con la medición de FPS y resolución al final.
- Flujo de trabajo del arte (`docs/06-production/art-workflow.md`): herramientas, reparto entre Claude y Arturo, y una mini guía de LibreSprite.

### Corregido
- `FLOOR_TOP` pasa de −93 a −96, que es donde está el borde del piso en `chamber.png` (fila 122 de 180): el jugador y la grilla flotaban 3 px sobre el piso.

## [0.5.0] - 2026-12-18

El jugador de S0 gana su primer sprite, con ciclo de caminar, y se anotan las ideas y los pendientes de arte.

### Agregado
- I-09 en ideas: homenaje a la cultura argentina (leyendas, lenguas, música) cuando sea coherente con el juego.
- I-10 (Felipe, el gato), I-11 (los tres en el juego) e I-12 (curarse con mate) en ideas.
- Pendientes en el roadmap: escala de la ventana en pantalla completa, y arte que falta con el momento de evaluar herramientas de IA para sprites.
- La paleta de la guía de estilo como archivo `docs/00-overview/codex-palette.gpl`, para cargar en LibreSprite o Aseprite.

### Cambiado
- El jugador de S0 pasa de rectángulo a un sprite provisional de 20×32 px: pelo colorado y un morral con el termo asomando, con el sombreado de tres tonos de la caja y la paleta de la guía de estilo. La hoja `codex_world/assets/player.png` trae 5 cuadros: el jugador parado y un ciclo de caminar de 4 cuadros, que se anima a 10 cuadros por segundo mientras avanza por el piso y se detiene con la pausa. Se espeja al caminar hacia la izquierda. La caja de colisión no cambia: el dibujo sobresale por arriba.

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
