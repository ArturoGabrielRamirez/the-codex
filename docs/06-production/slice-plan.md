# Plan de la vertical slice

> Estado: `PROPUESTA` · Para revisar entre Horacio y Arturo · Fuentes: [team-plan](team-plan.md), [prototype-roadmap](prototype-roadmap.md), [vertical-slice-spec](vertical-slice-spec.md), [health-plan](health-plan.md), [known-issues](known-issues.md), [body-material-interaction](../03-systems/body-material-interaction.md) y el [CHANGELOG](../../CHANGELOG.md).

Este documento junta en un solo lugar lo que hay que hacer para terminar la [vertical slice](vertical-slice-spec.md): cada pieza con su fase, su estado, quién la tiene y de dónde sale.

**Qué es propuesta y qué no.** Las piezas, sus descripciones y sus estados salen de las fuentes citadas en cada fila. Son **propuesta**: el desglose de los dos niveles en zonas, fondos, tiles y mapas (IDs `LVL`, `Z1-x`, `Z2-x`, `MAP`, `BG`, `TIL`), la asignación de responsables pieza por pieza y la ubicación en fases de las piezas que los documentos no ubican. Las fases son las del [team-plan](team-plan.md#fases) ([D-159](../07-audit/decision-log.md#d-159)).

## Responsables

Criterio, según [D-107](../07-audit/decision-log.md#d-107) y el [team-plan](team-plan.md):

- **Arturo:** frente A, el mundo (jugador, simulación, materiales, criaturas, santuario), y los personajes, el lore y el arte.
- **Horacio:** frente B, el código (Hacker Mode, editor, HTML → mundo, feedback, NAVI como sistema), y la última palabra en reglas de juego y pedagogía.
- **Juntos:** el contrato en `codex_core`, lo que necesita de los dos frentes y lo que el plan pone en trabajo conjunto (pruebas, playtest).
- **A decidir** ([Q-146](../07-audit/open-questions.md#q-146)): sonido y diálogos; mapas y arte ya están en Arturo ([D-107](../07-audit/decision-log.md#d-107), [C-50](../07-audit/contradictions.md#c-50)).

| Responsable | Piezas | Pendientes |
|---|---|---|
| Arturo | 72 | 44 |
| Horacio | 42 | 22 |
| Juntos | 40 | 25 |
| A decidir | 3 | 1 |

**Sin responsable, a decidir:**

- **ART-SND** · Sonido básico: fuera del reparto de [D-107](../07-audit/decision-log.md#d-107) ([Q-146](../07-audit/open-questions.md#q-146)).
- **S2** · Sandbox de JavaScript: Ningún documento le asigna responsable; queda para después de la slice.
- **GEN** · Generación procedural, hub y restauración: Fuera de la slice y sin responsable asignado.

## Estados

- **Hecho**
- **En curso (sin publicar)**
- **Parcial**
- **Planificado**
- **No iniciado**
- **Fuera de la slice / postergado**
- **Abierta / bloqueada**

«Hecho» quiere decir integrado en `dev`; «En curso» es trabajo en una rama sin integrar.

## Fase 0 · Aprender (S0)

Plataforma mínima en Rust y Bevy, pausa y contrato común. Estado: **Hecho**. Fuente: [team-plan.md](team-plan.md).

Frente A: movimiento y colisiones simples. Frente B: inspector, pausa y foco. Juntos: base común, movimiento e inspector, y la prueba en las dos máquinas, hecha.

| ID | Pieza | Qué es | Responsable | Estado | Fuente |
|---|---|---|---|---|---|
| **ENT-A** | Cierre documental | El concepto y la documentación, cerrados antes del código. | Juntos | Hecho | [team-plan.md](team-plan.md) |
| **S0** | S0 · Plataforma mínima y aprendizaje | Plataforma 2D mínima en Rust con Bevy, entrada, pausa y contrato común. | Juntos | Hecho | [prototype-roadmap.md](prototype-roadmap.md) · [engine-evaluation.md](../05-technical/engine-evaluation.md) |
| ↳ **S0-C** | Base común | Workspace Cargo con cuatro crates y un objeto de prueba compartido. | Juntos | Hecho | [team-plan.md](team-plan.md) |
| ↳ **CR-core** | codex_core | Contrato compartido: identidad, inspección y pausa. | Juntos | Hecho | [codex_core](../../crates/codex_core/) |
| ↳ **CR-world** | codex_world | Plugin del mundo (frente A). | Arturo | Hecho | [codex_world](../../crates/codex_world/) |
| ↳ **CR-hack** | codex_hack | Plugin del Hacker Mode (frente B). | Horacio | Hecho | [codex_hack](../../crates/codex_hack/) |
| ↳ **CR-game** | codex_game | Ventana, escena y registro de plugins. | Juntos | Hecho | [codex_game](../../crates/codex_game/) |
| ↳ **S0-D1** | Movimiento del jugador | Caminar, saltar, detectar el suelo y colisionar con formas simples. | Arturo | Hecho | [team-plan.md](team-plan.md) |
| ↳ **S0-D2** | Inspector y Hacker Mode | Abrir y cerrar el panel, capturar el teclado, mostrar el objeto compartido y pausar. | Horacio | Hecho | [team-plan.md](team-plan.md) · [plans](../superpowers/plans/) |
| ↳ **T1** | T1 · Hacker Mode abrir/cerrar | Estado HackMode; la pausa de Simulation se deriva de él. | Horacio | Hecho | [2026-12-17-hack-mode-open-close.md](../superpowers/plans/2026-12-17-hack-mode-open-close.md) |
| ↳ **T2** | T2 · Panel con bevy_ui | Reemplaza el Text2d por un panel y una pista. | Horacio | Hecho | [2026-12-17-hack-panel-bevy-ui.md](../superpowers/plans/2026-12-17-hack-panel-bevy-ui.md) |
| ↳ **T3** | Aspecto del panel | Panel a la derecha, jerarquía y paleta del estado hackeado. | Horacio | Hecho | [2026-12-17-hack-panel-look.md](../superpowers/plans/2026-12-17-hack-panel-look.md) |
| ↳ **T4** | T4 · Línea de entrada | Lo que se tipea aparece como > texto_. | Horacio | Hecho | [2026-12-17-hack-panel-input-line.md](../superpowers/plans/2026-12-17-hack-panel-input-line.md) |
| ↳ **T5** | T5 · Estilo terminal | Terminal de fósforo verde con JetBrains Mono embebida. | Horacio | Hecho | [2026-12-17-hack-terminal-style.md](../superpowers/plans/2026-12-17-hack-terminal-style.md) |
| ↳ **S0-LP** | Panel de luz: contrato y entidad | LIGHT_BUTTON_ID, ControlPressed, LightPanelState On/Off y velo oscuro. | Juntos | Hecho | [prototype-roadmap.md](prototype-roadmap.md) · [CHANGELOG.md](../../CHANGELOG.md) |
| ↳ **B-LP2** | Panel al reiniciar o descansar | ¿El panel revelado vuelve a ocultarse y a Off? | Juntos | Abierta / bloqueada | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **B-LP3** | Señalar el regreso al riesgo normal | Avisar antes de salir del área segura de la práctica. | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) · [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **B-LP5** | Zona segura, posición final y arte del panel | Depende del mapa de las dos pantallas. | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **B-LP6** | Luz real en vez del velo plano | Opcional, depende de la simulación. | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **B-LP7** | Pistas del mundo para light-btn | Hoy el id lo da la etiqueta `escucha` del mecanismo en el Hacker Mode. | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **B-LP8** | ControlPressed con la simulación en pausa | Decidir si se procesa en pausa: hoy sí. | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **S0-TEST** | Prueba conjunta en ambas máquinas | Saltar, abrir el inspector en el aire, comprobar pausa y foco, en las dos PCs. | Juntos | Hecho | [team-plan.md](team-plan.md) |
| **ART-GUIA** | Guía de estilo de arte | Canvas 320×180 ×3, paleta fría con un acento cálido, contorno de 1 px, tres tonos por material. | Arturo | Hecho | [art-style-guide.md](../00-overview/art-style-guide.md) |
| **ART-PAL** | Paletas .gpl | Paleta del juego y paleta de personajes para LibreSprite o Aseprite. | Arturo | Parcial | [codex-palette.gpl](../00-overview/codex-palette.gpl) · [codex-character-palette.gpl](../00-overview/codex-character-palette.gpl) |
| **ART-SPR** | Sprite provisional del jugador | 20×32 px, parado y ciclo de caminar de 4 cuadros a 10 fps. | Arturo | Hecho | [art-style-guide.md](../00-overview/art-style-guide.md) · [player.png](../../crates/codex_world/assets/player.png) |

## Fase 1 · Spikes S1 ‖ S3

Simulación (A) y HTML → mundo (B) en paralelo, con demo cruzada. Estado: **Parcial**. Fuente: [team-plan.md](team-plan.md).

S1: grilla de agua, fuego y humo a 60 FPS o más. S3: parsear button y div con html5ever y convertirlos en entidades. Demo cruzada: el div de B aparece en el mundo de A. S1 ([D-136](../07-audit/decision-log.md#d-136)), la parte HTML de S3 y la demo cruzada están hechas; falta repetir la medición en el equipo de Horacio.

| ID | Pieza | Qué es | Responsable | Estado | Fuente |
|---|---|---|---|---|---|
| **S1** | S1 · Simulación de materiales | Grilla tipo Noita con agua, fuego y humo; medir escala y rendimiento. Los objetos rígidos son de la fase 2 ([D-159](../07-audit/decision-log.md#d-159)). | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md) · [prototype-roadmap.md](prototype-roadmap.md) · [engine-evaluation.md](../05-technical/engine-evaluation.md) |
| ↳ **S1-1** | Paso 1 · Grilla y render | Crate codex_sim sin Bevy y una textura nearest que dibuja la grilla. | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md) |
| ↳ **S1-2** | Paso 2 · Caer y fluir | Arena y agua caen, se apilan y se desparraman. | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md) |
| ↳ **S1-3** | Paso 3 · Sólidos y jugador | Las celdas respetan el piso, el pedestal, la caja y las paredes. | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md) |
| ↳ **S1-4** | Paso 4 · Fuego, madera y humo | Fuego que se propaga; la caja de madera arde a 300° si está seca. | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md) |
| ↳ **S1-5** | Paso 5 · Humo y visibilidad | Neblina oscura según la densidad de humo, en bloques de 6×6 celdas. | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md) |
| ↳ **S1-6** | Paso 6 · Medir | Tabla de FPS por resolución con las reglas completas. | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md) |
| ↳ **S1-ESC** | Escala de ventana entera y F11 | La escena se dibuja con el mayor factor entero de 320×180 y barras negras. | Arturo | Hecho | [prototype-roadmap.md](prototype-roadmap.md) · [s1-simulation-plan.md](s1-simulation-plan.md) |
| ↳ **S1-PM** | El jugador pisa la arena y flota en el agua | La arena es suelo; en el agua se hunde de a poco y nada. | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md) |
| ↳ **S1-MEDH** | Repetir la medición en el equipo de Horacio | Confirmar 320×180 en otra PC y en una más modesta. | Horacio | No iniciado | [s1-simulation-plan.md](s1-simulation-plan.md) · [decision-log.md](../07-audit/decision-log.md) |
| **S3** | S3 · HTML → mundo (parte HTML) | Scanner, HTML mínimo, button y div con y sin material. | Horacio | Hecho | [prototype-roadmap.md](prototype-roadmap.md) · [engine-evaluation.md](../05-technical/engine-evaluation.md) |
| ↳ **S3-1** | Pieza 1 · Scanner | Elige el objeto más cercano en 280 px y lo resalta con contorno menta. | Horacio | Hecho | [2026-12-18-scanner-selection.md](../superpowers/plans/2026-12-18-scanner-selection.md) |
| ↳ **S3-2** | Pieza 2 · Editor de button | Crate codex_html sobre html5ever; Ctrl+Enter valida, cobra y crea. | Horacio | Hecho | [2026-12-18-button-editor.md](../superpowers/plans/2026-12-18-button-editor.md) |
| ↳ **S3-3** | Pieza 3 · Varios elementos y div sin material | Cada Ctrl+Enter crea uno nuevo; el div es estructura sin cuerpo. | Horacio | Hecho | [2026-12-18-multi-element.md](../superpowers/plans/2026-12-18-multi-element.md) |
| ↳ **S3-4** | div con data-material agua o arena | Derrama agua o arena en una caja de 48×48 px y se disuelve. | Horacio | Hecho | [prototype-roadmap.md](prototype-roadmap.md) · [decision-log.md](../07-audit/decision-log.md) |
| ↳ **S3-5** | /scan ubica y E revela | El panel de luz nace oculto; /scan lo ubica y E lo revela. | Horacio | Hecho | [2026-12-18-scanner-reveals-panel.md](../superpowers/plans/2026-12-18-scanner-reveals-panel.md) |
| ↳ **S3-WOOD** | div con madera o piedra | El div sólido de la ruta de la escalera, de madera o piedra ([D-175](../07-audit/decision-log.md#d-175), [D-183](../07-audit/decision-log.md#d-183)); metal y vidrio quedan después de la slice. | Horacio | Hecho | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **S3-CSS** | S3 · Parte CSS | lightningcss + taffy: cambiar width y caminar sobre el puente más largo. | Horacio | Fuera de la slice / postergado | [engine-evaluation.md](../05-technical/engine-evaluation.md) · [prototype-roadmap.md](prototype-roadmap.md) |
| **X-DEMO** | Demo cruzada de la fase 1 | El div de B aparece en el mundo de A. | Juntos | Hecho | [team-plan.md](team-plan.md) |
| **ART-WF** | Flujo de trabajo del arte | LibreSprite, Piskel y Claude Code; Claude genera la base y Arturo la pule. | Arturo | Hecho | [art-workflow.md](art-workflow.md) |

## Fase 2 · Sistemas de la slice

4–6 semanas. Todos los sistemas que la slice usa, con integración semanal. Estado: **Parcial**. Fuente: [team-plan.md](team-plan.md).

Frente A: objetos rígidos con materiales, romper y unidades sueltas, ceniza, Mímico y Naranjoso, santuario, muerte, Energy, inventario. Frente B: Hacker Mode y Scanner, editor (bloques y libre), recoger y equipar, panel de luz, marca ???, listener de la compuerta, feedback en tres niveles, diálogos de NAVI. Hecho: vida, muerte, fuego, asfixia, enemigos, santuario mínimo, Codex mínimo, SIGN_01, compuerta, cuerpos y materiales (B0 a B3), recoger y volcar. Parcial: Naranjoso y los materiales (B4), patada, empuje, agarrar, inventario, Energy, editor, feedback (falta el sonido), interfaz, ceniza (falta que la madera la deje al arder) y NAVI (globo y líneas; faltan las pistas). Faltan romper, aguante, santuario con cristales, bloques, backup, Tokens y controles reasignables.

| ID | Pieza | Qué es | Responsable | Estado | Fuente |
|---|---|---|---|---|---|
| **HP** | Plan de vida, daño y muerte | Vida, daño y muerte en cinco pasos, H1 a H5; reglas firmes [D-148](../07-audit/decision-log.md#d-148) a [D-152](../07-audit/decision-log.md#d-152). | Arturo | Hecho | [health-plan.md](health-plan.md) |
| ↳ **H1** | H1 · Vida y corazones | Health en cuartos de corazón, 3 corazones, dibujados arriba a la izquierda. | Arturo | Hecho | [health-plan.md](health-plan.md) |
| ↳ **H2** | H2 · Muerte y reaparición | A 0 de vida: sin control, fundido a negro y la sala se reinicia. | Arturo | Hecho | [health-plan.md](health-plan.md) |
| ↳ **H3** | H3 · Daño del entorno: fuego | Tocar fuego 0,3 s prende al jugador; arde y empeora; el agua y la arena lo apagan. | Arturo | Hecho | [health-plan.md](health-plan.md) |
| ↳ **H3b** | H3 · Asfixia | Cabeza tapada por agua o arena: 8 s de aire y luego un cuarto por segundo. | Arturo | Hecho | [health-plan.md](health-plan.md) |
| ↳ **H4** | H4 · Naranjoso y Mímico | Cono de visión, persecución y vida propia; el Mímico es un cofre que muerde. | Arturo | Hecho | [health-plan.md](health-plan.md) |
| ↳ **H4b** | H4 · Ataques | Mordida con aviso, rodada con empujón y Mímico que muerde al abrirlo. | Arturo | Hecho | [health-plan.md](health-plan.md) |
| ↳ **H5** | H5 · Curación y santuarios | E cerca del santuario: lo activa, cura un corazón una vez y devuelve la Energy. | Arturo | Hecho | [health-plan.md](health-plan.md) |
| **CDX** | Codex mínimo | Menú C que pausa, con entradas que se desbloquean al descubrirlas. | Horacio | Hecho | [2026-12-18-codex-minimal.md](../superpowers/plans/2026-12-18-codex-minimal.md) · [decision-log.md](../07-audit/decision-log.md) |
| **SIGN** | Inscripción SIGN_01 | Aparece con la luz; al inspeccionarla muestra ??? y deja la marca en el Codex. | Horacio | Hecho | [2026-12-18-sign-01.md](../superpowers/plans/2026-12-18-sign-01.md) · [decision-log.md](../07-audit/decision-log.md#d-158) |
| **A-CTRL** | Control del jugador completo | Moverse, saltar, patear, empujar, agarrar. | Arturo | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **A-KICK** | Patada y patada cargada | F patea; mantener carga una patada que empuja más. Desarma al Esqueleto y puede eliminar a Naranjoso ([D-189](../07-audit/decision-log.md#d-189)). La cargada gasta aguante ([D-192](../07-audit/decision-log.md#d-192)); sin la barra, no gasta nada. | Arturo | Parcial: patada simple y cargada contra enemigos y objetos (con destello y barra provisorios); rompe objetos (A-DROP) y gasta aguante (A-STAM); falta la cabeza del Esqueleto ([Q-188](../07-audit/open-questions.md#q-188)) | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **A-PUSH** | Empujar y agarrar | Empujar el brasero y el cristal núcleo (lo liviano fácil, lo pesado cuesta, algunos no se mueven); agarrar y soltar con `E` botones, una caja y herramientas ([D-189](../07-audit/decision-log.md#d-189), [Q-189](../07-audit/open-questions.md#q-189)). Arrojar queda para después ([I-51](../07-audit/ideas.md#i-51)). | Arturo | Parcial: empuje con peso en fila, agarrar y soltar una caja con `E`, `F4` de prueba; falta agarrar botones y recipientes, arrojar ([I-51](../07-audit/ideas.md#i-51)) y el brasero y el cristal del santuario | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **A-MAT** | Objetos rígidos con Material | Material con cinco materiales: piedra, madera, metal, vidrio y hielo; el bloque débil es un objeto de poca dureza que suelta su material ([D-183](../07-audit/decision-log.md#d-183)); quitar `Material::Weak` de `codex_core`. | Arturo | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) · [materials-matrix.md](../03-systems/materials-matrix.md) |
| **A-INV** | Inventario mínimo | Slots y cantidades de madera, piedra, frasco y bolsa, por categoría; la vista es la pestaña *Inventario* del Codex ([D-181](../07-audit/decision-log.md#d-181), [D-184](../07-audit/decision-log.md#d-184)). Están el inventario y la pestaña; faltan el cofre de W0 que da madera y frasco, y la bolsa en la pantalla 2. | Arturo | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **A-DROP** | Romper y unidades sueltas | Lo que se rompe suelta sus unidades al suelo; la patada cargada rompe objetos chicos de madera ([D-181](../07-audit/decision-log.md#d-181), [Q-180](../07-audit/open-questions.md#q-180)). | Arturo | Parcial: la patada cargada rompe el `div` de madera (2 golpes, 1 madera) y la caja grande de la sala (3 golpes, 4 madera) y el bloque débil se rompe con 3 simples ([D-200](../07-audit/decision-log.md#d-200)). Falta que el Mímico se pueda vencer a patadas ([Q-211](../07-audit/open-questions.md#q-211)) y la herramienta que rompe un árbol | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **A-ASH** | Ceniza | La madera que arde deja humo y ceniza granular, que flota en el agua ([D-182](../07-audit/decision-log.md#d-182), [D-200](../07-audit/decision-log.md#d-200)). | Arturo | Parcial: la **celda de ceniza** está en la simulación (paso 1), se derrama con el `div` y sostiene, entierra y ahoga como la arena ([D-202](../07-audit/decision-log.md#d-202)); la madera que se consume **deja ceniza y humo** (paso 2, [D-200](../07-audit/decision-log.md#d-200)): hoy 50 % de sus celdas en ceniza y 25 % en humo, y **falta medir** si conviene 50 o 75 % de ceniza. Queda la ceniza que flota en el agua, que no se probó en una escena | [materials-matrix.md](../03-systems/materials-matrix.md) |
| **A-ENER** | Energy real | Base 10, barra con marca de base, recarga en santuario y bayas. | Juntos | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) · [prototype-roadmap.md](prototype-roadmap.md) |
| **A-STAM** | Aguante | Barra física que gasta la patada cargada (después correr, cavar y bracear) y se recupera quieto o con consumibles ([D-192](../07-audit/decision-log.md#d-192), [Q-191](../07-audit/open-questions.md#q-191)). | Arturo | Parcial: contrato `Stamina` en `codex_core` y barra fina junto al jugador; la patada cargada cuesta 35 y sin aguante sale simple, sin quitar vida ([D-200](../07-audit/decision-log.md#d-200)). Falta que gasten correr, cavar y bracear, los consumibles y la barra junto a la Energy (Horacio) | [ideas.md](../07-audit/ideas.md#i-40) |
| **A-BACK** | Backup de sala | Restaurar el intento sin recalcular la reserva ni anular lo confirmado. | Juntos | Abierta / bloqueada | [vertical-slice-spec.md](vertical-slice-spec.md) · [recovery.md](../03-systems/recovery.md) |
| **A-SANC** | Santuario roto con cristales | Inspeccionar 3 cristales y empujar el de role: core: Mastery de W0. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **A-NAR2** | Naranjoso de la slice | Ir tras una baya, flotar en el estanque y volver a su patrulla. Flota, nada y se asfixia; faltan la baya, el estanque y la patrulla. | Arturo | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **B-ED** | Editor completo de la slice | Lo que S3 dejó afuera del editor a propósito. | Horacio | Parcial | [prototype-roadmap.md](prototype-roadmap.md) · [editor-grammar.md](../05-technical/editor-grammar.md) |
| ↳ **B-ED1** | Etiquetas p y span | Parte del recorte de la slice. | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **B-ED2** | Modo bloques / completar | Elegir de una lista; es el editor del joystick. | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) · [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **B-ED3** | Recoger, desarmar o borrar lo creado | Hoy lo creado se queda para siempre. | Juntos | Abierta / bloqueada | [open-questions.md](../07-audit/open-questions.md) |
| ↳ **B-ED4** | Historial de líneas escritas | ↑ ya no está libre (cambia de objeto). | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **B-ED5** | Texto del botón y atributos sin efecto | El texto dentro del botón se ignora; class, type y data-* se admiten sin efecto. | Horacio | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **B-ED6** | Gravedad y superficie de lo creado | Que caiga y se apoye sobre arena o agua. | Juntos | Parcial | [prototype-roadmap.md](prototype-roadmap.md) · [body-material-interaction.md](../03-systems/body-material-interaction.md) |
| ↳ **B-ED7** | Tope de elementos creados | Por ahora sin tope. | Horacio | No iniciado | [decision-log.md](../07-audit/decision-log.md) |
| ↳ **B-ED8** | Costos con material | El editor descuenta la unidad o las gotas además de la Energy, rechaza sin material y acepta `stone` y `ash` ([D-181](../07-audit/decision-log.md#d-181), [D-182](../07-audit/decision-log.md#d-182), [D-183](../07-audit/decision-log.md#d-183)). | Horacio | Hecho | [editor-grammar.md](../05-technical/editor-grammar.md) |
| **B-REC** | Recoger y equipar | `G` recoge unidades sueltas; pestaña *Inventario* del Codex con Equipar y Tirar; el frasco en la mano junta solo unas 150 gotas por segundo y la bolsa junta arena o ceniza con `E` desde los pies; nivel del recipiente junto a la Energy; volcar con el click izquierdo hacia el cursor, a media altura, con el chorro en curva ([D-194](../07-audit/decision-log.md#d-194), [D-195](../07-audit/decision-log.md#d-195), [D-196](../07-audit/decision-log.md#d-196)). La «mano» es un contrato en `codex_core` con agarrar (A-PUSH). Hecho: la pestaña *Inventario* con Equipar y Tirar, la parte del mundo del contrato (`Grid::take_in`, `CollectMaterial`, `SpawnMaterial` y `DropInWorld`), recoger con `G`, juntar y volcar desde la mano, y el nivel en el HUD ([D-181](../07-audit/decision-log.md#d-181), [D-184](../07-audit/decision-log.md#d-184), [D-185](../07-audit/decision-log.md#d-185)). | Horacio | Hecho | [player.md](../03-systems/player.md) · [hand-contract.md](../05-technical/hand-contract.md) |
| **B-GATE** | Compuerta con listener gate-btn | `GATE_01` en la sala de pruebas: visible, se abre con un button id="gate-btn" y queda abierta; el panel muestra `escucha:`, `evento:` y `script: ???`, y un pulso recorre el piso desde el botón hasta lo que lo escucha y lo revela si estaba oculto ([D-170](../07-audit/decision-log.md#d-170) a [D-174](../07-audit/decision-log.md#d-174)). | Horacio | Hecho | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **B-FB** | Feedback en tres niveles | Ícono, frase de NAVI y entrada del Codex por cada resultado ([D-201](../07-audit/decision-log.md#d-201)); falta el sonido ([Q-146](../07-audit/open-questions.md#q-146)). | Horacio | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **B-NAVI** | NAVI: diálogos y pistas | Globo abajo con las líneas que tienen escena en la sala de pruebas ([D-198](../07-audit/decision-log.md#d-198)); faltan las pistas con Q y los Tokens. | Horacio | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **B-TOK** | Tokens de la slice | Empezar con 3; la pista nivel 2 cuesta 1. | Horacio | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **N-4** | Registro de etiquetas desbloqueadas | Para usar una etiqueta o un atributo hay que desbloquearlo, y el desbloqueo se conserva al morir ([D-199](../07-audit/decision-log.md#d-199), [D-026](../07-audit/decision-log.md#d-026), [I-63](../07-audit/ideas.md#i-63)). Las primeras se desbloquean al verlas en un objeto ya hecho, con una frase de NAVI y un código para completar ([D-205](../07-audit/decision-log.md#d-205)); falta decidir cuáles van primero. | Horacio | No iniciado | [creatures-plan.md](creatures-plan.md) |
| **B-HUD** | Interfaz de la slice | Vida, Energy con marca de base y nivel del recipiente (hecho), NAVI, resultado e inventario. | Horacio | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **B-CTRL** | Controles reasignables y mando | Teclado + mouse y joystick; configuración inicial reasignable. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **RM-SIS** | Integración: sistemas (roadmap, fase 2) | Todos los sistemas de la spec existen y se integran en codex_game. | Juntos | Parcial | [prototype-roadmap.md](prototype-roadmap.md) · [team-plan.md](team-plan.md) |
| **BM** | Cuerpos y materiales: un solo modelo (I-35) | Análisis y plan por pasos B0–B5 para que todo cuerpo interactúe con todo material. | Juntos | Parcial | [body-material-interaction.md](../03-systems/body-material-interaction.md) |
| ↳ **B0** | B0 · Decidir [Q-136](../07-audit/open-questions.md#q-136) a [Q-139](../07-audit/open-questions.md#q-139) | Las cuatro preguntas respondidas y registradas. | Juntos | Hecho | [body-material-interaction.md](../03-systems/body-material-interaction.md) |
| ↳ **B1** | B1 · Objetos creados con cuerpo físico | Botones y div caen, se apoyan y flotan o se hunden; el botón se pisa. | Arturo | Hecho | [body-material-interaction.md](../03-systems/body-material-interaction.md) · [objects.rs](../../crates/codex_world/src/objects.rs) |
| ↳ **B2** | B2 · Separar suelo de enterrado | contact::sample distingue suelo de enterrado, sin cambiar aún el movimiento. | Arturo | Hecho | [body-material-interaction.md](../03-systems/body-material-interaction.md) · [contact.rs](../../crates/codex_world/src/contact.rs) |
| ↳ **B3** | B3 · Medio enterrado y cavar | Cavar atravesando (opción A, fantasma); siempre hay salida. | Arturo | Hecho | [body-material-interaction.md](../03-systems/body-material-interaction.md) |
| ↳ **B4** | B4 · Naranjoso lee el material | Flota, se frena y lo cubre la arena; el estanque lo lleva y vuelve. | Arturo | Parcial: usa la física del jugador, respira y tiene idle con vida; faltan sacudirse al estar enterrado, enterrarse al rodar contra la arena, que el Mímico lea el material y probar a mano el estanque | [body-material-interaction.md](../03-systems/body-material-interaction.md) |
| ↳ **B5** | B5 · Cavar moviendo granos | Solo si el cavar fantasma no convence, midiendo el rendimiento. | Arturo | Planificado | [body-material-interaction.md](../03-systems/body-material-interaction.md) |
| **KI** | Problemas conocidos (K-xx) | Lo que se ve fallar jugando y no se arregló. | Arturo | Parcial | [known-issues.md](known-issues.md) |
| ↳ **K-01** | K-01 · El personaje vibra sobre la arena | Parado sobre arena el personaje se apoya sin rebotar. | Arturo | Hecho | [known-issues.md](known-issues.md) |
| ↳ **K-02** | K-02 · La asfixia empieza con el agua al cuello | El aire se mide en la banda de la nariz. | Arturo | Hecho | [known-issues.md](known-issues.md) |
| ↳ **K-04** | K-04 · Los objetos no tienen fricción ni inclinación | Un botón sobre la arena queda derecho y no resbala. | Arturo | No iniciado | [known-issues.md](known-issues.md) |
| ↳ **K-05** | K-05 · El agua no actúa como agua con los cuerpos | No frena la caída ni hace flotar bien; el charco no frena al caminar. | Arturo | No iniciado | [known-issues.md](known-issues.md) |
| **K-03** | Rendimiento con mucho material | `codex_sim` optimizada en `dev`, bloques quietos que duermen y tope de tiempo por cuadro: la montaña de arena pasó de 28 a 194 FPS en `debug`. | Arturo | Hecho | [s1-simulation-plan.md](s1-simulation-plan.md#mucho-material) |

## Fase 3 · Armado de la slice

2–3 semanas. Pantalla 1 y pantalla 2 completas, con las cuatro soluciones de la pared. Estado: **No iniciado**. Fuente: [team-plan.md](team-plan.md).

Frente A: pantalla 1 completa. Frente B: pantalla 2 completa. Juntos: las cuatro soluciones de la pared funcionando. En el roadmap es la Integración: armado: W0 con Mímico y santuario; W1 con luz, secreto, Naranjoso y pared. Al empezarla se decide sobre herramientas de IA para sprites.

| ID | Pieza | Qué es | Responsable | Estado | Fuente |
|---|---|---|---|---|---|
| **RM-INT** | Integración: armado (roadmap, fase 3) | W0 con Mímico y santuario; W1 con luz, secreto, Naranjoso y pared. | Juntos | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| **ART-IA** | Decidir herramientas de IA para sprites | Al empezar la fase 3, cuando se sepa cuántos sprites faltan ([D-159](../07-audit/decision-log.md#d-159)). | Juntos | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) · [art-workflow.md](art-workflow.md) |
| **ART-JUG** | Jugador: animaciones que faltan | Hay parado y caminar (20×32 px). Faltan saltar, golpe, muerte, descansar. | Arturo | Parcial | [prototype-roadmap.md](prototype-roadmap.md) · [art-style-guide.md](../00-overview/art-style-guide.md) |
| **ART-NAR** | Naranjoso | Base CC0 de 32×32 (Sprite Pack 6, 4 - Orange) con idle, caminar, golpe y rodar. | Arturo | Parcial | [prototype-roadmap.md](prototype-roadmap.md) · [art-style-guide.md](../00-overview/art-style-guide.md) |
| **ART-MIM** | Mímico | Sin base: diseñarlo. | Arturo | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| **ART-NAVI** | NAVI y NULL: identidad visual | NAVI tiene un retrato provisorio de píxeles en el globo ([D-198](../07-audit/decision-log.md#d-198)); faltan su identidad definitiva y la de NULL. | Arturo | Parcial | [art-direction.md](../00-overview/art-direction.md) · [art-pending.md](../00-overview/art-pending.md) |
| **ART-OBJ** | Objetos de escena | Santuario, panel de luz, estanque, pared con compuerta, andamio, SIGN_01. | Arturo | No iniciado | [prototype-roadmap.md](prototype-roadmap.md) |
| **ART-MAT** | Materiales e inventario | Frasco con su nivel y en la mano, bolsa, unidades sueltas, íconos del inventario, `div` de piedra y ceniza ([D-181](../07-audit/decision-log.md#d-181)). | Arturo | No iniciado | [art-style-guide.md](../00-overview/art-style-guide.md) |
| **ART-SND** | Sonido básico | Sin responsable ([Q-146](../07-audit/open-questions.md#q-146)). | A decidir | No iniciado | [team-plan.md](team-plan.md) |
| **ART-NULL** | Interferencia de NULL al salir | Unos segundos de silencio y la interferencia final. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |

## Fase 4 · Playtest

1–2 semanas. Cinco o más jugadores, medir V-1 a V-10. Estado: **No iniciado**. Fuente: [team-plan.md](team-plan.md).

Observar al menos cinco partidas sin guiar la ruta, con la consigna «Encontrá cómo llegar al otro lado». Revisar V-1 a V-10 y decidir qué ajustar. No se inicia el MVP automáticamente.

| ID | Pieza | Qué es | Responsable | Estado | Fuente |
|---|---|---|---|---|---|
| **VAL-PRE** | Chequeo antes de invitar jugadores | Cada ruta sin Tokens, con y sin la madera del cofre, y tras morir. | Juntos | No iniciado | [validation-metrics.md](validation-metrics.md) |
| **PT** | Playtest con cinco o más personas | Consigna: «Encontrá cómo llegar al otro lado». Sin sugerir rutas ni señalar ???. | Juntos | No iniciado | [validation-metrics.md](validation-metrics.md) · [prototype-roadmap.md](prototype-roadmap.md) |
| ↳ **V-1** | V-1 · ¿Moverse, saltar y patear se siente bien? | Explora sin frustrarse en la pantalla 1. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-2** | V-2 · ¿Se entienden las capas ocultas? | Usa el Scanner antes de que NAVI se lo pida dos veces. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-3** | V-3 · ¿Se entiende qué creó? | Distingue lo que apareció al escribir de lo que pasó al pulsar. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-4** | V-4 · ¿Hay varias soluciones? | De 5 jugadores, al menos 3 rutas distintas. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-5** | V-5 · ¿El feedback explica por qué? | Con gatebtn entiende el error sin ayuda. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-6** | V-6 · ¿Distingue estructura de cosa física? | Entiende por qué un div suelto no es plataforma y uno de madera sí. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-7** | V-7 · ¿El tono funciona? | NAVI acompaña sin tapar; Naranjoso sorprende sin ser injusto. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-8** | V-8 · ¿Cuándo ocurre la primera intervención? | Scanner <5 min, lectura HTML <10, primera creación a los 10–15. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-9** | V-9 · ¿El secreto invita a volver? | Quien inspecciona ??? entiende que puede seguir y recuerda la marca. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| ↳ **V-10** | V-10 · ¿Morir inhibe la exploración? | Tras reintentar, ¿sigue probando variantes? | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **REV** | Revisión y ajustes | Decidir qué ajustar; no iniciar el MVP automáticamente. | Juntos | No iniciado | [validation-metrics.md](validation-metrics.md) |

## Después de la slice

Lo que la slice deja afuera a propósito: S2, CSS, generación, hub, MVP. Estado: **Fuera de la slice / postergado**. Fuente: [prototype-roadmap.md](prototype-roadmap.md).

Hasta la revisión del playtest no se hacen S2 (sandbox de JS), el resto de S3 (CSS), generación completa, hub ni MVP. Tampoco NULL salvo la interferencia final, virus, esqueleto, zombie, Memory, Fragmentos, letras posteriores a la N ni inglés.

| ID | Pieza | Qué es | Responsable | Estado | Fuente |
|---|---|---|---|---|---|
| **ENT-B** | Pruebas de mesa del Archivo de rutas | Probar en mesa tres misiones del Archivo de rutas. | Juntos | Fuera de la slice / postergado | [quest-catalog.md](../04-content/quest-catalog.md) · [quests](../04-content/quests/) |
| ↳ **QST-BC** | Broken Connection · Q-HTML-02 | Misión de W1, después de la compuerta. | Juntos | Fuera de la slice / postergado | [broken-connection.md](../04-content/quests/broken-connection.md) |
| ↳ **QST-GB** | Growing Bridge · Q-CSS-01 | Misión de W2, ala del Archivo. | Juntos | Fuera de la slice / postergado | [growing-bridge.md](../04-content/quests/growing-bridge.md) |
| ↳ **QST-WH** | The Way Home · Q-JS-07 | Regreso opcional al Archivo de W1 desde W3. | Juntos | Fuera de la slice / postergado | [the-way-home.md](../04-content/quests/the-way-home.md) |
| ↳ **QST-UF** | Unbreakable Floor | Quest de W3: HTML + CSS + JS + materiales. | Juntos | Fuera de la slice / postergado | [unbreakable-floor.md](../04-content/quests/unbreakable-floor.md) |
| **S2** | S2 · Sandbox de JavaScript | Embeber rquickjs o boa; cortar un while(true) sin congelar el juego. | A decidir | Fuera de la slice / postergado | [engine-evaluation.md](../05-technical/engine-evaluation.md) · [team-plan.md](team-plan.md) |
| **MVP** | MVP | Probar la progresión durante una porción mayor de la campaña. | Juntos | Fuera de la slice / postergado | [mvp-and-vertical-slice.md](mvp-and-vertical-slice.md) |
| **GEN** | Generación procedural, hub y restauración | Fuera de la slice. | A decidir | Fuera de la slice / postergado | [vertical-slice-spec.md](vertical-slice-spec.md) |

## Los dos niveles de la slice

Pantalla 1 (final de W0) y pantalla 2 (primera sala de W1), según la [spec](vertical-slice-spec.md). Se arman en la fase 3: el team-plan da la pantalla 1 al frente A y la 2 al frente B. Los mapas son de Arturo ([D-107](../07-audit/decision-log.md#d-107)).

### Pantalla 1 · Final de W0, «El despertar»

5–10 minutos hasta el santuario. Exploración, tono e inspección sin escribir. Inicio → zona de salto → sala del cofre → pasillo oscuro → santuario. W0 es breve y de solo lectura ([D-124](../07-audit/decision-log.md#d-124)): Scanner antes de 5 min, HTML visible antes de 10. Si se muere antes del santuario se vuelve al inicio.

Responsable: **Arturo**. Fuente: [vertical-slice-spec.md](vertical-slice-spec.md) · [world-structure.md](../01-narrative/world-structure.md).

| ID | Elemento | Qué es | Responsable | Estado | Fuente |
|---|---|---|---|---|---|
| **MAP-1** | Mapa de la pantalla 1 | Mapa en LDtk o Tiled. | Arturo | No iniciado | [team-plan.md](team-plan.md) · [engine-evaluation.md](../05-technical/engine-evaluation.md) |
| **BG-1** | Fondo y ambientación de W0 | Estructuras incompletas, luces que parpadean, mecanismos detenidos y restos de interfaces. | Arturo | No iniciado | [world-structure.md](../01-narrative/world-structure.md) · [art-style-guide.md](../00-overview/art-style-guide.md) |
| **TIL-1** | Tiles y texturas de W0 | Plataformas rotas, piso, bloque débil, ruinas. | Arturo | No iniciado | [team-plan.md](team-plan.md) · [art-style-guide.md](../00-overview/art-style-guide.md) |
| **Z1-1** | Inicio | Una pantalla vieja se enciende; mensaje entrecortado de una IA sin nombre. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z1-2** | Zona de salto | Plataformas rotas, huecos y un bloque débil de piedra que se rompe a patadas y suelta piedra. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z1-3** | Sala del cofre | Dos cofres iguales; NAVI da el Scanner; uno es el Mímico. | Arturo | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z1-4** | Pasillo oscuro | Un panel apagado: al inspeccionarlo aparece su HTML de solo lectura y se enciende al tocarlo. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z1-5** | Santuario roto | Inspeccionar 3 cristales y empujar el núcleo a su lugar. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |

### Pantalla 2 · Primera sala de W1, «La compuerta»

10–20 minutos. Crear, sortear a Naranjoso y cruzar la pared por cualquier vía. Santuario → panel de luz → Naranjoso → estanque → pared y compuerta → salida, con la inscripción ??? y el andamio como desvíos. La práctica y la pared son dos momentos de una misma pantalla. Se reaparece en el santuario con Energy base; la plantilla solo varía posiciones de Naranjoso, bayas y gotera.

Responsable: **Horacio**. Fuente: [vertical-slice-spec.md](vertical-slice-spec.md) · [world-structure.md](../01-narrative/world-structure.md).

| ID | Elemento | Qué es | Responsable | Estado | Fuente |
|---|---|---|---|---|---|
| **MAP-2** | Mapa de la pantalla 2 | Mapa en LDtk o Tiled, con la plantilla que varía posiciones. | Arturo | No iniciado | [team-plan.md](team-plan.md) |
| **BG-2** | Fondo y ambientación de W1 | HTML = estructura y nodos; «reconstruir espacios y carteles». | Arturo | No iniciado | [world-structure.md](../01-narrative/world-structure.md) · [art-direction.md](../00-overview/art-direction.md) |
| **TIL-2** | Tiles y texturas de W1 | Piedra, madera mojada, agua profunda, andamio, compuerta. | Arturo | No iniciado | [team-plan.md](team-plan.md) |
| **Z2-1** | Zona segura y panel de luz | /scan ubica el panel oculto, E lo revela, button id="light-btn" lo enciende. | Horacio | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-2** | Inscripción ??? (SIGN_01) | Casi ilegible; muestra ??? en la propiedad que requiere CSS. | Horacio | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-3** | Naranjoso en su patrulla | Va tras una baya; al ver al jugador inclina la cabeza y lo persigue. | Arturo | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-4** | Estanque | Agua profunda con barra de aire. | Arturo | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-5** | Pared | Piedra (hardness 60), madera mojada y bloque débil de piedra escondido (hardness 5, suelta piedra). | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-6** | Compuerta | Listener ya escrito que espera gate-btn. La mecánica está hecha (B-GATE); faltan su posición en el mapa y el arte. | Horacio | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-7** | Gotera | Mantiene mojada la madera: mojada no arde. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-8** | Brasero | Fuente de calor Movable que se empuja. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-9** | Andamio | Contenedor: lo que se construye adentro es sólido. | Juntos | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-10** | Reserva de madera | Estante que ofrece la madera que falta para la escalera, hasta 3; se fija al entrar. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-11** | Bayas de datos | +1 Energy cada una, tres en total. | Arturo | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-12** | Salida | Alcanzarla después de encender la luz. | Horacio | No iniciado | [vertical-slice-spec.md](vertical-slice-spec.md) |
| **Z2-13** | Bolsa | Recipiente para arena y ceniza, uno por vez ([D-181](../07-audit/decision-log.md#d-181)). Junta y vuelca arena y ceniza; vacía, toma la que más toque ([D-202](../07-audit/decision-log.md#d-202)). Falta ubicarla en la pantalla 2. | Arturo | Parcial | [vertical-slice-spec.md](vertical-slice-spec.md) |

### Las cuatro soluciones de la pared

El motor evalúa la posición, no la ruta ni el código ([D-003](../07-audit/decision-log.md#d-003)). Aceptar también otras combinaciones que alcancen la salida. Ninguna salida puede omitir la primera creación ni quedar bloqueada. Las rutas se llaman R-S1 a R-S4 ([D-163](../07-audit/decision-log.md#d-163)).

| ID | Ruta | Qué pide | Responsable | Estado |
|---|---|---|---|---|
| **R-S1** | Ruta S1 · HTML: el botón que falta | Leer el listener y escribir button id="gate-btn". Cuesta 1 Energy. | Horacio | No iniciado |
| **R-S2** | Ruta S2 · Materiales: fuego | Cortar la gotera, esperar que la madera se seque y empujar el brasero. | Arturo | No iniciado |
| **R-S3** | Ruta S3 · Física: patadas | Descubrir el bloque débil y romperlo a patadas; paso bajo junto al agua. | Arturo | No iniciado |
| **R-S4** | Ruta S4 · HTML + material: escalera | Apilar div de madera (o de piedra) dentro del andamio con la madera disponible. | Juntos | No iniciado |

## Preguntas que frenan piezas

| Pregunta | Tema | Quién decide | Estado |
|---|---|---|---|
| [Q-144](../07-audit/open-questions.md#q-144) | ¿Es el «escaneo de área» E3? | Horacio | Abierta / bloqueada |
| [Q-146](../07-audit/open-questions.md#q-146) | Arte y mapas: Arturo ([D-107](../07-audit/decision-log.md#d-107)); quedan sonido y diálogos. | Juntos | Parcial |
| [Q-16](../07-audit/open-questions.md#q-16) | Resolución 320×180 provisoria hasta medir en el equipo de Horacio. | Juntos | Parcial |
| [Q-180](../07-audit/open-questions.md#q-180) | Cuántas patadas rompen cada objeto y cuánto suelta. | Juntos | Provisoria ([D-200](../07-audit/decision-log.md#d-200)) |
| [Q-181](../07-audit/open-questions.md#q-181) | Cuánta ceniza y para qué más sirve. | Juntos | Provisoria ([D-200](../07-audit/decision-log.md#d-200)) |
| [Q-191](../07-audit/open-questions.md#q-191) | Cómo es el aguante: qué lo gasta y cómo se recupera. | Juntos | Provisoria ([D-200](../07-audit/decision-log.md#d-200)) |
| [Q-210](../07-audit/open-questions.md#q-210) | Cómo se consiguen las primeras etiquetas; frenaba N-4. | Juntos | Resuelta ([D-205](../07-audit/decision-log.md#d-205)); falta que la vea Horacio |
| [Q-132](../07-audit/open-questions.md#q-132) | Aplicado provisoriamente: 3 cuartos. | Juntos | Abierta / bloqueada |
| [Q-135](../07-audit/open-questions.md#q-135) | Hoy un corazón, una sola vez. | Juntos | Abierta / bloqueada |
| [Q-134](../07-audit/open-questions.md#q-134) | Opciones: (a) se oculta, (b) se conserva, (c) se oculta pero queda conocido. | Juntos | Abierta / bloqueada |
| [Q-124](../07-audit/open-questions.md#q-124) | Se decide con Arturo cuando exista agarrar y soltar. | Juntos | Abierta / bloqueada |
| [Q-125](../07-audit/open-questions.md#q-125) | Mantener R choca con escribir; propuesta /restore. | Horacio | Abierta / bloqueada |
| [Q-28](../07-audit/open-questions.md#q-28) | Parcial → [D-019](../07-audit/decision-log.md#d-019). | Horacio | Parcial |
| [Q-118](../07-audit/open-questions.md#q-118) | Comparar variando cuánto camino se repite al morir. | Horacio | Abierta / bloqueada |
| [Q-119](../07-audit/open-questions.md#q-119) | Información de NULL al matar, reparar o evadir. | Juntos | Abierta / bloqueada |
| [Q-120](../07-audit/open-questions.md#q-120) | ¿Guiaba perdidos o transportaba datos? | Arturo | Abierta / bloqueada |

## Cómo se mantiene

- Al integrar un PR, actualizar el estado de sus piezas.
- Al decidir una pregunta, cambiar las piezas que dependen de ella y registrar la `D-xxx`.
- Cuando Arturo y Horacio confirmen los responsables, quitar la marca de propuesta de esa sección.

