# Registro de decisiones

> Inmutable: no se editan decisiones; una decisión nueva puede **reemplazar** a otra (`Reemplaza: D-xxx`).

## Formato

```markdown
## D-xxx — <título>
- Fecha: YYYY-MM-DD
- Responde: Q-xx (resuelve C-xx, R-xx, G-xx)
- Decisión: …
- Alternativas descartadas: …
- Motivo: …
- Documentos actualizados: …
```

---

<a id="d-001"></a>
## D-001 — Aprendizaje progresivo
- Fecha: 2026-12-15 (heredada de la fuente)
- Responde: — (principio firme en [00 §0])
- Decisión: la complejidad se introduce por capas; el jugador nunca enfrenta un concepto sin la preparación previa.
- Documentos: [philosophy](../02-pedagogy/philosophy.md)

<a id="d-002"></a>
## D-002 — Experimentación sin penalización desproporcionada
- Fecha: 2026-12-15 (heredada de la fuente)
- Responde: — (principio firme en [00 §0])
- Decisión: equivocarse produce feedback legible y no bloquea permanentemente.
- Documentos: [quest-cycle](../02-pedagogy/quest-cycle.md)

<a id="d-003"></a>
## D-003 — Soluciones múltiples; evaluación por estado
- Fecha: 2026-12-15 (heredada de la fuente)
- Responde: — (principio firme en [00 §0], [00 §7], [02 §8])
- Decisión: las quests evalúan un estado objetivo verificable, no una implementación única.
- Nota: su alcance exacto en Mastery está abierto ([Q-12](open-questions.md#q-12)).
- Documentos: [challenges-and-evaluation](../02-pedagogy/challenges-and-evaluation.md)

<a id="d-004"></a>
## D-004 — Separación técnicamente correcta HTML/CSS/JS/Física
- Fecha: 2026-12-15 (heredada de la fuente)
- Responde: — (principio firme en [00 §0], [00 §6])
- Decisión: HTML = estructura; CSS = presentación/layout; JS = comportamiento vía APIs; la física/material solo cambia por simulación o World API. La ficción nunca enseña una equivalencia falsa.
- Nota: la interpretación de "layout" respecto a colisiones está abierta ([Q-06](open-questions.md#q-06)).
- Documentos: [universal-interaction](../03-systems/universal-interaction.md)

<a id="d-005"></a>
## D-005 — Todo objeto puede inspeccionarse
- Fecha: 2026-12-15 (heredada de la fuente)
- Responde: — (principio firme en [00 §0])
- Decisión: todo objeto accesible es inspeccionable.
- Nota: ver [C-03](contradictions.md#c-03) sobre objetos "no accesibles".
- Documentos: [hacker-mode](../03-systems/hacker-mode.md)

<a id="d-006"></a>
## D-006 — NAVI es guionada (sin LLM real por ahora)
- Fecha: 2026-12-15
- Responde: Q-03 (resuelve G-10; mitiga R-11; encamina C-06)
- Decisión: NAVI es un sistema **autorado**: pistas, explicaciones, revisiones y fragmentos de código escritos por diseño para cada quest/objeto. Sus errores (p. ej. `<buttonn>`) son **deliberados y autorados**, no fallos reales.
- Alternativas descartadas: LLM real (costo, latencia, dependencia de conexión, imposible de balancear, salidas fuera de la API); híbrido (pospuesto, no descartado para el futuro).
- Motivo: control total del balance y de la pedagogía; funciona offline.
- Documentos actualizados: [navi](../01-narrative/navi.md), [tokens-and-assistance](../03-systems/tokens-and-assistance.md)

<a id="d-007"></a>
## D-007 — El mundo se pausa al editar código / Hacker Mode
- Fecha: 2026-12-15
- Responde: Q-05 (resuelve G-03)
- Decisión: abrir el editor o Hacker Mode **detiene el tiempo del mundo**. Los desafíos de timing se resuelven escribiendo código que se ejecuta **después** (automatización), nunca exigiendo tipear rápido.
- Alternativas descartadas: tiempo real (presión de tipeo, injusto para principiantes), cámara lenta.
- Motivo: escribir un bloque completo bajo presión es una barrera de sintaxis, contraria a D-001.
- Consecuencia de diseño: los jefes y peligros se diseñan como **puzzles de preparación** (planificar → ejecutar → observar), no de reflejos con el editor abierto. El plataformeo sigue teniendo reflejos fuera del editor.
- Documentos actualizados: [core-loop](../00-overview/core-loop.md), [bosses](../01-narrative/bosses.md)

<a id="d-008"></a>
## D-008 — Los mecanismos ya traen lógica; los mundos viejos esconden potencial para herramientas futuras
- Fecha: 2026-12-15
- Responde: Q-07 (resuelve C-02 en su parte de comportamiento; responde parcialmente Q-09)
- Decisión:
  1. En World 1 un `<button>` creado por el jugador funciona **solo porque el mecanismo ya tiene un listener** esperando un elemento con cierto `id`/`class` (visible al inspeccionar). HTML aporta estructura; la lógica ya existía.
  2. Tras aprender JS, el jugador **puede volver** a World 1 y **leer y modificar ese listener original** (cambiar qué hace el botón, a qué reacciona, qué abre).
  3. Los mundos tempranos contienen **elementos "dormidos"**: parecen decorativos, pero tienen propiedades, eventos o estructura que solo se vuelven legibles/modificables con herramientas posteriores (CSS Override, JS Injection, inspección avanzada). Volver con conocimiento nuevo abre secretos, atajos y contenido ("knowledge locks", estilo metroidvania de conocimiento).
- Implicancias: se confirma el **backtracking** como pilar; cada mundo necesita un catálogo de elementos dormidos y qué herramienta los despierta; hay que cuidar [R-17](game-breaking-risks.md#r-17) (recompensas) y que modificar listeners viejos no genere softlocks ([R-09](game-breaking-risks.md#r-09)).
- Documentos actualizados: [curriculum-html](../02-pedagogy/curriculum-html.md), [world-structure](../01-narrative/world-structure.md)

<a id="d-009"></a>
## D-009 — Código real + extensiones del juego separadas
- Fecha: 2026-12-15
- Responde: Q-02 (aceptada en principio; detalle de gramática por mundo pendiente → G-06)
- Decisión: el jugador escribe **sintaxis real** de HTML/CSS/JS que funciona en un navegador. Lo exclusivo del juego vive aparte, bajo `world.*`, y **nunca se disfraza de real** (no existen propiedades CSS inventadas como `hardness`). The Codex marca cada entrada como "Web real" o "Solo en THE CODEX".
- Documentos: [editor](../05-technical/editor.md#código-real--extensiones-del-juego-d-009)

<a id="d-010"></a>
## D-010 — El mundo como sitio web: sala = documento, mapa = sitemap
- Fecha: 2026-12-15
- Responde: Q-04 (aceptada en principio; tamaño de sala, hub y límites entre regiones pendientes) · Resuelve G-01 en lo conceptual
- Decisión: mundo = sitio; región = sección; **sala = documento**; objeto = elemento; conexión entre salas = `<a>`. El jugador ve pixel art; Hacker Mode es el "Inspeccionar elemento". El mapa crece al **reparar enlaces** rotos. El alcance de selectores y World API es la sala actual.
- Documentos: [world-map](../01-narrative/world-map.md)

<a id="d-011"></a>
## D-011 — CSS afecta lo que lee presentación/layout, nunca el material
- Fecha: 2026-12-15
- Responde: Q-06 (aceptada en principio; lista de entidades `LayoutBound` y topes pendientes) · Resuelve C-01 en lo conceptual
- Decisión: CSS afecta (1) el render, (2) la colisión de entidades `LayoutBound`, (3) dispositivos diseñados para leer presentación (sensores de color, cámaras). `transform` es solo visual. Nunca afecta dureza, temperatura, peso, conductividad, salud, materia simulada, al jugador ni otras salas.
- Documentos: [css-world-effects](../03-systems/css-world-effects.md)

<a id="d-012"></a>
## D-012 — Permisos por propiedad
- Fecha: 2026-12-15
- Responde: Q-08 (aceptada en principio; tablas por tipo de entidad y costos pendientes) · Mitiga R-01–R-04
- Decisión: cada propiedad declara lectura, escritura, rango, nivel de acceso y costo en Energy. Jugador sellado; condiciones de victoria calculadas (no asignables); jefes solo exponen puntos débiles; alcance = sala; capacidades no se cambian por código; objetos críticos `Protected`.
- Documentos: [property-permissions](../03-systems/property-permissions.md)

<a id="d-013"></a>
## D-013 — Motor: Rust (Bevy como candidato), validado por spikes
- Fecha: 2026-12-15
- Responde: Q-01 (parcial: plataforma de distribución pendiente)
- Decisión: el proyecto se construye en **Rust**, priorizando rendimiento en ejecución (simulación de materiales). **Bevy** es el motor candidato. La elección final de librerías se valida con los spikes S0–S3 de [engine-evaluation](../05-technical/engine-evaluation.md).
- Contexto: el diseñador no tiene experiencia previa en Rust ni Bevy → se agrega un spike de aprendizaje (S0) y se acepta una iteración inicial más lenta.
- Alternativas descartadas: TypeScript/web puro (menor rendimiento en la simulación). Se mantiene como **plan B** el híbrido (núcleo Rust + interfaz web) si el sandbox JS (S2) o el editor de código resultan inviables en Rust.
- Documentos: [engine-evaluation](../05-technical/engine-evaluation.md)

<a id="d-014"></a>
## D-014 — Plataforma: PC primero, web posible después
- Fecha: 2026-12-15
- Responde: Q-01 (cierra la parte de plataforma)
- Decisión: el objetivo inicial es **PC nativo** (Windows primero). No se descarta una versión web: Bevy compila a WebAssembly, así que se mantienen **reglas de compatibilidad** baratas desde el inicio (ver [engine-evaluation](../05-technical/engine-evaluation.md#compatibilidad-futura-con-navegador)).
- Alternativas descartadas: web como plataforma primaria.

<a id="d-015"></a>
## D-015 — Jugador: muerte, verbos físicos, patadita e inventario
- Fecha: 2026-12-15
- Responde: Q-10 (resuelve C-13 y G-04 en lo básico; G-16)
- Decisión:
  1. El jugador **tiene vida y puede morir**; reaparece en la entrada de la sala.
  2. Verbos físicos: **agarrar, soltar, empujar y cargar** objetos.
  3. **Patadita**: ataque mínimo. Baja un poco de vida a enemigos y rompe objetos **muy débiles** solo con varias patadas. "Es y no es inútil": nunca es la solución principal.
  4. **Inventario** con categorías para guardar una gran variedad de elementos útiles para otras cosas.
- Documentos: [player](../03-systems/player.md)

<a id="d-016"></a>
## D-016 — Restaurar backup de sala + objetos protegidos
- Fecha: 2026-12-15
- Responde: Q-11 (resuelve C-12; mitiga R-09)
- Decisión: siempre está disponible **"Restaurar backup"** de la sala actual (diegético). Los objetos imprescindibles para avanzar están marcados `Protected`. No hay deshacer granular.
- Documentos: [recovery](../03-systems/recovery.md)

<a id="d-017"></a>
## D-017 — Quests abiertas; Mastery de fin de mundo exige el concepto
- Fecha: 2026-12-15
- Responde: Q-12 (resuelve C-04; mitiga R-10)
- Decisión: en general **cualquier ruta válida vale**. Al final de cada mundo hay un **desafío de Mastery** cuyo estado objetivo **solo se puede producir con el concepto de ese mundo** (sigue evaluándose por estado, no por líneas de código).
- Documentos: [challenges-and-evaluation](../02-pedagogy/challenges-and-evaluation.md)

<a id="d-018"></a>
## D-018 — Taxonomía de recursos
- Fecha: 2026-12-15
- Responde: Q-14 (resuelve C-07)
- Decisión: **Tokens** = solo para pagarle a NAVI. **Energy** = lo que gasta el jugador al ejecutar código / escribir propiedades. **Electricity** = fenómeno físico. **Data** = lo que circula por conexiones.
- Documentos: [resources](../03-systems/resources.md)

<a id="d-019"></a>
## D-019 — Fuentes de Energy: comida, desafíos chicos y monstruos
- Fecha: 2026-12-15
- Responde: Q-28 (parcial: qué consume Energy y reaparición de monstruos pendientes → Q-33, Q-34)
- Decisión: la Energy se obtiene (1) **comiendo** (consumibles del inventario), (2) resolviendo **quizzes o desafíos chicos**, (3) **derrotando monstruitos** que deambulan. Se mantienen la regeneración lenta, los cargadores y el máximo ampliable.
- Riesgos abiertos: farming de monstruos ([R-22](game-breaking-risks.md#r-22)), Energy escasa que frena la experimentación ([C-17](contradictions.md#c-17)).
- Documentos: [resources](../03-systems/resources.md)

<a id="d-020"></a>
## D-020 — Inventario: slots por categoría, ampliable hasta un tope; líquidos en contenedores limitados
- Fecha: 2026-12-15
- Responde: Q-29
- Decisión: slots por categoría que **se amplían de forma incremental** con el progreso, **hasta un tope**. Los líquidos siempre van en un contenedor, y hay un **límite de contenedores** en el inventario.
- Documentos: [player](../03-systems/player.md#inventario)

<a id="d-021"></a>
## D-021 — Muerte: volver a la entrada; posible pérdida de objetos (lógica roguelike, a definir)
- Fecha: 2026-12-15
- Responde: Q-30 (parcial: alcance de lo "roguelike" pendiente → Q-32)
- Decisión: al morir el jugador **vuelve a la entrada de la sala**. Se evalúa que **pierda algunos objetos** del inventario, con una lógica de tipo roguelike cuyo alcance falta definir. Nunca se pierde conocimiento (The Codex) ni herramientas de acceso.
- Documentos: [player](../03-systems/player.md#vida-y-muerte), [recovery](../03-systems/recovery.md)

<a id="d-022"></a>
## D-022 — Se suman Memory y Fragmentos de memoria (provisorio)
- Fecha: 2026-12-15
- Responde: Q-31
- Decisión: **Memory** = cupo de scripts activos a la vez, ampliable. **Fragmentos de memoria** = coleccionables narrativos, no gastables. Provisorios: se quitan si no aportan en prototipos.
- Documentos: [resources](../03-systems/resources.md)

<a id="d-023"></a>
## D-023 — Estructura roguelite: runs, santuarios y generación por plantillas
- Fecha: 2026-12-15
- Responde: Q-32 (resuelve C-18) · **Reemplaza parcialmente: D-021** (la muerte ya no devuelve a la entrada de la sala, sino al último santuario)
- Decisión:
  1. Al morir, el jugador **vuelve al último santuario** alcanzado (pocos por mundo). No hay vuelta al "cero absoluto" una vez pasado un santuario.
  2. El tramo entre ese santuario y el punto de muerte **se regenera**: salas, monstruos y comida.
  3. Los niveles se **generan al azar respetando el orden de mundos y conceptos**. Las salas de quest/puzzle y los elementos dormidos se construyen a partir de **plantillas autoradas** que el generador combina y varía; nunca se generan puzzles desde cero.
  4. La progresión de aprendizaje se conserva: repetir un tramo refuerza lo aprendido, y la variación de parámetros obliga a **entender** y no a memorizar.
- Alternativas descartadas: muerte permanente sin santuarios; generación libre de puzzles.
- Motivo (diseñador): penalizar la muerte y que repetir la secuencia acelere y fije el aprendizaje.
- Pendiente: qué persiste al morir (Q-35), cantidad/ubicación de santuarios (Q-36), granularidad de la generación (Q-37), recompensas al repetir (Q-38).
- Documentos: [runs-and-death](../03-systems/runs-and-death.md)

<a id="d-024"></a>
## D-024 — Monstruos: no reaparecen dentro de una run; especiales regenerables
- Fecha: 2026-12-15
- Responde: Q-34 (mitiga R-22)
- Decisión: un monstruo muerto **queda muerto** hasta que el tramo se regenere por la muerte del jugador. Existen **monstruos especiales** con capacidad de regenerarse (excepcionales y diseñados como tales).
- Documentos: [runs-and-death](../03-systems/runs-and-death.md)

<a id="d-025"></a>
## D-025 — Comida finita; solo se regenera con el tramo
- Fecha: 2026-12-15
- Responde: — (resuelve R-24)
- Decisión: la comida es **finita**. Solo vuelve a aparecer cuando el tramo se regenera tras la muerte del jugador.
- Documentos: [resources](../03-systems/resources.md)

<a id="d-026"></a>
## D-026 — Qué se conserva al morir
- Fecha: 2026-12-15
- Responde: Q-35 (mitiga R-25)
- Decisión: al morir se **conservan** The Codex, herramientas encontradas, llaves y Fragmentos de memoria. **Se pierde todo lo demás** (consumibles, materiales, componentes). La Energy vuelve a un **valor base**, que se evalúa **aumentar a medida que se avanza** en el juego (→ Q-42).
- Documentos: [runs-and-death](../03-systems/runs-and-death.md)

<a id="d-027"></a>
## D-027 — Generación con máxima variedad y anti-repetición
- Fecha: 2026-12-15
- Responde: Q-37 (mitiga R-27, R-28)
- Decisión: varían el orden de las salas **y** los parámetros de cada puzzle dentro de los rangos de su plantilla. Objetivo de diseño: que al entrar por sexta vez **no toquen puzzles ni preguntas ya vistos** en las partidas anteriores. Se logra con un pool grande de plantillas, composición de mecánicas, parámetros variables y un **historial de lo visto** que el generador evita.
- Documentos: [runs-and-death](../03-systems/runs-and-death.md#variedad-y-anti-repetición)

<a id="d-028"></a>
## D-028 — Repetir un tramo no paga lo mismo
- Fecha: 2026-12-15
- Responde: Q-38 (mitiga R-26)
- Decisión: los **Tokens** de una quest se dan **solo la primera vez** por partida guardada. Al repetir, las recompensas son **reducidas** (Energy menor).
- Documentos: [runs-and-death](../03-systems/runs-and-death.md), [resources](../03-systems/resources.md)

<a id="d-029"></a>
## D-029 — Qué cuesta Energy (regla base) y Energy con múltiples usos
- Fecha: 2026-12-15
- Responde: Q-33 (resuelve C-17)
- Decisión: **gratis**: inspeccionar, leer/escribir/probar código, cambios CSS/HTML. **Cuestan Energy**: los cambios físicos vía `world.*`. Además la Energy debe tener **varios usos**, incluyendo combinaciones **Energy + X** (materiales, componentes, otros recursos). Catálogo en evaluación (→ Q-40).
- Documentos: [resources](../03-systems/resources.md#usos-de-energy)

<a id="d-030"></a>
## D-030 — Santuarios: definición y cantidad
- Fecha: 2026-12-15
- Responde: Q-36
- Decisión: santuario = sala fija, autorada y segura que cierra un tramo: reaparición, guardado, activación por reparación con lo aprendido, mejoras, NAVI/Codex, viaje rápido. Cantidad: W0: 1 · W1: 5–6 · W2: 7–9 · W3: 8–10 · W4: 5–7 (~26–33 en total). Tramo objetivo: 20–40 min la primera vez.
- Documentos: [runs-and-death](../03-systems/runs-and-death.md#santuarios)

<a id="d-031"></a>
## D-031 — Duración objetivo ~16–23 h
- Fecha: 2026-12-15
- Responde: Q-39
- Decisión: W0 30–60 min · W1 3–4 h · W2 4–6 h · W3 5–7 h · W4 3–5 h. A validar en playtests.

<a id="d-032"></a>
## D-032 — Usos de Energy para el MVP
- Fecha: 2026-12-15
- Responde: Q-40
- Decisión: entran **E1** (cambios físicos `world.*`), **E2** (patada cargada), **E3** (escaneo de área), **X1** (compilar: Energy + componentes), **X2** (descifrar: Energy + Data), **X3** (transformar: Energy + material). El resto del catálogo queda como candidato post-MVP.
- Documentos: [resources](../03-systems/resources.md#usos-de-energy)

<a id="d-033"></a>
## D-033 — Depósito chico y local en cada santuario
- Fecha: 2026-12-15
- Responde: Q-41 (mitiga R-31)
- Decisión: cada santuario tiene una **caja segura** con pocos slots (propuesta: 2–3). Lo guardado **queda en ese santuario** aunque el jugador muera. No es compartida entre santuarios.
- Documentos: [runs-and-death](../03-systems/runs-and-death.md#santuarios)

<a id="d-034"></a>
## D-034 — Crecimiento del valor base de Energy
- Fecha: 2026-12-15
- Responde: Q-42
- Decisión: el valor base sube con **mejoras en santuarios** (pagadas con recursos del tramo) y con un **salto al completar el Mastery** de cada mundo.
- Documentos: [resources](../03-systems/resources.md), [runs-and-death](../03-systems/runs-and-death.md)

<a id="d-035"></a>
## D-035 — Hub de NAVI con viaje restringido
- Fecha: 2026-12-15
- Responde: Q-09 · **Reemplaza parcialmente: D-030** (viaje rápido entre cualquier santuario) y retira el uso de Energy **E6**
- Decisión: existe un **hub** (nodo raíz del sitio, donde vive NAVI). Desde el hub solo se viaja al **primer santuario de cada mundo desbloqueado**, y viceversa. No hay viaje a santuarios intermedios: para avanzar dentro de un mundo hay que recorrerlo. **Llegar a un lugar tiene que costar.**
- Documentos: [world-map](../01-narrative/world-map.md#hub-y-viaje)

<a id="d-036"></a>
## D-036 — NAVI en Mastery: solo pistas, justificado por NULL
- Fecha: 2026-12-15
- Responde: Q-13 (resuelve C-05; parte de C-06)
- Decisión: durante el Mastery de fin de mundo NAVI **solo da pistas**: no genera ni ejecuta código. Narrativa: NULL detecta la prueba y **le drena la energía a NAVI** justo en ese momento; es la única situación en que no puede ayudar del todo.
- Documentos: [navi](../01-narrative/navi.md)

<a id="d-037"></a>
## D-037 — Virus híbridos; lo demás digital vive en las conexiones
- Fecha: 2026-12-15
- Responde: Q-15 (resuelve C-14)
- Decisión: **Data, Energy (de máquinas) y Corruption** viven en el **grafo de conexiones** (nodos, cables, enlaces); la corrupción se ve en el escenario pero no fluye como un líquido. Los **virus** son de **varios tipos**: los básicos tienen **forma física** (enemigos que caminan hacia el jugador y se pueden matar); los avanzados viven en las conexiones y corrompen nodos/scripts.
- Documentos: [viruses](../03-systems/viruses.md)

<a id="d-038"></a>
## D-038 — Simulación: todo mutable a nivel objeto; celdas solo para partículas y fluidos
- Fecha: 2026-12-15
- Responde: Q-16 (parcial: alcance exacto a investigar en spike S1)
- Decisión: la prioridad es que **todo elemento en pantalla sea mutable** (dimensión, forma, posición, propiedades) e interactivo. La simulación **celda a celda** se usa solo para cosas puntuales: **partículas, líquidos, gases, arena**. Los objetos son entidades rígidas con propiedades modificables.
- Documentos: [simulation-and-materials](../03-systems/simulation-and-materials.md)

<a id="d-039"></a>
## D-039 — Tokens: sin dinero real, sin tope, más sumideros
- Fecha: 2026-12-15
- Responde: Q-17 (parcial: lista final de sumideros → Q-46)
- Decisión: los Tokens **nunca se compran con dinero real**. **Sin tope**: como cada quest paga Tokens una sola vez por partida (D-028), el total del juego ya es finito. Sumideros: NAVI, entradas extra del Codex, cosméticos, y otros a elegir.
- Documentos: [tokens-and-assistance](../03-systems/tokens-and-assistance.md)

<a id="d-040"></a>
## D-040 — Ofertas de NULL con zonas recuperables
- Fecha: 2026-12-15
- Responde: Q-18 (resuelve G-11 en lo básico; cómo se recupera → Q-44)
- Decisión: NULL ofrece resolver problemas en momentos de frustración. Si se acepta, el objeto/zona queda **bajo control de NULL** (no inspeccionable ni modificable) y sube un medidor de **corrupción** que afecta el final. Las zonas de NULL **se pueden recuperar** más adelante para que el mapa no quede lleno de áreas perdidas.
- Documentos: [null](../01-narrative/null.md#mecánicas-de-null)

<a id="d-041"></a>
## D-041 — Reglas de los bugs de compilación
- Fecha: 2026-12-15
- Responde: Q-45 (resuelve C-19; mitiga R-32)
- Decisión: (1) los errores de **sintaxis** nunca generan bugs; (2) solo generan bugs los **errores de ejecución** en **zonas con influencia de NULL**; (3) nunca en fase Experimentation ni salas de práctica; (4) los virus nacidos de bugs **no dan Energy**; (5) la gravedad escala con el mundo y la corrupción. Un bug puede ser virus físicos frente al jugador o una situación caótica a resolver en el momento o más adelante.
- Documentos: [null](../01-narrative/null.md#bugs-de-compilación)

<a id="d-042"></a>
## D-042 — NULL nunca es barato; recuperación de zonas por dos vías
- Fecha: 2026-12-15
- Responde: Q-44 (mitiga R-33)
- Decisión: recuperar una zona de NULL **cuesta más** que haberla resuelto y la corrupción **no baja del todo** (queda una marca para el final). Dos vías de recuperación: (a) **inspeccionar lo que NULL cambió y revertirlo**; (b) **purgar con Energy + antivirus** (X5). Ambas existen.
- Documentos: [null](../01-narrative/null.md#ofertas)

<a id="d-043"></a>
## D-043 — Reglas globales de reaparición
- Fecha: 2026-12-15
- Responde: Q-43 (mitiga R-34, R-35)
- Decisión: ver la tabla completa en [runs-and-death](../03-systems/runs-and-death.md#reglas-globales-de-reaparición). Núcleo: cada mundo guarda su **propio** último santuario activado; al morir se reaparece en el del **mundo donde se murió**; los santuarios son **paso obligatorio** (no se pueden saltear); hay un santuario inmediatamente antes de cada jefe y de cada Mastery; la deuda con NULL persiste a través de la regeneración.

<a id="d-044"></a>
## D-044 — Sumideros de Tokens
- Fecha: 2026-12-15
- Responde: Q-46
- Decisión: además de NAVI (T1), Codex extra (T2) y cosméticos (T3), entran **T4** (restaurar memorias de NAVI), **T5** (planos de compilación), **T6** (sala laboratorio en el hub) y **T7** (pistas de secretos). T8 y T9 quedan como candidatos.
- Documentos: [tokens-and-assistance](../03-systems/tokens-and-assistance.md)

<a id="d-045"></a>
## D-045 — NOVA pasa a llamarse NAVI
- Fecha: 2026-12-15
- Responde: — (pedido del diseñador)
- Decisión: la IA compañera se llama **NAVI**. En los PDFs originales figura como NOVA; toda la documentación se actualizó.
- Riesgo a evaluar: asociación fuerte con otro personaje compañero muy conocido de los videojuegos con el mismo nombre ([Q-47](open-questions.md#q-47)).

<a id="d-046"></a>
## D-046 — Protagonista: un programador humano, último usuario de un sistema abandonado
- Fecha: 2026-12-15
- Responde: Q-20 (parte protagonista; resuelve G-15 en lo básico)
- Decisión: el jugador es un **humano programador**, el **último usuario** de un sistema abandonado. En su mundo **todas las computadoras están muertas**: prenden pero no funcionan, están corruptas. Un día una pantalla se enciende: **NAVI logra mandarle un mensaje**, y a través de ella accede al mundo digital.
- Documentos: [story](../01-narrative/story.md)

<a id="d-047"></a>
## D-047 — Origen: el Modelo, NAVI y NULL como yin y yang
- Fecha: 2026-12-15
- Responde: Q-19 (**reemplaza** la hipótesis de la fuente de "módulos de una misma inteligencia"), Q-20 (parte origen)
- Decisión: existe **el Modelo**, que creó el universo digital completo, incluidos NAVI y NULL. NAVI y NULL son **dos entidades separadas, dos agentes de un mismo modelo**, que convivían para sostener el mundo digital en armonía y equilibrio (yin y yang). En algún momento **NULL quiso hacer la suya porque NAVI controlaba demasiado**; se **separaron** (split) y desde entonces cada uno es un **modelo independiente**.
- Documentos: [story](../01-narrative/story.md)

<a id="d-048"></a>
## D-048 — NAVI no disponible: dos casos narrativos
- Fecha: 2026-12-15
- Responde: amplía D-036
- Decisión: hay dos situaciones en que NAVI no puede ayudar (o solo da pistas): (a) **NULL le drena la energía** (Mastery, D-036); (b) **NAVI gasta su energía reteniendo a NULL** en ciertos niveles, y el jugador tiene que hacer todo manualmente. Frecuencia y señalización → [Q-50](open-questions.md#q-50).
- Documentos: [navi](../01-narrative/navi.md)

<a id="d-049"></a>
## D-049 — Finales múltiples
- Fecha: 2026-12-15
- Responde: Q-20 (parte finales)
- Decisión: hay **varios finales**. Dependen de cuánto se **confió en NULL** (medidor de corrupción), del **progreso** del jugador y de otros factores a definir ([Q-52](open-questions.md#q-52)).
- Documentos: [endings](../01-narrative/endings.md)

<a id="d-050"></a>
## D-050 — NULL se hace pasar por NAVI (con señales delatoras)
- Fecha: 2026-12-15
- Responde: — (idea nueva del diseñador)
- Decisión: de a ratos **NULL se hace pasar por NAVI**, confunde al jugador y le da **código incorrecto**, pero **se delata**: tono distinto, palabras que NAVI no usa, una letra mal escrita, etc. El jugador aprende a sospechar y a verificar. Reglas en evaluación ([Q-51](open-questions.md#q-51)); choque a resolver con los errores deliberados de NAVI ([C-20](contradictions.md#c-20)).
- Documentos: [null](../01-narrative/null.md#null-se-hace-pasar-por-navi)

<a id="d-051"></a>
## D-051 — NAVIGATION: NAVI + GATION; GATION se corrompió y borró su nombre → NULL
- Fecha: 2026-12-15
- Responde: — (idea nueva del diseñador) · **Reemplaza parcialmente: D-047** (el Modelo ya no "crea" a NAVI y NULL: se **ramifica** en ellos)
- Decisión: el primer Modelo se **ramificó** en dos entidades distintas que juntas se llamaban **NAVIGATION**: **NAVI** + **GATION**. Cuando GATION se corrompió, la corrupción fue tan profunda que **borró su propio nombre**, y quedó como **NULL** (el valor vacío). NAVI conserva su mitad del nombre original.
- Por qué funciona: el nombre cuenta la historia; "null" es literalmente la ausencia de valor; recomponer el Modelo puede significar **restaurar NAVIGATION**; y le da una razón dentro del mundo al nombre NAVI.
- Pendiente: ¿NAVIGATION era el nombre del Modelo o el de la pareja? → [Q-53](open-questions.md#q-53)
- Documentos: [story](../01-narrative/story.md)

<a id="d-052"></a>
## D-052 — Se mantiene el nombre NAVI
- Fecha: 2026-12-15
- Responde: Q-47
- Decisión: se mantiene **NAVI**, aceptando el riesgo de comparación con otro personaje homónimo. D-051 le da un origen propio dentro del mundo (mitad de NAVIGATION).

<a id="d-053"></a>
## D-053 — El Modelo se fragmentó; los Fragmentos de memoria son sus pedazos
- Fecha: 2026-12-15
- Responde: Q-48
- Decisión: tras el split el Modelo **se fragmentó** y sus partes se **desparramaron** por el mundo como **Fragmentos de memoria**. El jugador los recolecta y pueden **habilitar acciones** (cuáles → [Q-54](open-questions.md#q-54)). **Recomponer el Modelo** es parte del final bueno.
- Documentos: [story](../01-narrative/story.md), [endings](../01-narrative/endings.md)

<a id="d-054"></a>
## D-054 — Regreso al mundo real
- Fecha: 2026-12-15
- Responde: Q-49
- Decisión: al terminar, el jugador **vuelve a su mundo físico**. Si salió bien, las computadoras **vuelven a funcionar** y la humanidad recupera sus computadoras e internet. Si NULL quedó con el control, el personaje **vuelve triste** y los humanos **siguen en agonía**.
- Documentos: [endings](../01-narrative/endings.md)

<a id="d-055"></a>
## D-055 — Reglas de suplantación de NULL + flashes subliminales
- Fecha: 2026-12-15
- Responde: Q-51 (resuelve C-20; mitiga R-36, R-37)
- Decisión: se aceptan todas las reglas propuestas en [null](../01-narrative/null.md#null-se-hace-pasar-por-navi). Se agrega una señal: **flashes** breves en pantalla (1 o 2, muy rápidos, poco obvios) durante la suplantación. Sujeto a reglas de fotosensibilidad ([R-41](game-breaking-risks.md#r-41)).

<a id="d-056"></a>
## D-056 — NULL es inteligente y planificador (tipo Ultron)
- Fecha: 2026-12-15
- Responde: — (idea nueva del diseñador)
- Decisión: NULL **no es tonto**: es astuto, planificador, llamativo e **impone presencia**. No debe ser fácil adivinar cómo ganarle. Sus planes tienen consecuencias a largo plazo y se anticipa al jugador. Implementación en [null](../01-narrative/null.md#personalidad-e-inteligencia).

<a id="d-057"></a>
## D-057 — NULL crea amenazas inspiradas en miedos humanos
- Fecha: 2026-12-15
- Responde: — (idea nueva del diseñador)
- Decisión: como NULL fue entrenado con conocimiento humano, sus enemigos y obstáculos son **referencias del mundo humano**: criaturas fantásticas, folclore y situaciones que dan miedo (p. ej. revivir código o bichos muertos como **zombies**). Catálogo en [bestiary](../01-narrative/bestiary.md).

<a id="d-058"></a>
## D-058 — NAVI no recuerda su nombre: lo recupera letra por letra
- Fecha: 2026-12-15
- Responde: — (idea nueva del diseñador; a explorar más adelante) · **Reemplaza**: la presentación de NAVI con su nombre de la fuente [04]
- Decisión: al principio NAVI **no se presenta con su nombre**: la corrupción le borró la memoria y no lo recuerda. Se presenta como **una IA con un problema** que quiere llevar al programador a su mundo para que la ayude. A medida que el jugador avanza le **consigue las letras de su nombre**, hasta que recuerda que se llama **NAVI**. Qué pasa después con NULL queda abierto.
- Cómo se consiguen las letras → [Q-58](open-questions.md#q-58)
- Documentos: [navi](../01-narrative/navi.md#amnesia-y-nombre)

<a id="d-059"></a>
## D-059 — Criaturas disfrazadas y **Naranjoso**
- Fecha: 2026-12-15
- Responde: — (idea nueva del diseñador)
- Decisión: el bestiario incluye **criaturas que no dan miedo** (tiernas, inofensivas a la vista) pero **se transforman**. Personaje obligatorio: **Naranjoso**, una naranjita tierna que, **si te ve, te empieza a seguir y te ataca/muerde**. Naranjoso es **uno de los personajes originales del juego** y no puede faltar.
- Documentos: [bestiary](../01-narrative/bestiary.md#criaturas-disfrazadas)

<a id="d-060"></a>
## D-060 — Público e idiomas
- Fecha: 2026-12-15
- Responde: Q-21
- Decisión: los problemas deben poder resolverse desde los **15 años**; el juego apunta a **20–40 años**, como los roguelikes clásicos. Idiomas: **español e inglés**. Duración ya decidida (~16–23 h, [D-031](decision-log.md#d-031)).
- Consecuencia: el tono puede ser inquietante y con terror moderado (no infantil), sin gore ([Q-55](open-questions.md#q-55)).

<a id="d-061"></a>
## D-061 — NAVIGATION es el Modelo; en el mejor final NULL recupera su nombre
- Fecha: 2026-12-15
- Responde: Q-53
- Decisión: **NAVIGATION** es el nombre del **Modelo completo**. En el **mejor final** NULL recupera su nombre: **GATION**.
- Documentos: [story](../01-narrative/story.md), [endings](../01-narrative/endings.md)

<a id="d-062"></a>
## D-062 — Fragmentos de memoria: opcionales, pero mejoran todo
- Fecha: 2026-12-15
- Responde: Q-54
- Decisión: los Fragmentos sirven para **restaurar memorias de NAVI**, **abrir puertas del Modelo** y dar **mejoras permanentes chicas**; cuántos se juntan pesa en el final. Se puede **terminar el juego sin todos**; tenerlos todos da el mejor resultado.

<a id="d-063"></a>
## D-063 — Criaturas de la primera versión jugable
- Fecha: 2026-12-15
- Responde: Q-57
- Decisión: entran **Mímico**, **Zombie**, **Esqueleto** y **Naranjoso**.
  - **Esqueleto**: al golpearlo se desarma y quedan los huesos en el suelo; cada cierto tiempo **se rearma** y te vuelve a seguir. Solo daña/ataca.
  - **Zombie**: distinto del esqueleto; también se regenera hasta cierto punto y además **te puede infectar**.
  - Ambos se regeneran **hasta cierto punto** (límite → [Q-60](open-questions.md#q-60)). Son "monstruos especiales regeneradores" ([D-024](decision-log.md#d-024)).
- Documentos: [bestiary](../01-narrative/bestiary.md#primera-versión-jugable)

<a id="d-064"></a>
## D-064 — Enemigos regeneradores: solo la primera muerte da Energy; hasta 3 rearmados al azar
- Fecha: 2026-12-15
- Responde: Q-60 (mitiga R-44)
- Decisión: solo la **primera muerte** de un regenerador da Energy. Cada esqueleto/zombie se rearma **entre 0 y 3 veces, al azar por individuo** (el jugador no sabe cuántas le quedan). Formas de terminarlos antes: esqueleto → llevarse el cráneo; zombie → terminar su proceso.

<a id="d-065"></a>
## D-065 — Infecciones: curables, mortales si no se tratan
- Fecha: 2026-12-15
- Responde: Q-59 (**cambia** la mitigación propuesta para R-45: la infección **sí puede matar**)
- Decisión: hay **varios tipos** de infección. Algunas son **temporales** (se van solas); **todas son curables** de alguna forma; si **no se tratan son mortales**, unas más rápido y otras mucho más lento. Efecto base de la del zombie: NULL toma de a ratos un poco de tu código. Curas: santuario, antídoto; morir también la quita (reaparecés limpio, [RP-7](../03-systems/runs-and-death.md#reglas-globales-de-reaparición)).
- Salvaguardas para que no sea injusta: ver [R-45](game-breaking-risks.md#r-45).

<a id="d-066"></a>
## D-066 — Solo se traduce el diálogo
- Fecha: 2026-12-15
- Responde: R-46
- Decisión: en español e inglés **solo se traduce el diálogo** (y textos de interfaz). Los nombres propios (NAVI, NULL, GATION, NAVIGATION, **Naranjoso**) y todo lo que está en **código** quedan iguales en ambos idiomas.

<a id="d-067"></a>
## D-067 — Naranjoso se llama Naranjoso también en inglés
- Fecha: 2026-12-15
- Responde: Q-61

<a id="d-068"></a>
## D-068 — Salvaguardas de las infecciones
- Fecha: 2026-12-15
- Responde: R-45
- Decisión: (1) la infección **siempre se ve** (ícono + etapa); (2) **avisa** antes de la etapa mortal; (3) entre el contagio y la muerte siempre hay **una cura alcanzable** (santuario anterior o antídoto en el tramo).

<a id="d-069"></a>
## D-069 — NAVI recupera una letra por Mastery
- Fecha: 2026-12-15
- Responde: Q-58
- Decisión: NAVI recupera **una letra de su nombre por cada Mastery de World 0 a World 3** (con un recuerdo asociado a cada una). Al entrar a **World 4** ya recuerda que se llama NAVI.
- Documentos: [navi](../01-narrative/navi.md#amnesia-y-nombre)

<a id="d-070"></a>
## D-070 — Niveles de contención
- Fecha: 2026-12-15
- Responde: Q-50 (mitiga R-39)
- Decisión: **1 o 2 niveles de contención por mundo** (NAVI gasta su energía reteniendo a NULL y no ayuda). NAVI los **anuncia al entrar**; **nunca** coinciden con un Mastery.

<a id="d-071"></a>
## D-071 — NULL se adapta al jugador, con límites
- Fecha: 2026-12-15
- Responde: Q-56 (mitiga R-40)
- Decisión: NULL elige, entre **variantes de sala ya validadas**, las que **contrarrestan las rutas favoritas** del jugador. Con **tope** por tramo, **sin cerrar nunca todas las rutas** y **sin actuar en los Mastery**.

<a id="d-072"></a>
## D-072 — Cuatro finales con subfinales variables
- Fecha: 2026-12-15
- Responde: Q-52
- Decisión: hay **4 categorías de final** (Equilibrio, Autonomía, Optimización, Secreto). Dentro de cada una hay **subfinales variables** que se arman a partir de lo que hizo el jugador, con algo de azar. La **categoría** la decide el mérito (corrupción, Fragmentos, memorias de NAVI); el azar solo cambia **detalles**, nunca la categoría. Pedir ayuda a NAVI no empeora el final.
- Documentos: [endings](../01-narrative/endings.md#subfinales)

<a id="d-073"></a>
## D-073 — Tono del terror
- Fecha: 2026-12-15
- Responde: Q-55 (mitiga R-42)
- Decisión: **sin gore**; **sustos ocasionales** y **mucha tensión**.

<a id="d-074"></a>
## D-074 — Root Access (definición provisional)
- Fecha: 2026-12-15
- Responde: Q-23 (parcial; el diseñador pidió más opciones → [Q-63](open-questions.md#q-63))
- Decisión provisional: se desbloquea en **World 4** como herramienta contra NULL; permite **tocar reglas del propio mundo** (p. ej. la gravedad de una sala) con **costo alto de Energy**; nunca sirve para "ganar directo".
- Documentos: [hacker-mode](../03-systems/hacker-mode.md#root-access)

<a id="d-075"></a>
## D-075 — Persistencia del código del jugador
- Fecha: 2026-12-15
- Responde: Q-22
- Decisión: lo que el jugador hace en una sala **queda en esa sala** y vuelve a su estado original cuando el tramo **se regenera**. En **The Codex** puede guardar fragmentos de código como **recetas**, pero hay que **pegarlos y adaptarlos** a cada sala (no hay soluciones automáticas globales).
- Documentos: [editor](../05-technical/editor.md#persistencia-del-código), [codex](../02-pedagogy/codex.md)

<a id="d-076"></a>
## D-076 — Root Access = B + C + D, con F más adelante
- Fecha: 2026-12-15
- Responde: Q-63 (completa D-074; **reemplaza** la definición provisional "reglas del mundo en W4" como mecánica principal)
- Decisión: Root Access combina **D** (llega cuando NAVI recupera su nombre: trabajo en equipo), **C** (ventanas `sudo` cortas y caras que ignoran los permisos de una propiedad; las reglas del mundo de la opción A se tocan por esta vía) y **B** (en el final permite entrar al código de NULL y depurarlo). El diseñador quiere que **F** (crear tipos nuevos de entidad) exista **en algún punto** → cuándo y cómo en [Q-65](open-questions.md#q-65).
- Documentos: [hacker-mode](../03-systems/hacker-mode.md#root-access)

<a id="d-077"></a>
## D-077 — `:hover` y media queries en el mundo
- Fecha: 2026-12-15
- Responde: Q-24 (resuelve C-15)
- Decisión: `:hover` = el jugador está **encima o al lado** del objeto (p. ej. plataformas que reaccionan al pisarlas). Media queries = reglas según el **estado del mundo** (noche, poca Energy…) y según el **tamaño de la sala/contenedor**: cuando **las paredes se van cerrando** y el ancho se achica, se activan reglas `@media` (o container queries) que el jugador puede escribir para sobrevivir.
- Documentos: [css-world-effects](../03-systems/css-world-effects.md)

<a id="d-078"></a>
## D-078 — Todavía no se hace el MVP
- Fecha: 2026-12-15
- Responde: Q-25 (parcial)
- Decisión: el MVP (mundos completos para probar progresión) **se posterga**. Pendiente: confirmar si el primer objetivo de prototipo es una **vertical slice** ([Q-66](open-questions.md#q-66)).

<a id="d-079"></a>
## D-079 — Root F queda en ideas
- Fecha: 2026-12-15
- Responde: Q-65
- Decisión: crear tipos nuevos (Root Access F) **se deja de lado por ahora** y se guarda en [ideas](ideas.md) (I-01) para re-explorarla.

<a id="d-080"></a>
## D-080 — Recetas bloqueadas en los Mastery
- Fecha: 2026-12-15
- Responde: Q-64 (mitiga R-48)
- Decisión: las recetas del Codex **no se pueden pegar** en los Mastery; en el resto del juego se usan libremente.

<a id="d-081"></a>
## D-081 — Primer prototipo: vertical slice de 1 o 2 pantallas iniciales
- Fecha: 2026-12-15
- Responde: Q-66 (cierra Q-25)
- Decisión: el primer prototipo es una **vertical slice** de **una o dos pantallas del inicio** del juego.
- ⚠️ Choque con World 0 ([C-21](contradictions.md#c-21)): qué pantallas exactas → [Q-67](open-questions.md#q-67).

<a id="d-082"></a>
## D-082 — Pantallas de la vertical slice
- Fecha: 2026-12-15
- Responde: Q-67 (resuelve C-21)
- Decisión: la vertical slice son **2 pantallas**: (1) **final de World 0** (despertar, movimiento, NAVI sin nombre, Mímico, primer santuario) y (2) **primera sala de World 1** (editor, puerta rota con HTML, Naranjoso, agua y pared con varias soluciones).
- Documentos: [mvp-and-vertical-slice](../06-production/mvp-and-vertical-slice.md)

<a id="d-083"></a>
## D-083 — Cómo se mide el aprendizaje y para qué se usa
- Fecha: 2026-12-15
- Responde: Q-26 (resuelve G-13)
- Decisión: el dominio de cada concepto se mide **internamente** (sin números visibles) sumando **todos** los desafíos que lo usan, no solo el Mastery: retos chicos dentro de los niveles y quizzes suman **muy de a poco**; los Challenge, más; el Mastery, mucho; usar el concepto **por iniciativa propia** en otro contexto, lo que más. Se usa para: adaptar a NAVI, marcar el Codex, elegir quizzes de repaso, y **pesar en parte en el final**. Nunca bloquea.
- Regla para no castigar pedir ayuda ([R-38](game-breaking-risks.md#r-38)): para el **final** cuenta el **dominio alcanzado al terminar** (el estado), no cuánto costó llegar (intentos y pistas). Las pistas solo afectan a cuánto ayuda NAVI.
- Documentos: [challenges-and-evaluation](../02-pedagogy/challenges-and-evaluation.md#medición-del-dominio), [endings](../01-narrative/endings.md)

<a id="d-084"></a>
## D-084 — Estados de resultado (9) y niveles de feedback
- Fecha: 2026-12-15
- Responde: Q-27 (mitiga R-16)
- Decisión: se agregan `SyntaxError`, `Denied` y **`Deployed`**, separado de `Applied`: `Applied` = el cambio ocurrió **ya**; `Deployed` = quedó instalado un script o listener que **actuará después** (cuando pase el evento). `UnexpectedBehavior` = la operación afectó, por la simulación, a entidades **además de su objetivo directo** (efecto colateral; el motor lo detecta sin saber la intención). Feedback en 3 niveles: mundo (ícono + sonido), NAVI (frase corta), Codex (detalle); configurable, con más detalle en los primeros mundos. Un estado más para exceder el presupuesto → [Q-68](open-questions.md#q-68).
- Documentos: [universal-interaction](../03-systems/universal-interaction.md#estados-de-resultado)

<a id="d-085"></a>
## D-085 — Estado `Overloaded`
- Fecha: 2026-12-15
- Responde: Q-68 (mitiga en parte R-14)
- Decisión: se agrega el estado **`Overloaded`** (10 en total): el código **excedió el presupuesto de ejecución** (loop infinito, recursión profunda, demasiadas operaciones o timers). La ejecución se corta sin colgar el juego; en el mundo, la máquina o terminal **se sobrecalienta** (diegético). Lo ya aplicado antes del corte queda como está (se puede deshacer con backup de sala, [D-016](decision-log.md#d-016)).

<a id="d-086"></a>
## D-086 — Objetivos de quest y jugador: solo lectura para el código
- Fecha: 2026-12-15
- Responde: Q-69 (mitiga R-02, R-03)
- Decisión: los **objetivos de las quests** y **el propio jugador** son `Protected`: el código puede **leerlos** pero nunca **escribirlos**. El jugador mejora con objetos y progreso, nunca con `setProperty` sobre sí mismo.

<a id="d-087"></a>
## D-087 — Límites de las reacciones en cadena
- Fecha: 2026-12-15
- Responde: Q-70 (mitiga R-08)
- Decisión: fuego, explosiones, inundaciones y demás cadenas (1) **se detienen en los bordes de la sala**, (2) **pierden fuerza con la distancia** y (3) tienen **tope de entidades afectadas por segundo**.

<a id="d-088"></a>
## D-088 — Clonar no duplica recursos
- Fecha: 2026-12-15
- Responde: Q-71 (mitiga R-05, R-21)
- Decisión: clonar un elemento copia **estructura y estilo**, **nunca el contenido** (recursos, objetos de cofres, inventario). Clonar **cuesta Energy** según el tamaño del elemento.

<a id="d-089"></a>
## D-089 — Solo se simula la sala actual; las demás se congelan
- Fecha: 2026-12-15
- Responde: Q-72 (resuelve C-11; mitiga R-13)
- Decisión: solo se simula la **sala actual** y los **bordes de las vecinas**. Al salir, la sala se **congela tal cual** y continúa al volver (si no se regeneró el tramo). Coherente con "sala = documento abierto" ([D-010](decision-log.md#d-010)).

<a id="d-090"></a>
## D-090 — Inspeccionar siempre; modificar según permisos
- Fecha: 2026-12-15
- Responde: Q-73 (resuelve C-03)
- Decisión: todo se puede **inspeccionar** siempre ([D-005](decision-log.md#d-005)); **modificar** depende de los permisos ([D-012](decision-log.md#d-012)). Lo que requiere una herramienta futura se muestra como `???`.

<a id="d-091"></a>
## D-091 — Habilidades de movimiento permanentes, ganadas por progreso
- Fecha: 2026-12-15
- Responde: Q-74 (mitiga R-29)
- Decisión: dash, doble salto y similares son **habilidades permanentes ganadas por progreso**, no se pagan con Energy. Cada sala generada se **valida con el set de habilidades** que el jugador tiene en ese punto.

<a id="d-092"></a>
## D-092 — Accesibilidad
- Fecha: 2026-12-15
- Responde: Q-75 (resuelve G-17 en lo básico; mitiga R-41)
- Decisión: dificultad de **plataformas separada** de la de programación (tiempo más lento, más vida); **paleta para daltonismo**; **tamaño de fuente** del editor; opción para **desactivar flashes**.

<a id="d-093"></a>
## D-093 — Primera sala de World 1: solo HTML, materiales y física; Unbreakable Floor pasa a World 3
- Fecha: 2026-12-15
- Responde: Q-76 (resuelve C-10)
- Decisión: en la vertical slice la pared se resuelve con **HTML, materiales o física**. La quest *Unbreakable Floor* (que usa HTML + CSS + JS) se mueve a **World 3**.

<a id="d-094"></a>
## D-094 — Tres reglas de diseño de niveles
- Fecha: 2026-12-15
- Responde: — (principio del diseñador)
- Decisión: a lo largo de todos los niveles: (1) hay cosas **resolubles con lo aprendido hasta ese punto**; (2) hay cosas **no resolubles hasta etapas posteriores**, para volver luego; (3) **siempre hay una salida** con las herramientas y conocimientos disponibles en ese momento.
- Documentos: [level-design](../04-content/level-design.md)

<a id="d-095"></a>
## D-095 — Ganchos de retorno fijos
- Fecha: 2026-12-15
- Responde: Q-77 (mitiga R-49)
- Decisión: los ganchos de retorno importantes (elementos dormidos que dan Fragmentos, puertas del Modelo, secretos) son **nodos fijos** de la plantilla del mundo: aparecen en todas las generaciones, en el mismo lugar del sitemap. Varía el camino, no su existencia. El mapa marca los vistos; T7 marca los no vistos.

<a id="d-096"></a>
## D-096 — NULL corrompe el Codex solo a la vista y por un rato
- Fecha: 2026-12-15
- Responde: R-43
- Decisión: NULL puede **deformar visualmente** entradas del Codex de forma **temporal** (hasta reparar un nodo cercano). Nunca las borra y nunca ocurre durante un Mastery.

<a id="d-097"></a>
## D-097 — Estado del mundo en CSS con sintaxis real
- Fecha: 2026-12-15
- Responde: Q-78 (resuelve C-22)
- Decisión: tamaño de sala → `@media (max-width/min-width)`; noche → `@media (prefers-color-scheme: dark)`; otros estados → **clases** que el juego pone en la raíz del documento (`.low-energy .puente { … }`). Además se buscan más features de CSS real integrables al mundo → [Q-81](open-questions.md#q-81).

<a id="d-098"></a>
## D-098 — `world.spawn` y fabricación: experimentar sin bloqueos
- Fecha: 2026-12-15
- Responde: Q-79 (mitiga R-50) · **Reemplaza en parte** la mitigación propuesta para R-50
- Decisión: `spawn` usa material de un contenedor; sin contenedor, Energy alta. Lo generado **no coleccionable** (celdas: agua, arena…) no vuelve al inventario. Lo generado **coleccionable** (objetos) **sí** se puede recoger, y se puede **descomponer** en sus elementos esenciales. **Fabricar sin límite está permitido**: el diseñador prioriza la **menor cantidad de bloqueos a la experimentación**.
- Salvaguarda económica propuesta: [R-52](game-breaking-risks.md#r-52).

<a id="d-099"></a>
## D-099 — Generar cosas siempre cuesta algo
- Fecha: 2026-12-15
- Responde: R-51 (idea del diseñador)
- Decisión: saber el código no alcanza para generar algo: crear elementos que existen físicamente en el mundo **consume material o Energy**. Alcance exacto (¿también el HTML puramente informativo?) → [Q-82](open-questions.md#q-82).

<a id="d-100"></a>
## D-100 — Sin tope de nodos; solidez heredada; construir con material recolectado
- Fecha: 2026-12-15
- Responde: Q-80 (mitiga R-51) · Idea nueva del diseñador
- Decisión: **no hay tope** de elementos por sala (solo un límite técnico alto e invisible de rendimiento). Un elemento creado **hereda la solidez** de su contenedor, **salvo** que se construya con un **material recolectado**: entonces es un objeto de ese material (madera, piedra, metal…) con sus propiedades, y **consume** ese material del inventario.
- Documentos: [editor-grammar](../05-technical/editor-grammar.md#construir-con-materiales)

<a id="d-101"></a>
## D-101 — Features extra de CSS real
- Fecha: 2026-12-15
- Responde: Q-81
- Decisión: entran las 15 features propuestas (`:active`, `:checked`, `:empty`, `:has()`, `:nth-child()`, variables CSS + `var()`, `calc()`, `order`, `overflow`, `filter`, `::before`/`::after`, `pointer-events`, `aspect-ratio`, `writing-mode`, `@container`) en el mundo indicado. `overflow`, `filter` y `pointer-events` nunca quitan colisión; las variables del mundo son de solo lectura.
- Documentos: [editor-grammar](../05-technical/editor-grammar.md)

<a id="d-102"></a>
## D-102 — Qué HTML cuesta
- Fecha: 2026-12-15
- Responde: Q-82 (idea del diseñador)
- Decisión: el HTML **puramente informativo** (texto, títulos, etiquetas, listas) es **gratis**. Los elementos que **aparecen como objetos con los que se interactúa** (`button`, `a`, `input`) **cuestan poco Energy**, para no castigar los primeros niveles. Lo sólido o hecho de material cuesta según [D-100](decision-log.md#d-100).
- Salvaguarda: [R-53](game-breaking-risks.md#r-53).

<a id="d-103"></a>
## D-103 — Conservación al fabricar y descomponer
- Fecha: 2026-12-15
- Responde: Q-83 (mitiga R-52)
- Decisión: descomponer devuelve **como máximo los materiales usados**; nunca la Energy gastada, nunca Tokens.

<a id="d-104"></a>
## D-104 — Recuperar Energy sin farmear
- Fecha: 2026-12-15
- Responde: Q-84 (mitiga R-53) · Completa [D-030](decision-log.md#d-030) (nueva función del santuario)
- Decisión:
  - **A.** El santuario **recarga la Energy hasta el valor base** (descansar). Nunca da más que la base.
  - **B.** Algunas salas tienen **nodos de recarga lenta** que se rellenan con el tiempo hasta un tope chico.
  - **C.** El validador de salas garantiza que lo **obligatorio** para salir cueste como máximo la Energy base, y que siempre haya **camino de vuelta** al último santuario (sin caídas de un solo sentido que lo impidan), o una fuente en la sala.

<a id="d-105"></a>
## D-105 — Equipo, ritmo y arte
- Fecha: 2026-12-15
- Responde: Q-89 (parcial), Q-90, Q-91
- Decisión: ninguno de los dos tiene experiencia previa en desarrollo de juegos ni en Rust. **Arturo Gabriel Ramirez** es mejor pensando **personajes, lore y arte**. Ritmo ideal: **4 a 6 horas por día cada uno**, a revisar sobre la marcha. No dibujan: los sprites se **generarán con IA** más adelante.
- Pendiente: reparto de frentes y quién tiene la última palabra en diseño → [Q-93](open-questions.md#q-93).

<a id="d-106"></a>
## D-106 — Repositorio git local
- Fecha: 2026-12-15
- Responde: Q-92
- Decisión: se inicializa **git local** (rama `main`). **No se sube** a ningún remoto todavía: falta decidir de quién será el repositorio.

<a id="d-107"></a>
## D-107 — Reparto del equipo
- Fecha: 2026-12-15
- Responde: Q-93 (cierra Q-89)
- Decisión: **Arturo Gabriel Ramirez** toma el **frente A — Mundo** (jugador, simulación, materiales, criaturas) y es dueño de **personajes, lore y arte**. **Horacio Gutierrez** toma el **frente B — Código** (Hacker Mode, editor, HTML → mundo, feedback, NAVI como sistema) y tiene la **última palabra en reglas y pedagogía**. Historia y personajes se deciden juntos; en desacuerdo, Arturo decide personajes y lore, Horacio reglas y pedagogía.
- Documentos: [team-plan](../06-production/team-plan.md)

<a id="d-108"></a>
## D-108 — La amnesia de NAVI es de identidad, no técnica
- Fecha: 2026-12-15
- Responde: Q-88 (resuelve C-23)
- Decisión: NAVI **olvidó quién es y qué pasó** (su nombre, NULL, el Modelo, el split), pero **sigue sabiendo cómo funciona el mundo y el código**. Por eso puede enseñar desde el principio, aunque no pueda explicar por qué el mundo está roto.
- Documentos: [navi](../01-narrative/navi.md#amnesia-y-nombre)

<a id="d-109"></a>
## D-109 — Aventura y experimentación
- Fecha: 2026-12-17
- Responde: Q-94
- Decisión: La aventura 2D se sostiene por exploración, experimentación y consecuencias. La programación amplía las acciones; la pedagogía explícita acompaña sin interrumpir. Inspeccionar siempre, modificar según permisos (D-090).
- Motivo: Evitar que el mundo sea un menú de ejercicios.
- Documentos: [vision](../00-overview/vision.md), [core-loop](../00-overview/core-loop.md)

<a id="d-110"></a>
## D-110 — Restauración regional
- Fecha: 2026-12-17
- Responde: Q-95
- Decisión: Los hitos regionales recuperan imagen, sonido y actividad de forma persistente. El backup solo restaura estado local; no revierte hitos, cobros confirmados ni deuda con NULL. Se mantiene la regeneración local de D-075.
- Motivo: Que reconstruir tenga efecto sin duplicar premios ni borrar consecuencias (R-35).
- Documentos: [world-map](../01-narrative/world-map.md), [recovery](../03-systems/recovery.md)

<a id="d-111"></a>
## D-111 — El hub como hogar
- Fecha: 2026-12-17
- Responde: Q-96
- Decisión: El hub seguro evoluciona con HTML, CSS, JS y síntesis. Se conserva la personalización, no los recursos generados en prácticas. Laboratorio básico gratuito; T6 solo amplía opciones (reemplaza en parte D-044).
- Motivo: Poder crear sin peligro ni obtener suministros infinitos.
- Documentos: [world-map](../01-narrative/world-map.md), [tokens-and-assistance](../03-systems/tokens-and-assistance.md)

<a id="d-112"></a>
## D-112 — Restaurar criaturas
- Fecha: 2026-12-17
- Responde: Q-97
- Decisión: Determinadas criaturas admiten reparación y colaboración local mediante comportamientos autorizados. Sin aliados universales, premios dobles ni resolución automática de Mastery.
- Motivo: Recompensar la comprensión sin una estrategia dominante (R-10).
- Documentos: [bestiary](../01-narrative/bestiary.md), [endings](../01-narrative/endings.md)

<a id="d-113"></a>
## D-113 — Atajos reconstruibles
- Fecha: 2026-12-17
- Responde: Q-98
- Decisión: Se añaden enlaces persistentes entre puntos fijos ya alcanzados. No habilitan destinos inéditos, evitan pruebas pendientes ni cambian la entrada del hub por S1. Amplía D-035 y D-043.
- Motivo: Premiar el regreso con conocimiento nuevo (R-17, R-49).
- Documentos: [world-map](../01-narrative/world-map.md), [runs-and-death](../03-systems/runs-and-death.md)

<a id="d-114"></a>
## D-114 — Riesgo y distancia entre santuarios
- Fecha: 2026-12-17
- Responde: Q-99
- Decisión: Se acortan los tramos iniciales y se protege la práctica con restauración libre. Se reemplazan las distancias y cantidades objetivo de D-030; se conserva la penalidad de D-026 fuera de práctica. Los minutos son hipótesis de playtest.
- Motivo: No enseñar al jugador a dejar de experimentar (R-28).
- Documentos: [runs-and-death](../03-systems/runs-and-death.md), [level-design](../04-content/level-design.md)

<a id="d-115"></a>
## D-115 — NULL responde al dominio
- Fecha: 2026-12-17
- Responde: Q-100
- Decisión: NULL contrarresta éxitos repetidos, no aumenta los peligros por muertes. Mantiene los límites de D-071. En zonas tomadas permite inspección y diagnóstico; impide la edición ordinaria hasta recuperarlas (reemplaza en parte D-040).
- Motivo: Preservar tensión y recuperación manual sin espiral de dificultad (R-40).
- Documentos: [null](../01-narrative/null.md), [bestiary](../01-narrative/bestiary.md)

<a id="d-116"></a>
## D-116 — Memorias sin peaje
- Fecha: 2026-12-17
- Responde: Q-101
- Decisión: Los Fragmentos y el progreso permiten recuperar todas las memorias sin Tokens. T4 solo ofrece una vía opcional a recuerdos secundarios, sin ventaja exclusiva. Reemplaza en parte D-044.
- Motivo: Pedir ayuda nunca debe cerrar un desenlace (R-38).
- Documentos: [tokens-and-assistance](../03-systems/tokens-and-assistance.md), [endings](../01-narrative/endings.md)

<a id="d-117"></a>
## D-117 — Asistencia justa
- Fecha: 2026-12-17
- Responde: Q-102
- Decisión: Primera pista, repaso y diagnóstico básico gratuitos. Si se reconoce un error autorado de NAVI, se reintegra una sola vez el importe cobrado. Se mantienen las restricciones de Mastery y contención. Completa Q-13 y C-06.
- Motivo: Revisar una sugerencia no es apostar Tokens (R-06, R-36).
- Documentos: [tokens-and-assistance](../03-systems/tokens-and-assistance.md), [navi](../01-narrative/navi.md), [recovery](../03-systems/recovery.md)

<a id="d-118"></a>
## D-118 — Tres niveles de currículo
- Fecha: 2026-12-17
- Responde: Q-103
- Decisión: La campaña y sus Mastery exigen solo conceptos esenciales. Los avanzados abren alternativas y los secretos, desafíos opcionales. El editor conserva su progresión por mundo.
- Motivo: Separar qué se puede usar de qué se exige.
- Documentos: [philosophy](../02-pedagogy/philosophy.md), [challenges-and-evaluation](../02-pedagogy/challenges-and-evaluation.md)

<a id="d-119"></a>
## D-119 — Repaso en el mundo
- Fecha: 2026-12-17
- Responde: Q-104
- Decisión: Priorizar mecanismos, predicción y transferencia. Los quizzes tradicionales son opcionales y nunca la única fuente de Energy ni condición de avance. Matiza D-019 y D-083.
- Motivo: Evaluar decisiones en contexto, no memoria de sintaxis.
- Documentos: [quest-cycle](../02-pedagogy/quest-cycle.md), [level-design](../04-content/level-design.md), [resources](../03-systems/resources.md)

<a id="d-120"></a>
## D-120 — El exterior responde
- Fecha: 2026-12-17
- Responde: Q-105
- Decisión: Entre mundos se muestra una recuperación parcial del mundo físico, sin anticipar qué final se obtuvo. El regreso definitivo sigue D-054.
- Motivo: Dar consecuencias humanas a cada etapa.
- Documentos: [story](../01-narrative/story.md), [endings](../01-narrative/endings.md)

<a id="d-121"></a>
## D-121 — El último usuario
- Fecha: 2026-12-17
- Responde: Q-106
- Decisión: NAVI intentó comunicarse con muchos usuarios. Solo respondió quien siguió intentando entender el fallo. No hay destino ni poderes innatos.
- Motivo: Hacer de la curiosidad la causa del encuentro.
- Documentos: [story](../01-narrative/story.md)

<a id="d-122"></a>
## D-122 — NAVI recuerda su responsabilidad
- Fecha: 2026-12-17
- Responde: Q-107
- Decisión: Al completar W3, NAVI reconoce que confundió ayuda con control. NULL la confronta por la separación; no recupera su nombre todavía. Resuelve Q-62 e I-02, conserva D-061 y D-108.
- Motivo: Que ambos tengan razones comprensibles antes del desenlace.
- Documentos: [story](../01-narrative/story.md), [navi](../01-narrative/navi.md), [null](../01-narrative/null.md)

<a id="d-123"></a>
## D-123 — Mastery jugable
- Fecha: 2026-12-17
- Responde: Q-108
- Decisión: W0 integra el Mastery en la reparación del primer santuario, con reintento local. En W1–W3 el jefe es el Mastery. En W4 la síntesis precede al encuentro con NULL y solo este último permite Root en el cierre. Precisa D-017, D-043, D-069 y D-076.
- Motivo: Una demostración por mundo, sin duplicar examen ni recompensa.
- Documentos: [bosses](../01-narrative/bosses.md), [challenges-and-evaluation](../02-pedagogy/challenges-and-evaluation.md)

<a id="d-124"></a>
## D-124 — Acceso temprano al editor
- Fecha: 2026-12-17
- Responde: Q-109
- Decisión: Acortar el camino principal de W0. Objetivo experimental: primera intervención de HTML a los 10–15 minutos desde el inicio. Sustituye el objetivo de prólogo obligatorio de D-031, no la duración orientativa de campaña.
- Motivo: Mostrar pronto el valor de intervenir el escenario.
- Documentos: [world-structure](../01-narrative/world-structure.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md)

<a id="d-125"></a>
## D-125 — Primero crear, después elegir
- Fecha: 2026-12-17
- Responde: Q-110
- Decisión: Al comienzo de W1 se crea y pulsa un botón de luz guiado antes de la compuerta abierta. Las cuatro rutas permanecen válidas, incluida la patada sobre un punto débil descubierto. Editar y previsualizar es gratis; materializar sigue D-100 y D-102. Precisa D-015 y D-029.
- Motivo: Todos ven una creación; la solución de la pared sigue siendo propia.
- Documentos: [vertical-slice-spec](../06-production/vertical-slice-spec.md), [resources](../03-systems/resources.md), [player](../03-systems/player.md)

<a id="d-126"></a>
## D-126 — Primer secreto dormido
- Fecha: 2026-12-17
- Responde: Q-111
- Decisión: Un elemento opcional inspeccionable muestra `???` y deja una marca persistente para volver con otra herramienta. No exige implementar el mundo futuro.
- Motivo: Hacer visible D-008 sin bloquear la salida (R-49).
- Documentos: [vertical-slice-spec](../06-production/vertical-slice-spec.md), [level-design](../04-content/level-design.md)

<a id="d-127"></a>
## D-127 — Variedad sin cuota
- Fecha: 2026-12-17
- Responde: Q-112
- Decisión: Reemplaza el objetivo de no repetición de D-027. Se favorecen combinaciones menos vistas y nuevas soluciones en sitios conocidos, sin cuota de partidas distintas.
- Motivo: Reducir costo de autoría y medir variedad percibida (R-30).
- Documentos: [runs-and-death](../03-systems/runs-and-death.md), [validation-metrics](../06-production/validation-metrics.md)

<a id="d-128"></a>
## D-128 — Congelamiento hasta el playtest
- Fecha: 2026-12-17
- Responde: Q-113
- Decisión: Solo dos pantallas (D-082, D-093). Se aprueban los controles iniciales reasignables y el tono de NAVI, con humor y silencios (Q-85, Q-86); textos y valores se iteran. Hasta evaluar la slice, no se suman sistemas grandes ni se inicia el MVP. Q-87 sigue con Arturo.
- Motivo: Probar el núcleo antes de producir la campaña.
- Documentos: [vertical-slice-spec](../06-production/vertical-slice-spec.md), [prototype-roadmap](../06-production/prototype-roadmap.md), [validation-metrics](../06-production/validation-metrics.md)

<a id="d-129"></a>
## D-129 — Una aventura para un jugador
- Fecha: 2026-12-17
- Responde: Q-114
- Decisión: una persona controla al protagonista y puede resolver todas las rutas en solitario. Sobrevivir, explorar o recuperar algo motiva la intervención; programar amplía las opciones.
- Motivo: distinguir la experiencia de juego de la división del trabajo entre dos desarrolladores (D-107). NAVI sigue siendo guionada (D-006).
- Documentos: [visión](../00-overview/vision.md), [bucle](../00-overview/core-loop.md).

<a id="d-130"></a>
## D-130 — Experimentar no da inmunidad
- Fecha: 2026-12-17
- Responde: Q-115
- Decisión: fuera de la práctica segura, una intervención válida puede exponer al protagonista a peligro mortal al reanudar. D-002 garantiza diagnóstico y reintento, no invulnerabilidad. Se conservan la pausa, las restricciones de D-041 y la penalidad vigente (D-043).
- Motivo: separar errores de código de consecuencias del mundo sin penalizar la sintaxis.
- Documentos: [bucle](../00-overview/core-loop.md), [reaparición](../03-systems/runs-and-death.md).

<a id="d-131"></a>
## D-131 — El temor humano precede al colapso
- Fecha: 2026-12-17
- Responde: Q-116
- Decisión: los humanos ya temían a las IA antes del apagón. No cambia el origen del split ni el del último usuario (D-047, D-121).
- Motivo: dar contexto a las pistas humanas sin fijar sus textos.
- Documentos: [historia](../01-narrative/story.md), [premisa](../01-narrative/premise-and-world.md).

<a id="d-132"></a>
## D-132 — Naranjoso antes de corromperse
- Fecha: 2026-12-17
- Responde: Q-117
- Decisión: Naranjoso era una criatura buena. Mantiene nombre, persecución y mordida actuales (D-059, D-067). Una posible viñeta no condiciona el mejor final. Su tarea previa y su destino no quedan fijados.
- Motivo: permitir que una pista cambie la interpretación del encuentro sin exigir salvar a un individuo concreto.
- Documentos: [bestiario](../01-narrative/bestiary.md), [finales](../01-narrative/endings.md).

<a id="d-133"></a>
## D-133 — Estilo terminal del Hacker Mode
- **Presentación modificada por [D-206](#d-206)**; la regla sigue vigente.
- Fecha: 2026-12-17
- Decisión: el panel y la pista del Hacker Mode usan un estilo de terminal de fósforo verde (fondo casi negro, borde fino, barra de título, filas `clave: valor` y línea `> entrada_`) construido con `bevy_ui`, para diferenciarlo del mundo en pixel art. La fuente es JetBrains Mono (SIL OFL 1.1, licencia en `crates/codex_hack/assets/fonts/OFL.txt`). Las animaciones (escaneo, parpadeo, tipeo, lluvia de caracteres) se deciden aparte.
- Motivo: que el cambio de mundo al abrir el modo se note. Decisión de Horacio; la [dirección de arte](../00-overview/art-direction.md) sigue como `PROPUESTA`.
- Documentos: [hacker-mode](../03-systems/hacker-mode.md), [art-direction](../00-overview/art-direction.md).

<a id="d-134"></a>
## D-134 — `Tab` abre el Hacker Mode y solo `Esc` lo cierra
- Fecha: 2026-12-18
- Responde: Q-121
- Decisión: `Tab` abre el Hacker Mode. Con el panel abierto solo `Esc` lo cierra; `Tab` no cierra ni escribe en la línea de entrada. Esto confirma lo que ya hace el código de S0 y la [spec de controles](../06-production/vertical-slice-spec.md#controles). La prueba conjunta en ambas máquinas al integrar la entrega D la hace Horacio a mano.
- Motivo: con la línea de entrada activa todas las teclas escriben salvo `Esc`; si `Tab` cerrara, se perdería lo tipeado. Decisión de Horacio.
- Documentos: [hacker-mode](../03-systems/hacker-mode.md), [team-plan](../06-production/team-plan.md).

<a id="d-135"></a>
## D-135 — Estilo de arte y escala de la slice
- Fecha: 2026-12-18
- Responde: Q-87 (Q-16 sigue parcial)
- Decisión: el arte de la slice sigue el estilo de la escena S0: pixel art oscuro y detallado, paleta fría con un solo acento cálido para lo interactuable. Canvas nativo de 320×180 px ampliado ×3 con filtro `nearest`; los personajes miden unos 24–32 px nativos de alto (el jugador, parecido a la caja de 32 px). Referencias: Ghost Warrior 3 y Satyr para paleta, ánimo y set de animaciones; Stringstar Fields para el ambiente. 32rogues queda fuera por su licencia contra IA generativa. Para lo que no tenga asset: usar CC0 tal cual, editar o redibujar sobre una base CC0, generar con IA con la guía y corregir a mano, o placeholder, en ese orden. Naranjoso parte de `Sprite Pack 6/4 - Orange` (CC0, 32×32). La resolución de la simulación queda en S1 (Q-16).
- Alternativas descartadas: sprites de 40–60 px nativos (la primera medición tomó píxeles de pantalla y no nativos; en pantalla medirían 120–180 px, más que la caja y un tercio de la altura); packs de 22 px (demasiado simples frente al fondo).
- Motivo: que sprites, fondo y simulación se vean como un solo juego antes de generar arte.
- Documentos actualizados: [guía de estilo](../00-overview/art-style-guide.md), [dirección visual](../00-overview/art-direction.md), [plan del equipo](../06-production/team-plan.md#arte-con-ia), [especificación de la slice](../06-production/vertical-slice-spec.md#arte-pendiente).

<a id="d-136"></a>
## D-136 — Resolución de la grilla de simulación: 320×180, con escala entera de ventana
- Fecha: 2026-12-18
- Responde: Q-16 (resolución; la pregunta de simular todo el mundo o solo zonas sigue en D-038/D-089)
- Decisión: la grilla de simulación de la slice es de **320×180 celdas**, una por píxel de arte del lienzo nativo ([D-135](#d-135)). La escena se dibuja con el mayor factor entero del lienzo que entre en la ventana (×3 en 960×540, ×6 en 1920×1080), centrada y con barras negras si sobra; `F11` alterna pantalla completa sin bordes. La interfaz se escala con la escena.
- Alternativas descartadas: 512×288 (también rinde, pero no divide 1920×1080 ni coincide con los píxeles del arte); 960×540 (cabe en el presupuesto, ~26 %, pero no deja margen para el resto del juego).
- Motivo: [medición de S1](../06-production/s1-simulation-plan.md#rendimiento): con las reglas completas, 320×180 usa ~4 % del presupuesto de un paso y el juego pasa de 850 FPS; divide exacto las pantallas 16:9 comunes.
- Reversible: es provisoria hasta repetir la medición en el equipo de Horacio y en uno modesto; cambiarla es solo `CODEX_GRID`/constantes, no reglas.
- Documentos actualizados: [plan de S1](../06-production/s1-simulation-plan.md), [preguntas abiertas](open-questions.md).

<a id="d-137"></a>
## D-137 — El Scanner elige por cercanía y se dibuja con contorno
- Fecha: 2026-12-18
- Responde: la selección de objeto que quedó fuera de S0 ([prototype-roadmap](../06-production/prototype-roadmap.md), fila S3)
- Decisión: el Scanner marca el objeto inspeccionable más cercano al jugador dentro de un radio, `SCAN_RADIUS` = 280 px de mundo (**valor provisional**, se afina jugando), y lo dibuja con un contorno menta de 3 px (sprite hijo). Con el panel abierto, `←` y `→` pasan al objeto anterior o siguiente (**sustituido por [D-142](decision-log.md#d-142):** ahora `↑`/`↓`, y las flechas laterales mueven el cursor del texto), con vuelta al llegar al final; a igual distancia gana el `id` menor. `Tab` sin objeto en el radio no abre el Hacker Mode y la pista dice "nada que inspeccionar aquí". **Esa parte fue sustituida por [D-141](decision-log.md#d-141):** `Tab` abre aunque no haya objeto.
- Alternativas descartadas: cursor libre con mouse (introduce el mouse en un juego de teclado y pide limitar el alcance aparte); retículo movido con teclado (más lento que la cercanía); contorno con gizmos (solo rectángulo, no escala a personajes); contorno por shader (el más fiel, pero el más caro de montar; se retoma si hace falta, [I-20](ideas.md#i-20)); abrir el panel vacío cuando no hay objeto (pausa el mundo sin mostrar nada).
- Motivo: es solo teclado, cumple el alcance por radio de [R-04](game-breaking-risks.md#r-04) ([D-012](decision-log.md#d-012)) y deja el método de selección intercambiable sin rehacer el contorno.
- Documentos: [diseño del Scanner](../superpowers/specs/2026-12-18-scanner-selection-design.md), [plan](../superpowers/plans/2026-12-18-scanner-selection.md), [hacker-mode](../03-systems/hacker-mode.md).

<a id="d-138"></a>
## D-138 — Editor de `button` con `codex_html`, `ControlHandled` y Energy provisional
- Fecha: 2026-12-18
- Responde: la segunda pieza de S3, "crear un botón, observar un `id` incorrecto, corregirlo y accionar el panel del mundo de Arturo" ([prototype-roadmap](../06-production/prototype-roadmap.md), fila S3)
- Decisión: en el panel del Hacker Mode el jugador escribe una línea de HTML y la aplica con `Ctrl+Enter`. La valida `codex_html`, un crate nuevo sin Bevy montado sobre `html5ever`: sintaxis real ([D-009](decision-log.md#d-009)), con solo la etiqueta `button` y los atributos `id`, `class`, `type` y `data-*` habilitados; lo válido pero no habilitado da `Unsupported` y el HTML roto da `SyntaxError`. El orden al aplicar es **validar, cobrar, crear**: los errores, `Denied` y la línea vacía no cobran y dejan intacto el botón anterior. Hay un solo botón del jugador por sala y aparece delante del jugador, a 48 px, apoyado en el piso. `Ctrl+Enter` actúa sobre la sala y no sobre el objeto seleccionado: crea o reemplaza *el* botón aunque el panel esté abierto sobre otro objeto, a diferencia de la [spec de controles](../06-production/vertical-slice-spec.md#controles), donde `Enter` abre el editor sobre lo seleccionado; eso se retoma cuando haya más de un tipo de objeto editable. Reemplazar el botón es gratis siempre. Energy **provisional**, privada de `codex_hack`: base 10, crear cuesta 1, sin recarga. Con el modo cerrado, `E` a 80 px o menos pulsa el botón y emite `ControlPressed { id }`; el mundo responde con el mensaje nuevo `ControlHandled { id }` de `codex_core` si alguien escucha ese `id` (el panel de luz, para `light-btn`). Sin respuesta en dos fotogramas el resultado es `NoEffect`: el botón parpadea en el color de fallo y la pista muestra `<id>: NoEffect`. Valores provisionales: `PRESS_RADIUS` 80 px, distancia de aparición 48 px, parpadeo 0,25 s, aviso 2 s.
- Alternativas descartadas: tokenizador a mano o el parser dentro de `codex_hack` (sin sintaxis real o sin poder probarlo ni reutilizarlo para el `div`); deducir `NoEffect` comparando con una lista de `id` conocidos (se desactualiza con cada listener nuevo); crear el botón junto al objeto seleccionado o en un lugar fijo de la sala (la regla "lo que se crea depende de dónde se crea" queda como [I-21](ideas.md#i-21)); cobrar también al corregir (distinguir una corrección de otra creación pide datos que esta pieza no necesita; se revisa con la Energy real).
- Motivo: cerrar el recorrido de S3 de punta a punta (botón con `id` equivocado da `NoEffect`, corregirlo enciende la luz) con el contrato mínimo y sin que el código de `codex_hack` conozca a quién escucha cada `id`. Decisiones de Horacio.
- Documentos: [diseño del editor](../superpowers/specs/2026-12-18-button-editor-design.md), [plan](../superpowers/plans/2026-12-18-button-editor.md), [especificación de la slice](../06-production/vertical-slice-spec.md#controles), [ideas](ideas.md) (I-21).
- Nota: la regla de un único botón con reemplazo gratis fue sustituida por [D-139](decision-log.md#d-139).

<a id="d-139"></a>
## D-139 — Los elementos creados se acumulan; el `div` sin material no tiene cuerpo
- Fecha: 2026-12-18
- Responde: la tercera pieza de S3 (`div` con y sin material) y el pedido de Horacio de crear sin tope, no reemplazar
- Decisión: **modifica [D-138](decision-log.md#d-138)**. Cada `Ctrl+Enter` válido crea un elemento **nuevo**; nada se reemplaza ni se borra y lo creado queda donde se creó hasta que algo lo recoja, lo rompa o le pase algo (todavía no existe). Un `id` equivocado cuesta 1 de Energy como toda creación de botón; corregirlo es crear otro. Entra el **`div` sin material**: estructura sin cuerpo, se ve y se escanea, el jugador lo atraviesa, no cuesta Energy ([editor-grammar](../05-technical/editor-grammar.md#construir-con-materiales)). Todo elemento creado se apoya en lo primero que tenga debajo, sea un sólido o **otro elemento creado**, así los `div` se apilan aunque no sean sólidos. `E` pulsa un solo botón dentro de 80 px: el más cercano en horizontal y, con igual distancia, el más reciente (así corregir un `id` tras varios errores pulsa el último escrito). Sin tope por ahora; la pregunta queda en [Q-123](open-questions.md#q-123).
- Alternativas descartadas: un tipo por etiqueta (duplica apilado y colocación); dejar el `div` para después (repite las reglas de apilado); mantener un solo botón con reemplazo gratis (D-138, no deja construir).
- Motivo: la creación debe sentirse como construir y equivocarse debe costar algo. Decisión de Horacio.
- Documentos: [diseño](../superpowers/specs/2026-12-18-multi-element-design.md), [plan](../superpowers/plans/2026-12-18-multi-element.md).

<a id="d-140"></a>
## D-140 — El panel del Hacker Mode muestra el HTML de cada objeto; la línea se libera al crear
- **Presentación modificada por [D-206](#d-206)**; la regla sigue vigente.
- Fecha: 2026-12-18
- Responde: la prueba manual de Horacio sobre el prototipo de S3 (el panel no decía qué elemento HTML forma cada objeto; la línea y el resultado quedaban de la creación anterior)
- Decisión: el panel suma la fila `html:` con el elemento que forma el objeto marcado, tal como se escribiría. Es opcional (componente `HtmlSource` en `codex_core`): sin él la fila no aparece. Lo que crea el editor muestra lo escrito, normalizado; la caja de madera es `<div id="WOOD_BOX_001" data-material="wood"></div>` y el panel de luz muestra `<div id="light-panel">???</div>` hasta que el jugador **crea** el botón que escucha (un botón con `id` `light-btn`); entonces se completa a `<div id="light-panel"><button id="light-btn"></button></div>` y queda así (componente `HtmlReveal`). El jugador descubre primero y después conoce la estructura completa de un panel de luz, por si luego quiere armar uno desde cero. El panel suma además la fila `escucha: id "light-btn"` (componente `Listens`), que da el `id` que espera sin decir que es un `button` ni cómo se arma: así se cumple la revelación al inspeccionar de [D-008](decision-log.md#d-008) para el `id`, y la estructura se descubre al crear. Una creación válida deja la línea libre; un error, `Denied` o `Unsupported` la conservan. Al cerrar el panel se olvidan el último resultado y su mensaje. `resultado:` suma el costo: `Applied (-1 energy)` o `Applied (sin costo)`; `energy:` sigue mostrando la reserva. El `div` sin material se dibuja como un borde menta brillante y translúcido con el cuerpo casi invisible.
- Alternativas descartadas: pista parcial del `id` como `light-b??` (frustra al probador sin NAVI); derivar la etiqueta del material (no sirve para un panel); dejar la fila solo para lo creado (la caja y el panel son parte de lo que se aprende a leer); `section` para el panel (introduce una etiqueta que el jugador no aprende todavía).
- Motivo: conocer el código que forma lo que se ve es el objetivo pedagógico ([D-004](decision-log.md#d-004)); y la línea del último elemento estorbaba al inspeccionar otra cosa. Más adelante la fila `escucha:` puede ceder su lugar a pistas del mundo (NAVI, inscripciones; [roadmap](../06-production/prototype-roadmap.md)). Las etiquetas de la caja y del panel son llamadas de diseño provisionales: Arturo las revisa porque se asignan en `codex_world`.
- Documentos: [CHANGELOG](../../CHANGELOG.md).

<a id="d-141"></a>
## D-141 — El Hacker Mode se abre también sin objeto que inspeccionar
- Fecha: 2026-12-18
- Responde: la prueba manual de Horacio. Con el editor de HTML ([D-138](decision-log.md#d-138), [D-139](decision-log.md#d-139)) hace falta poder escribir en lugares vacíos del mundo; si `Tab` no abre sin objeto cerca, ahí no se puede crear nada.
- Decisión: **sustituye la regla de `Tab` sin objeto de [D-137](decision-log.md#d-137)** (que no abría y mostraba "nada que inspeccionar aquí"). `Tab` abre siempre, pausa el mundo como siempre ([D-007](decision-log.md#d-007)) y `Esc` cierra. Sin objeto marcado, el panel muestra `id:`, `material:` y `dureza:` con `-`, esconde las filas `escucha:` y `html:`, y deja escribir y aplicar con `Ctrl+Enter`; los elementos se crean igual delante del jugador. La pista de pantalla dice `nada que inspeccionar aquí    [TAB] Escribir`. `←`/`→` no hacen nada sin objetos. El Scanner no cambia: sigue marcando el más cercano dentro de `SCAN_RADIUS`.
- Alternativas descartadas: abrir solo en zonas permitidas o con un objeto cerca (impide construir en el vacío, que es lo que se pidió); una tecla distinta para escribir (dos modos para lo mismo).
- Motivo: el Hacker Mode es también el editor; inspeccionar y escribir comparten panel. Decisión de Horacio.
- Documentos: [diseño del Scanner](../superpowers/specs/2026-12-18-scanner-selection-design.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md#controles).

<a id="d-142"></a>
## D-142 — Las flechas ←/→ mueven el cursor de la línea; el objeto se cambia con ↑/↓
- Fecha: 2026-12-18
- Responde: la prueba manual de Horacio. Con el panel abierto `←`/`→` cambiaban de objeto ([D-137](decision-log.md#d-137)) y no dejaban corregir un solo carácter de la línea.
- Decisión: **modifica [D-137](decision-log.md#d-137)**. En la línea de entrada `←`/`→` mueven el cursor, `Inicio`/`Fin` van a los extremos, `Supr` y `Retroceso` borran en el cursor y los caracteres se insertan en él (respetando el tope de 80). El cursor se dibuja `|` en el medio y `_` al final; vuelve al final al abrir el panel y al liberarse la línea por una creación. **PROPUESTA provisional:** el objeto marcado se cambia con `↓` (siguiente) y `↑` (anterior), con vuelta al llegar al final. Las teclas de cambio de objeto son una llamada mía, sujeta a que Horacio la confirme.
- Alternativas descartadas: cambiar de objeto con `Tab`/`Mayús+Tab` (`Tab` ya abre y cierra el modo); `Ctrl+←/→` (menos descubrible); mantener ←/→ para objetos y mover el cursor con el mouse (no hay mouse en el prototipo).
- Motivo: escribir código exige corregir un carácter sin borrar lo que sigue. Decisión de Horacio; las teclas ↑/↓ quedan por confirmar.
- Documentos: [diseño del Scanner](../superpowers/specs/2026-12-18-scanner-selection-design.md), [CHANGELOG](../../CHANGELOG.md).

<a id="d-143"></a>
## D-143 — Las etiquetas sin cerrar y la sintaxis autocerrada se rechazan con pista
- Fecha: 2026-12-18
- Responde: [Q-122](open-questions.md#q-122).
- Decisión: el editor de HTML **rechaza** una etiqueta sin cerrar (`<button>`) como `SyntaxError`, y también la forma autocerrada (`<button />`, `<div />`), que no es HTML válido para esas etiquetas. La pista actual se conserva: los botones se cierran con `</button>`, no con `/>`. No hay reparo automático.
- Alternativas descartadas: autocerrar como un navegador (oculta el concepto de etiqueta de cierre); aceptar `<button />` (se aparta de [D-009](decision-log.md#d-009)).
- Motivo: fidelidad al HTML real y la pista ya enseña la regla. Decisión de Horacio.
- Documentos: [D-138](decision-log.md#d-138), [CHANGELOG](../../CHANGELOG.md).

<a id="d-144"></a>
## D-144 — `↓`/`↑` quedan firmes como teclas para cambiar de objeto
- Fecha: 2026-12-18
- Responde: las teclas provisionales de [D-142](decision-log.md#d-142).
- Decisión: **confirma D-142**. En el Hacker Mode abierto, `↓` marca el objeto siguiente y `↑` el anterior, con vuelta al llegar al final. Ya no son provisionales; la ayuda del panel las muestra como `[↑/↓] Objeto`.
- Motivo: Horacio las probó jugando y funcionan. Decisión de Horacio.
- Documentos: [diseño del Scanner](../superpowers/specs/2026-12-18-scanner-selection-design.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md#controles).

<a id="d-145"></a>
## D-145 — Sin tope de elementos creados, por ahora
- Fecha: 2026-12-18
- Responde: [Q-123](open-questions.md#q-123).
- Decisión: el prototipo **no limita** cuántos elementos se crean por sala o por jugador; el límite real es la Energy (los botones cuestan 1, los `div` sin material son gratis, [D-139](decision-log.md#d-139)). Se revisa si aparece un problema de rendimiento o de apilado, o al decidir [Q-124](open-questions.md#q-124) (borrar lo creado) y contra [R-53](game-breaking-risks.md#r-53).
- Motivo: se quieren elementos "infinitos" mientras haya recursos ([D-139](decision-log.md#d-139)). Decisión de Horacio.
- Documentos: [open-questions](open-questions.md#q-123), [prototype-roadmap](../06-production/prototype-roadmap.md).

<a id="d-146"></a>
## D-146 — Lo recién creado queda seleccionado con el panel abierto
- Fecha: 2026-12-18
- Responde: la prueba manual de Horacio. La lista del Scanner se calcula al abrir ([D-137](decision-log.md#d-137)), así que un elemento creado con `Ctrl+Enter` no se podía marcar con `↓`/`↑` hasta cerrar y reabrir.
- Decisión: **modifica D-137**. Al crear un elemento con el panel abierto, ese elemento pasa a ser el seleccionado (el panel y el contorno lo muestran) y entra primero en la lista de objetos; `↓` lleva al siguiente (el que estaba marcado antes) y `↑` vuelve a él. Un objeto que aparezca por otra vía con el panel abierto no roba la selección.
- Motivo: se escribe, se crea y se quiere ver el resultado enseguida. Decisión de Horacio.
- Documentos: [diseño del Scanner](../superpowers/specs/2026-12-18-scanner-selection-design.md), [CHANGELOG](../../CHANGELOG.md).

<a id="d-147"></a>
## D-147 — Un `div` con `data-material` derrama agua o arena y se disuelve
- Fecha: 2026-12-18
- Responde: la propuesta de Horacio de que los `div` tomen los materiales nuevos de la simulación ([I-23](ideas.md#i-23)).
- Decisión: `<div data-material="water">` y `<div data-material="sand">` **derraman** su material en vez de crear un objeto. Al aplicar, las celdas **libres** de una caja de 48×48 px delante del jugador (16×16 celdas de la grilla de 320×180) se llenan del material, y el `div` desaparece: no queda ningún elemento en el mundo. Desde ahí manda la simulación: el agua cae y se esparce, la arena cae y se apila ([D-004](decision-log.md#d-004)). El costo es de **3 de Energy**, provisional ([Q-126](open-questions.md#q-126)). Cualquier otro valor de `data-material` (`wood`, `stone`, una errata) es `Unsupported` con el mensaje "por ahora water o sand", sin cobrar y sin crear nada; `wood` y `stone` esperan la definición de `Material` de Arturo. `data-material` en un botón se ignora, como cualquier `data-*`.
- Alternativas descartadas: un bloque fijo de agua o arena (rompe D-004: sería un objeto rígido que finge ser material, y no se podría nadar ni apilar); que el `div` quede como emisor (acumula elementos, Q-124); derramar sobre celdas ocupadas (pisa paredes y objetos).
- Motivo: el material se comporta como Arturo lo programó y el jugador lo usa sin casos especiales: llena un pozo y sube nadando, o hace una escalera de arena. El editor no escribe en la grilla: emite `SpawnMaterial` (en `codex_core`) y `codex_world` lo atiende (`pour.rs`). Decisión de Horacio; el costo queda provisional.
- Documentos: [editor-grammar](../05-technical/editor-grammar.md), [CHANGELOG](../../CHANGELOG.md).

<a id="d-148"></a>
## D-148 — Período sin daño tras un golpe: ~1 s, también para el fuego
- Fecha: 2026-12-18
- Responde: Q-128
- Decisión: tras recibir daño el jugador queda ~1 s sin recibir más (con parpadeo del sprite). El fuego también respeta ese período. La duración es provisional y se ajusta jugando.
- Motivo: sin ese margen dos golpes seguidos matan antes de poder reaccionar ([health-plan](../06-production/health-plan.md)).
- Documentos: [health-plan](../06-production/health-plan.md).

<a id="d-149"></a>
## D-149 — La muerte se muestra con un fundido breve
- Fecha: 2026-12-18
- Responde: Q-129
- Decisión: al morir hay un fundido breve en vez de un corte seco. La animación de muerte llega con el arte.
- Motivo: un corte desorienta ([health-plan](../06-production/health-plan.md)).
- Documentos: [health-plan](../06-production/health-plan.md).

<a id="d-150"></a>
## D-150 — La vida del jugador se guarda en cuartos de corazón y se muestra con corazones
- Fecha: 2026-12-18
- Responde: Q-127 ([I-27](ideas.md#i-27))
- Decisión: la vida se guarda en **cuartos de corazón** (3 corazones = 12 cuartos) y se dibuja con corazones. El daño continuo (fuego, asfixia) saca de a un cuarto; los golpes normales, de a medio corazón o más. Cambiar la vista a una barra no obliga a cambiar las reglas.
- Alternativas descartadas: barra con porcentaje y cantidad (escala mejor entre enemigos muy distintos, pero se lee peor y no encaja con "subir medio corazón"); corazones enteros (demasiado grueso para el daño continuo).
- Documentos: [health-plan](../06-production/health-plan.md).

<a id="d-151"></a>
## D-151 — Se mantiene el roguelite y la sala se reinicia al morir
- Fecha: 2026-12-18
- Responde: Q-130
- Decisión: se mantiene lo ya definido en [runs-and-death](../03-systems/runs-and-death.md): al morir se vuelve al último santuario, se conserva lo aprendido y lo confirmado y el tramo se regenera; la sala vuelve a su estado inicial, materiales incluidos. La protección contra morir de golpe está en el colchón de vida, el período sin daño ([D-148](#d-148)) y el santuario, no en evitar la muerte. Regla de diseño: en la slice nada mata de un golpe desde la vida llena.
- Motivo: ya es un roguelite con progresión pedagógica; el Hacker Mode pausa el mundo, así que inspeccionar es seguro.
- Documentos: [health-plan](../06-production/health-plan.md).

<a id="d-152"></a>
## D-152 — Asfixia con un medidor de aire que aparece solo cuando falta
- Fecha: 2026-12-18
- Responde: Q-131 ([I-18](ideas.md#i-18))
- Decisión: si el jugador se queda sin corazones, muere, también por asfixia. Un **medidor de aire** aparece solo cuando falta oxígeno: se vacía bajo el agua o bajo materiales que lo tapan y se llena al volver al aire. Con el medidor vacío hace daño en cuartos, como el fuego, y un filtro de color leve en pantalla avisa. Hasta que haya oxígeno en la simulación, "falta aire" se mide con las celdas de la cabeza. Se construye en H3, no antes.
- Documentos: [health-plan](../06-production/health-plan.md).

<a id="d-153"></a>
## D-153 — `/scan` ubica lo oculto y `E` lo revela
- Fecha: 2026-12-18
- Responde: la fila «Revelar el panel con el Scanner» de [Pendientes del panel de luz](../06-production/prototype-roadmap.md), el paso 1 de la [primera creación](../06-production/vertical-slice-spec.md#la-primera-creación-d-114-d-125) y la idea [I-33](ideas.md#i-33).
- Decisión: el panel de luz **nace oculto**, no se ve y el Scanner no lo elige ni el Hacker Mode lo puede leer. Se descubre en dos pasos del jugador:
  1. **`/scan`** (una línea que empieza con `/` no es HTML; con el Hacker Mode abierto y `Ctrl+Enter`, gratis) **ubica** lo oculto al alcance del Scanner (280 px): un anillo menta crece hasta el radio (0,6 s) y sobre cada objeto ubicado hace un **destello de contorno** de 1,5 s que se **apaga**. El objeto sigue oculto. El contorno no queda: si el jugador no recuerda dónde estaba, vuelve a escanear (cada `/scan` repite el destello).
  2. **`E`** cerca (80 px, el radio de pulsar botones) de un objeto ubicado lo **revela**: aparece con una *materialización digital* (el cuerpo parpadea durante 0,48 s hasta quedar firme y su contorno hace un destello de 0,5 s). Recién entonces el Scanner lo puede marcar y el Hacker Mode leerlo (`escucha:`, `html:`).
  `E` sobre algo oculto que no se escaneó no hace nada. Si hay un **botón creado** al alcance, `E` es del botón (gana lo que el jugador acaba de escribir) y no revela. Un `div` no se pulsa y no quita la `E`. La luz **no** revela el panel: crear `light-btn` sin escanear enciende la luz igual, pero el panel sigue oculto. Escanear es ubicar y accionar es ver; el HTML es lo que hace reaccionar al panel (D-008), no lo que lo hace aparecer. La ayuda del panel muestra `[/scan] Escanear` desde el primer `Tab`. Un comando desconocido da `Unsupported` con «Por ahora: /scan», sin costo y conservando la línea. Volver a ocultar el panel al reiniciar la práctica, al morir o al descansar en el santuario queda abierto ([Q-134](open-questions.md#q-134)): hasta decidirlo, lo revelado no se vuelve a ocultar.
- Alternativas descartadas: revelar al acercarse (sin acción del jugador); revelar con `Tab` y el panel marcado (sin pista de que hay algo que hacer, y no depende de que NAVI invite); contorno tenue persistente (el jugador no tendría que recordar ni volver a escanear, y se pidió lo contrario); que `/scan` revele de golpe (el panel aparecía sin que el jugador hiciera nada más); que la luz revele el panel (su aparición no tenía relación con lo que el jugador hacía); una tecla de escaneo nueva (`E` ya es «interactuar»); un haz de luz (pide arte y luz real de S1). Otras animaciones de revelación consideradas: un barrido de arriba hacia abajo (pide recortar el sprite) y un encendido tipo CRT que escala el cuerpo (toca la escala y el tamaño del contorno).
- Motivo: el jugador descubre el Scanner por una acción deliberada, comparte gramática con el `/restore` propuesto en [Q-125](open-questions.md#q-125), y ver el panel es la consecuencia de algo que hace en el lugar. **Costo aceptado:** dos acciones más antes de la primera creación (`/scan` y `E`) y una segunda gramática antes del primer HTML; se mide en el playtest con V-8 y, si cansa, se acorta. Contrato nuevo en `codex_core`: `Unscanned` (objeto oculto), reutilizable para `SIGN_01`; `Located`, `Flash` y `Materializing` son privados de `codex_hack`. Decisión de Horacio; el radio de 280 px, la gratuidad, las duraciones y el marco cuadrado del anillo (no un círculo) son provisionales, y la materialización es una propuesta mía a revisar jugando.
- Documentos: [diseño](../superpowers/specs/2026-12-18-scanner-reveals-panel-design.md), [plan](../superpowers/plans/2026-12-18-scanner-reveals-panel.md), [prototype-roadmap](../06-production/prototype-roadmap.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [CHANGELOG](../../CHANGELOG.md).

<a id="d-155"></a>
## D-155 — El Codex mínimo: menú `C`, tres clases de entrada y desbloqueo por descubrimiento
- Fecha: 2026-12-18
- Responde: la fila «Registrar la primera creación en el Codex» de [Pendientes del panel de luz](../06-production/prototype-roadmap.md) y el [Codex](../02-pedagogy/codex.md) de `PROPUESTA`.
- Decisión: se implementa la **expresión mínima** del Codex y se deja planeado el resto.
  - **Menú:** `C` lo abre solo con el Hacker Mode cerrado; `C` o `Esc` lo cierran; es gratis y **pausa el mundo** (con el Codex abierto, `E` no pulsa ni revela). Abrir el Hacker Mode lo cierra. Lista a la izquierda, detalle a la derecha, `↑`/`↓` para elegir; lo no desbloqueado no se muestra, salvo las entradas con `teaser`, que se ven como `???`; las nuevas llevan una marca hasta leerlas.
  - **Tres clases de entrada:** **Habilidad** (lo que el personaje ya sabe hacer: Hacker Mode, Scanner y Escribir código, con sus teclas y costos; las tres **visibles desde el inicio**, porque son del personaje y el jugador las necesita a mano), **Concepto** (dato real de HTML, CSS o JS: qué es, sintaxis, ejemplo, **en el juego**, errores frecuentes, relacionado) y **Hallazgo** (algo que el jugador encontró en el mundo). Nacen doce entradas: tres habilidades, seis de HTML, dos hallazgos y una de CSS en `teaser`.
  - **Desbloqueo por descubrimiento:** al **encontrar el concepto**, con un mínimo de HTML: las habilidades y `html.element` están desde el inicio; `html.attribute` y `html.id` al mostrarse por primera vez las filas `html:` y `escucha:`; `html.button`, `html.div` y `html.data-attribute` al crearlos; `finding.first-creation` al encenderse la luz.
  - **Aviso:** «Codex: nueva entrada [C]», 2 s en tiempo real, sin pausar; varias seguidas se funden en una.
  - El Codex **solo crece**: morir o reiniciar la sala no lo toca ([D-026](#d-026)) y el Hacker Mode no lo modifica.
- Alternativas descartadas: desbloquear todo desde el inicio (sin sensación de descubrir y con spoilers); desbloquear por quest (el Codex mínimo no tiene quests); contenido real de CSS y JS ahora (spoilea y no hay herramientas que lo usen todavía); un menú que no pausa (el jugador podría morir leyendo).
- Motivo: el Codex es la memoria del aprendizaje; con esta versión ya registra lo que el jugador descubre y le da dónde repasar sintaxis real sin salir del juego.
- Contrato nuevo en `codex_core` (solo agrega): mensaje `Discovered { id }`. Lo emiten `codex_hack` y `codex_world`; lo escucha `codex_book`, crate nuevo que no depende de `codex_world`. **A acordar con Arturo.** Los textos de las doce entradas son un borrador mío, a revisar por Horacio. Fuera de alcance: las habilidades que se ganan jugando (como `/restore`, [Q-125](open-questions.md#q-125)), Quests, References, Recetas, búsqueda, notas, guardado en disco, G-18 y un Codex diegético.
- Documentos: [diseño](../superpowers/specs/2026-12-18-codex-minimal-design.md), [plan](../superpowers/plans/2026-12-18-codex-minimal.md), [codex](../02-pedagogy/codex.md), [prototype-roadmap](../06-production/prototype-roadmap.md), [CHANGELOG](../../CHANGELOG.md).

<a id="d-154"></a>
## D-154 — Hay un solo Mímico, y toma varias formas
- Fecha: 2026-12-18
- Responde: la charla sobre [I-28](ideas.md#i-28) e [I-29](ideas.md#i-29) al hacer los ataques del Mímico ([health-plan](../06-production/health-plan.md)).
- Decisión: el Mímico es **una sola criatura con varias formas**; el cofre es una de ellas, no una especie aparte. En la slice solo se ve el cofre ([D-128](decision-log.md#d-128)). Cuando tenga otras formas, la forma que tiene siempre se ve en lo que el Scanner lee (`class` de lo que imita) y su `data-type="mimic"` sigue siendo la pista verdadera: inspeccionar antes de tocar enseña lo mismo con cualquier forma. Muerde cuando lo quieren **abrir** o usar, no al tocarlo.
- Alternativas descartadas: una especie distinta por cada imitación (obliga a duplicar la criatura y diluye la idea de que lo que ves no es lo que es); que cambie de forma sin pista en el Scanner (castiga sin enseñar).
- Motivo: es una sola criatura para diseñar, dibujar y balancear su vida y su daño; refuerza el eje "presentación contra comportamiento" que ya tiene Naranjoso; y una sola pista de inspección sirve para todas las formas.
- Queda abierto: qué formas toma y con qué regla de contexto ([I-28](ideas.md#i-28)); si imita criaturas (no a Naranjoso, que es único, [D-059](decision-log.md#d-059)); la variante que escapa con un punto rojo en el ojo ([I-29](ideas.md#i-29)); y si al ser descubierta o al morder se convierte en algo cercano o en el jugador ([I-34](ideas.md#i-34)).
- Documentos: [bestiary](../01-narrative/bestiary.md), [health-plan](../06-production/health-plan.md).

<a id="d-156"></a>
## D-156 — Los objetos tienen cuerpo físico; cavar empieza atravesando y termina moviendo granos
- Fecha: 2026-12-18
- Responde: [Q-136](open-questions.md#q-136), [Q-137](open-questions.md#q-137) y [Q-138](open-questions.md#q-138), del análisis [body-material-interaction](../03-systems/body-material-interaction.md) ([I-35](ideas.md#i-35)).
- Decisión:
  1. **Cavar (Q-136):** el cavar **mueve los granos** (opción B del análisis), pero se **empieza atravesando** (opción A, el cuerpo pasa sin moverlos) y se **mide** el rendimiento antes de pasar a B.
  2. **Objetos (Q-137):** los objetos creados tienen **gravedad, soporte, peso y flotabilidad**: caen si se quedan sin soporte, se apoyan en lo que tengan abajo (piso, otro objeto o material) y flotan o se hunden en el agua según su peso. Qué peso y flotabilidad tiene cada material se define aparte.
  3. **Pisar (Q-138):** el jugador **puede pararse sobre un elemento creado cuando es lógico** (por tamaño y material); no es siempre ni nunca. La regla fina queda por definir al implementarlo.
- Motivo: un solo modelo físico para todo cuerpo ([I-35](ideas.md#i-35)); los objetos que la simulación trata como cosas con masa evitan casos especiales (un botón nunca queda enterrado porque la gravedad lo asienta sobre lo que haya).
- Queda abierto: [Q-139](open-questions.md#q-139) (cómo se coloca un elemento nuevo: la gravedad cambia el problema); la regla de "lógico" de Q-138; pesos y flotabilidades; y el costo de B, a medir.
- Documentos: [body-material-interaction](../03-systems/body-material-interaction.md).

<a id="d-157"></a>
## D-157 — Un elemento nuevo se coloca delante del jugador y la física lo asienta
- Fecha: 2026-12-18
- Responde: [Q-139](open-questions.md#q-139), con lo decidido en [D-156](#d-156).
- Decisión: opción **A** del análisis: `codex_hack` crea el elemento delante del jugador, un poco más arriba, con los componentes de cuerpo de `codex_core`, y `codex_world` lo hace caer y apoyarse. **No hay contrato de superficie.** El **vínculo de apoyo** (opción E: cada objeto guarda sobre qué descansa y cae si eso desaparece) se agrega **solo si hace falta** para el soporte de [D-156](#d-156).
- Alternativas descartadas por ahora: consulta de superficie por columna y pedido y respuesta (duplican la física); el mouse para elegir el lugar queda como mejora de interfaz para más adelante ([I-36](ideas.md#i-36)).
- Motivo: un solo modelo físico, sin contrato nuevo que mantener sincronizado con la simulación.
- Documentos: [body-material-interaction](../03-systems/body-material-interaction.md).

<a id="d-158"></a>
## D-158 — La inscripción `SIGN_01` aparece con la luz y se registra al inspeccionarla
- Fecha: 2026-12-18
- Responde: la fila `SIGN_01` de [Pendientes del panel de luz](../06-production/prototype-roadmap.md#pendientes-del-panel-de-luz) y «Una pista para volver» de la [spec de la slice](../06-production/vertical-slice-spec.md); concreta [D-126](#d-126).
- Decisión:
  - Una inscripción lateral `SIGN_01` **aparece sola cuando se enciende la luz**, sin `/scan` ni `E`. Antes de eso no se ve, el Scanner no la elige y el Hacker Mode no la lee. No lleva `Unscanned`: lo oculto por falta de luz no es lo oculto por escanear, y así `/scan` no la ubica a oscuras.
  - **«Inspeccionarla»** es que el panel del Hacker Mode la muestre con el modo abierto (el mismo criterio que `html.attribute` y `html.id`). Entonces se desbloquean en el Codex `finding.sign-01` y `css.unknown-property`. Su fila `html:` muestra la propiedad ilegible como `???`.
  - **Su visibilidad sigue a la luz; la marca del Codex es lo permanente.** Si Q-134 se resuelve reiniciando la luz, la inscripción vuelve a ocultarse y la marca no se pierde.
  - No tiene colisión, no da recursos, no cambia Energy ni vida y no habilita CSS.
  - **El Scanner no elige objetos con `Visibility::Hidden`** (hasta ahora solo ignoraba los `Unscanned`).
- Alternativas descartadas: pedir `/scan` y `E` (se parecía demasiado a la primera creación); una versión atenuada que se «enfoca» con `/scan`; exigir que quede elegida un tiempo (un temporizador para evitar un problema que no lo es); un emisor en `codex_world` (no ve el `HackMode`); un caso especial por id en `codex_hack` (mete un secreto del mundo en el Hacker Mode).
- Motivo: es la primera vez que el jugador ve que el juego guarda algo que todavía no sabe leer, sin agregarle pasos a una prueba que ya tiene varios.
- Contrato nuevo en `codex_core` (solo agrega): el componente `DiscoversOnInspect(&[ids])`, reutilizable para cualquier secreto futuro; la entrada del Codex es dato del objeto. **A acordar con Arturo.** La posición (x = -200, a la derecha del panel de luz y antes del pedestal; el lado derecho lo ocupan Naranjoso y el Mímico), el tamaño y el material son provisorios, a la espera del mapa de las dos pantallas.
- Documentos: [diseño](../superpowers/specs/2026-12-18-sign-01-design.md), [plan](../superpowers/plans/2026-12-18-sign-01.md), [prototype-roadmap](../06-production/prototype-roadmap.md), [CHANGELOG](../../CHANGELOG.md).

<a id="d-159"></a>
## D-159 — Las fases del team-plan ordenan la slice
- Fecha: 2026-12-19
- Responde: [Q-141](open-questions.md#q-141), de [C-27](contradictions.md#c-27) y [C-28](contradictions.md#c-28).
- Decisión: las fases 0 a 4 del [team-plan](../06-production/team-plan.md#fases) son el único esquema de la slice. El [roadmap](../06-production/prototype-roadmap.md) da el criterio para pasar de una fase a la siguiente, y su Integración se divide en sistemas (fase 2) y armado (fase 3). La [spec](../06-production/vertical-slice-spec.md#sistemas-que-hay-que-construir) ubica cada sistema en su fase. Las duraciones de planificación son las del team-plan, solo para las fases que faltan.
- Alternativas descartadas: que manden los pasos del roadmap (se pierde el corte entre construir los sistemas y armar las pantallas); fusionar todo en una sola tabla (el cambio más grande, sin ganancia para la slice).
- Motivo: el team-plan es el más detallado y ya reparte el trabajo por frente; el roadmap aporta lo que al team-plan le falta, el criterio de paso.
- Confirman: Horacio y Arturo.
- Documentos: [team-plan](../06-production/team-plan.md#fases), [prototype-roadmap](../06-production/prototype-roadmap.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md#sistemas-que-hay-que-construir), [engine-evaluation](../05-technical/engine-evaluation.md#cómo-decidir-spikes-técnicos), [art-workflow](../06-production/art-workflow.md).

<a id="d-160"></a>
## D-160 — Flujo de ramas: todo pasa por `dev`, y `main` se actualiza al cerrar cada fase
- Fecha: 2026-12-19
- Responde: [Q-140](open-questions.md#q-140), de [C-25](contradictions.md#c-25) y [C-26](contradictions.md#c-26).
- Decisión: toda rama de trabajo sale de `dev` y vuelve a `dev` por PR, como dice [`CLAUDE.md`](../../CLAUDE.md). `main` es la rama estable: se actualiza desde `dev` al cerrar cada fase del [team-plan](../06-production/team-plan.md#fases) ([D-159](#d-159)); la próxima vez, al terminar la fase 2.
- Alternativas descartadas: todo contra `main`, como decía el team-plan (obliga a cambiar la forma de trabajar desde la v0.2.0); actualizar `main` en cada versión (lo vuelve un espejo de `dev`); solo en hitos grandes (`main` quedaría meses sin moverse).
- Motivo: es el flujo que se usa desde la v0.2.0, y cerrar una fase da un corte con sentido para la versión estable.
- Confirman: Horacio y Arturo.
- Documentos: [`CLAUDE.md`](../../CLAUDE.md), [team-plan](../06-production/team-plan.md).

<a id="d-161"></a>
## D-161 — La mordida de Naranjoso quita medio corazón; nada mata de un golpe desde la vida llena
- Fecha: 2026-12-19
- Responde: [Q-143](open-questions.md#q-143), de [C-36](contradictions.md#c-36).
- Decisión: la mordida de Naranjoso quita **medio corazón** (2 cuartos, [D-150](#d-150)). En la slice **ningún golpe mata desde la vida llena** (3 corazones, 12 cuartos): el peligro es acumular golpes con poca vida, no un golpe suelto. Todo daño de la slice respeta esa regla; hoy la rodada de Naranjoso quita un cuarto y la mordida del Mímico tres ([Q-132](open-questions.md#q-132)).
- Alternativas descartadas: un corazón entero, como decía la spec (acorralado, mata en tres mordidas y deja al Mímico, que no se ve venir, por debajo de Naranjoso); medio corazón sin fijar la regla general (cada daño nuevo volvería a abrir la misma discusión).
- Motivo: el juego enseña a programar; morir rápido castiga inspeccionar y probar. El colchón de vida, el período sin daño ([D-148](#d-148)), el Hacker Mode que pausa y el santuario protegen sin quitar el riesgo.
- Confirman: Horacio y Arturo.
- Documentos: [vertical-slice-spec](../06-production/vertical-slice-spec.md#naranjoso), [the-way-home](../04-content/quests/the-way-home.md), [health-plan](../06-production/health-plan.md#reglas).

<a id="d-162"></a>
## D-162 — Los documentos hablan en presente; la historia vive en registros
- Fecha: 2026-12-19
- Responde: [Q-148](open-questions.md#q-148).
- Decisión: los documentos de `docs/` dicen lo que hay y lo que falta, en presente. La historia (qué cambió, cuándo y quién) vive solo en registros: el [`CHANGELOG`](../../CHANGELOG.md), este decision log, la auditoría (`C`, `Q`, `R`, `G`, `I`), [known-issues](../06-production/known-issues.md), `docs/superpowers/` y git.
  - **known-issues** es un registro: cada K-xx puede decir quién lo vio y cuándo, porque sirve para reproducirlo. Al arreglarse pasa al `CHANGELOG` y sale de la lista.
  - **`docs/superpowers/`** guarda los planes y diseños con fecha de cada tarea de código. No se corrigen: cada uno lleva arriba una línea de estado («Ejecutado; el diseño vigente está en …», y «superado por D-xxx» si cambió).
  - **Lo descartado no se tacha**: se borra del documento y queda en el decision log.
- Alternativas descartadas: known-issues sin fechas ni autores (se pierde cómo reproducir); borrar los planes al integrarlos o moverlos a un archivo aparte (se pierde la vista rápida de cómo se hizo cada pieza); conservar filas tachadas (es historia esparcida fuera de los registros).
- Motivo: un documento con historia mezclada no deja ver qué vale hoy; los registros juntan la historia en pocos lugares conocidos.
- Confirma: Horacio.
- Documentos: [docs/README](../README.md#convenciones), [known-issues](../06-production/known-issues.md), [endings](../01-narrative/endings.md), [resources](../03-systems/resources.md).

<a id="d-163"></a>
## D-163 — Las rutas de la pared se nombran R-S1 a R-S4
- Fecha: 2026-12-19
- Responde: [C-47](contradictions.md#c-47).
- Decisión: las cuatro rutas de solución de la pared de la slice se nombran **R-S1** a **R-S4** (de «ruta-solución»). Los spikes técnicos quedan **S0–S3** y los santuarios se escriben «santuario 1», «santuario 5», etc., sin abreviatura «S».
- Alternativas descartadas: P1–P4 (de «pared»; la «P» colisiona con «pantalla» en la spec); mantener S1–S4 (triple colisión con spikes y santuarios).
- Motivo: cada serie de ítems tiene un prefijo único; la tabla de [nomenclatura](../README.md#nomenclatura-de-ítems) lo documenta.
- Confirman: Horacio y Arturo.
- Documentos: [vertical-slice-spec](../06-production/vertical-slice-spec.md#las-4-soluciones-de-la-pared-v-4), [docs/README](../README.md#nomenclatura-de-ítems).

<a id="d-164"></a>
## D-164 — La Energy base del jugador es 10
- Fecha: 2026-12-19
- Responde: [Q-147](open-questions.md#q-147).
- Decisión: la Energy base del jugador es **10** (provisoria). Vive en la constante `Energy::default()` de `codex_hack/src/editor.rs`. Se ajusta en el playtest.
- Alternativas descartadas: no fijarla (el validador de D-104 y las rutas de la pared dependen del valor).
- Motivo: el código ya usa 10; registrarlo evita que el número flote sin respaldo.
- Confirman: Horacio y Arturo.
- Documentos: [vertical-slice-spec](../06-production/vertical-slice-spec.md), [resources](../03-systems/resources.md).

<a id="d-165"></a>
## D-165 — Un `div` sin material no cuesta Energy, tampoco dentro del andamio
- Fecha: 2026-12-19
- Responde: [C-48](contradictions.md#c-48), [Q-145](open-questions.md#q-145).
- Decisión: un `div` sin material **no cuesta Energy**, tampoco dentro del andamio. El andamio da solidez al contenido, no cambia el costo de crear. Con material, el costo lo fija `MATERIAL_COST` y la fuente del material ([D-139](decision-log.md#d-139), [D-147](decision-log.md#d-147)).
- Alternativas descartadas: cobrar Energy por el `div` vacío dentro del andamio (contradice D-139 y el código, donde `Kind::Div => 0`).
- Motivo: coherencia con D-139 (el `div` sin material no es sólido y no cuesta) y con el código.
- Confirman: Horacio y Arturo.
- Documentos: [vertical-slice-spec](../06-production/vertical-slice-spec.md#las-4-soluciones-de-la-pared-v-4).

<a id="d-166"></a>
## D-166 — La documentación va directo a `dev`, sin pull request
- Fecha: 2026-12-19
- Complementa: [D-160](#d-160).
- Decisión: los cambios de **solo documentación** (`docs/`, `CHANGELOG.md` sin versión, `CLAUDE.md`, registros de auditoría) se commitean y se suben **directo a `dev`**, sin rama ni PR. Todo lo que toque código sigue saliendo de `dev` en una rama y volviendo por PR ([D-160](#d-160)); si un cambio mezcla código y documentación, va por PR. La documentación sola no suma versión.
- Alternativas descartadas: un PR por cada cambio de documentación (gasta números de PR en cambios sin código y ensucia el historial de versiones).
- Motivo: los PR de documentación son muchos y chicos; con los versionados se acumulan números de PR que no aportan nada.
- Confirma: Arturo. Falta que lo confirme Horacio.
- Documentos: [`CLAUDE.md`](../../CLAUDE.md).

<a id="d-167"></a>
## D-167 — El jugador enterrado: la arena lo cubre, se mueve espeso y sale cavando
- Fecha: 2026-12-19
- Responde: [Q-150](open-questions.md#q-150), [Q-151](open-questions.md#q-151), [Q-152](open-questions.md#q-152), [Q-153](open-questions.md#q-153), [Q-155](open-questions.md#q-155), [Q-157](open-questions.md#q-157) y [Q-158](open-questions.md#q-158), de [I-35](ideas.md#i-35), [I-39](ideas.md#i-39), K-01 y K-02.
- Decisión:
  - **Arena que cae encima:** los granos siguen atravesando el cuerpo y se acumulan alrededor; el jugador **no sube sobre ellos**: se entierra de a poco.
  - **Medio espeso:** enterrado se mueve como en un líquido espeso (reusa el modelo del agua con otros números). Parado sobre arena **se hunde de a poco hasta los pies** y se queda ahí; al caminar se siente **pesado** y se va **liberando**. Los números (profundidad de reposo, velocidad, ritmo de liberación) son provisorios y se afinan jugando.
  - **Salir cavando:** saltos cortos si hay poca arena encima y brazadas si hay más, sin costo propio mientras no exista el aguante ([I-40](ideas.md#i-40)); el costo es el aire. Con el aguante, correr, cavar y la patada lo usan; sin aguante se sigue saltando y braceando, **más lento y restando vida de a poco**, y la patada, la brazada y el nado siguen funcionando, en una versión más débil.
  - **Aire con arena:** una constante `MOUTH_HEIGHT` con la altura de la nariz sobre los pies (~70 px) define la banda que, cubierta por agua o por arena, gasta aire al mismo ritmo (8 s, [D-152](#d-152)).
  - **Salida garantizada:** cavar siempre avanza, y un test prueba que desde cualquier pila posible hay salida dentro del tiempo de aire. Si no se llega, se muere y se reaparece en el santuario ([D-151](#d-151)).
  - **Pila que cae de golpe:** el daño depende de la masa, el peso y la densidad; a lo sumo uno **ínfimo** (tope de 1 cuarto, puede ser cero), nunca que mate ([D-161](#d-161)).
  - **Hacker Mode y `E` enterrado:** permitidos; puede ser de vida o muerte, y se piensa con habilidades futuras.
- Alternativas descartadas: que el jugador sea sólido para la arena (aplastado por la pila); que la arena lo empuje de costado; enterrado inmóvil o caminando libre; una tecla propia para cavar; la arena asfixiando más rápido o más lento que el agua; un tope de arena o un salvavidas que ceda, mientras el test no falle.
- Motivo: la grilla ya deja pasar los granos por el cuerpo, solo cambia la respuesta (enterrar en vez de subir); un solo medio nuevo, parecido a nadar, mantiene el control del jugador y una lectura clara.
- Quedan abiertas [Q-149](open-questions.md#q-149) (dónde termina el suelo), [Q-154](open-questions.md#q-154) (caja contra dibujo) y [Q-156](open-questions.md#q-156) (agua y arena a la vez), analizadas.
- Confirma: Arturo (2026-12-19). Falta que lo confirme Horacio.
- Documentos: [body-material-interaction](../03-systems/body-material-interaction.md), [known-issues](../06-production/known-issues.md).

<a id="d-168"></a>
## D-168 — Suelo y enterrado por profundidad, caja del jugador de 87 px y medios mezclados
- Fecha: 2026-12-19
- Responde: [Q-149](open-questions.md#q-149), [Q-154](open-questions.md#q-154) y [Q-156](open-questions.md#q-156), con lo decidido en [D-167](#d-167).
- Decisión:
  - **Suelo y enterrado:** se conserva el escalón de **4 celdas** (12 px). Por la profundidad de arena sobre la línea de los pies, medida como **promedio de las columnas del cuerpo**: de 0 a 2 celdas es superficie (camina normal y, quieto, se hunde hasta 2), de 2 a 4 es pesado (~65 % de la velocidad, se libera al caminar) y más de 4 es enterrado.
  - **Caja del jugador:** mide **87 px** (29 celdas; `PLAYER_HALF.y` de 33 a 43,5) y **no se agranda ningún dibujo**. El **pelo no cuenta como tangible para el daño**: la caja llega hasta la frente, de modo que un proyectil que pase por el pelo no lo golpea (a tener en cuenta cuando haya proyectiles). El ancho queda en 36 px. Los pasajes de los niveles miden al menos 96 px.
  - **Medios mezclados:** el **movimiento** mezcla los medios por la fracción del cuerpo que cubre cada uno, con propiedades por material (densidad, viscosidad); el **aire** se mide solo en la boca (`MOUTH_HEIGHT`, [D-167](#d-167)). Cada celda trae `{densidad, viscosidad, respirable, daño por segundo}`, así que los fluidos futuros no necesitan una regla por par.
- Alternativas descartadas: medir el máximo de las columnas (un grano suelto lo hace vibrar, K-01); una caja de 66 px con una zona aparte para la cabeza; que un solo material mande siempre.
- Motivo: el escalón de 4 celdas ya cubre la pendiente de la arena a la velocidad de caminar; la caja del tamaño del cuerpo dibujado hace coincidir lo que se ve con lo que choca y no rompe las salas de la slice; las propiedades por material escalan a fluidos nuevos.
- Confirma: Arturo (2026-12-19). Falta que lo confirme Horacio.
- Documentos: [body-material-interaction](../03-systems/body-material-interaction.md), [known-issues](../06-production/known-issues.md).

<a id="d-169"></a>
## D-169 — Cada mecanismo con listener tiene su propio sistema hasta que haya tres
- Fecha: 2026-12-19
- Responde: diseño de la compuerta `gate-btn` (B-GATE).
- Decisión: la compuerta se construye **como el panel de luz**: su propio estado y su propio sistema en `codex_world`, que lee `ControlPressed` y responde con `ControlHandled` cuando llega su `id`. En el contrato (`codex_core`) solo se comparte lo que el Hacker Mode necesita mostrar y encontrar (`Listens` y los datos de las filas del panel). **Cuando exista un tercer mecanismo que responda a un control, o un caso que permita ver una relación real entre ellos** (por ejemplo, que en W3 el jugador cambie qué hace un listener, [D-008](#d-008)), se pasa a **un mecanismo genérico de listener**: un solo sistema atiende a todo objeto con `Listens` y cada objeto define su reacción; el panel de luz y la compuerta se rehacen encima.
- Alternativas descartadas: el mecanismo genérico desde ahora (reescribe el panel de luz, que funciona, y diseña con dos casos que todavía no muestran qué tienen en común).
- Motivo: con dos mecanismos la repetición es chica (unas 20 líneas); generalizar con tres ejemplos a la vista evita una abstracción equivocada. El disparador queda escrito para que la repetición no crezca sin que nadie lo note.
- Confirma: Horacio. Falta que lo confirme Arturo (toca `codex_world` y `codex_core`).
- Documentos: este registro; el diseño de la compuerta lo cita.

<a id="d-170"></a>
## D-170 — La compuerta `gate-btn`: visible, responde siempre y abierta queda abierta
- Fecha: 2026-12-19
- Responde: diseño de la compuerta `gate-btn` (B-GATE); [vertical-slice-spec](../06-production/vertical-slice-spec.md) (Pantalla 2, R-S1, V-5).
- Decisión: la compuerta es **visible desde el inicio** (no nace oculta como el panel de luz) y **responde siempre**, haya luz o no. Un `button` con `id="gate-btn"` la abre: sube y deja de bloquear el paso y el material. Cualquier otro `id` da `NoEffect`. **Abierta, queda abierta al morir**, igual que el panel de luz queda encendido; si [Q-134](open-questions.md#q-134) se decide distinto, cambian los dos juntos.
- Alternativas descartadas: responder solo con la luz encendida (agrega un orden que la spec no exige, contra [D-003](#d-003)); cerrarse al morir (obliga a repetir lo ya entendido y se separa del panel de luz).
- Motivo: R-S1 premia entender, no repetir; el mecanismo está «a la vista», como dice NAVI; coherencia con el panel de luz.
- Confirma: Horacio. Falta que lo confirme Arturo (la compuerta vive en `codex_world`).
- Documentos: [diseño de la compuerta](../superpowers/specs/2026-12-19-gate-btn-design.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md#elementos).

<a id="d-171"></a>
## D-171 — El listener se muestra en palabras; su script queda como `???` hasta W3
- **Presentación modificada por [D-206](#d-206)**; la regla sigue vigente.
- Fecha: 2026-12-19
- Responde: diseño de la compuerta `gate-btn`; cómo se ve el listener de [D-008](#d-008) en la slice.
- Decisión: al inspeccionar un mecanismo con listener (el panel de luz y la compuerta), el panel del Hacker Mode muestra `escucha:` (el `id` que espera), **`evento:`** con el nombre real del evento y la acción en palabras (`click → abrir`, `click → encender`) y **`script: ???`** en un color atenuado. El texto JS del listener existe en el objeto pero **no se muestra en la slice**: se muestra en W3, cuando el jugador aprende JS y puede volver a leerlo y modificarlo ([D-008](#d-008)). El `???` del script no desbloquea nada en el Codex, para no competir con `SIGN_01` ([D-126](#d-126)).
- Alternativas descartadas: solo `escucha:` (el jugador ve qué espera pero no que dispara una acción); mostrar el JS real atenuado (mete sintaxis que todavía no se enseña y rompe el aprendizaje escalonado).
- Motivo: lo que se enseña es la idea de la web real ([D-004](#d-004)): un botón solo no hace nada, funciona porque algo lo espera y dispara una acción. `click` es el nombre real del evento ([D-009](#d-009)) y en W3 el jugador lo reconoce en `addEventListener`.
- Confirma: Horacio.
- Documentos: [diseño de la compuerta](../superpowers/specs/2026-12-19-gate-btn-design.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md#elementos).

<a id="d-172"></a>
## D-172 — Al pulsar un botón, un pulso viaja hasta lo que lo escucha
- Fecha: 2026-12-19
- Responde: diseño de la compuerta `gate-btn`; V-3 y V-5 de la [spec](../06-production/vertical-slice-spec.md#qué-tiene-que-probar).
- Decisión: al pulsar un botón creado, un pulso visible sale del botón y viaja hasta el objeto que lo escucha; si nadie escucha, se apaga junto al botón con el color de fallo. El pulso **va también hacia un objeto oculto**: es otra manera de encontrar lo oculto, y a su vez un descubrimiento que nadie explica. Solo muestra dónde está: no revela el objeto ni lo deja listo para `E`; revelarlo sigue siendo `/scan` y `E` ([D-153](#d-153)).
- Alternativas descartadas: que el pulso no vaya hacia lo oculto (más prolijo con `/scan`, pero pierde un hallazgo propio del jugador); que el pulso revele (reemplazaría a `/scan`).
- Motivo: hace visible la conexión entre el botón y lo que lo espera: lo que apareció al escribir es distinto de lo que pasó al pulsar (V-3), y el error se ve, no solo se lee (V-5).
- Confirma: Horacio.
- Documentos: [diseño de la compuerta](../superpowers/specs/2026-12-19-gate-btn-design.md).

<a id="d-173"></a>
## D-173 — «Mecanismos que esperan», un concepto del grupo MUNDO en el Codex
- Fecha: 2026-12-19
- Responde: diseño de la compuerta `gate-btn`; [D-155](#d-155).
- Decisión: el Codex suma un **concepto** en el grupo **MUNDO**, «Mecanismos que esperan»: algunos objetos esperan un control con cierto `id` y hacen algo cuando ocurre su evento. Se desbloquea la primera vez que el panel muestra una fila `evento:`, sea en el panel de luz o en la compuerta; el segundo no suma nada. La entrada `js.event-listener` queda para W3 y puede remitir a esta.
- Alternativas descartadas: `js.event-listener` en la slice (haría aparecer el grupo JS antes de tiempo); el grupo HTML (el listener no es HTML).
- Motivo: el concepto se enseña sin nombrar un lenguaje que todavía no se aprende ([D-171](#d-171)).
- Confirma: Horacio.
- Documentos: [diseño de la compuerta](../superpowers/specs/2026-12-19-gate-btn-design.md).

<a id="d-174"></a>
## D-174 — El pulso recorre el piso, enciende medio contorno y revela lo oculto que activa
- Fecha: 2026-12-19
- Responde: prueba de la compuerta `gate-btn`; reemplaza en parte a [D-172](#d-172) y [D-153](#d-153).
- Decisión:
  - **Recorrido.** El pulso sale del borde de abajo del botón y recorre la parte de arriba de lo sólido que se apoya en el piso (piso, pedestal, caja, botones creados), subiendo y bajando por cada escalón, hasta la base del objeto que escucha. Una plataforma que flota no cuenta. Va a velocidad constante. La arena y el agua no cuentan: el Hacker Mode no lee la simulación.
  - **Llegada.** Al llegar, el objeto se ilumina con el contorno de `/scan`, pero solo hasta la mitad: el borde de abajo y los dos lados suben desde la base hasta la mitad de su alto. Después se apaga como el destello de `/scan`.
  - **Revelar.** Si el objeto estaba oculto (`Unscanned`), al llegar el pulso **se revela** con la misma materialización que `/scan` + `E`. Vale para cualquier mecanismo oculto, no solo el panel de luz: crear `light-btn` sin escanear y pulsarlo enciende la luz y hace aparecer el panel.
  - Con un `id` equivocado no cambia nada: el pulso se apaga junto al botón.
- Alternativas descartadas: que solo la luz revele el panel (una regla especial del panel; otro mecanismo oculto no aparecería); que el pulso siga la arena y el agua (pide ampliar el contrato con la simulación).
- Motivo: la aparición ahora sí sale de lo que hizo el jugador: escribió el `id` exacto y pulsó el botón. Es la objeción con la que [D-153](#d-153) descartó que la luz revelara el panel. `/scan` + `E` sigue siendo la otra manera de encontrarlo.
- Confirma: Horacio. Velocidad, duraciones y el «medio» exacto son provisionales.
- Documentos: [diseño de la compuerta](../superpowers/specs/2026-12-19-gate-btn-design.md).

<a id="d-175"></a>
## D-175 — La madera creable, el Material y el contacto de los enemigos con el material
- Fecha: 2026-12-20
- Responde: [Q-159](open-questions.md#q-159), [Q-160](open-questions.md#q-160), [Q-161](open-questions.md#q-161), [Q-162](open-questions.md#q-162), [Q-164](open-questions.md#q-164), [Q-165](open-questions.md#q-165), [Q-166](open-questions.md#q-166), [Q-167](open-questions.md#q-167), [Q-169](open-questions.md#q-169), [Q-172](open-questions.md#q-172) y [Q-173](open-questions.md#q-173).
- Decisión:
  - **`div data-material="wood"`:** un **objeto rígido** (no celdas), con cuerpo físico y que arde. Es **sólido y apilable**, y además **se puede patear o mover según su tamaño y peso**; los detalles (sostenerlo, que ruede, que cueste más empujar una pila, desgranarlo, armas y proyectiles) quedan como idea en [I-42](ideas.md#i-42).
  - **`Material`:** una tabla única en `codex_core` con los seis materiales de la [matriz](../03-systems/materials-matrix.md), con sus números tal cual (madera: dureza 25). Solo la madera tiene comportamiento por ahora; los números se ajustan jugando (más duros si se ven blandos, y al revés).
  - **Peso:** la madera **hueca flota y la maciza se hunde**, como un tronco. Cuál es la forma por defecto del `div` queda en [Q-175](open-questions.md#q-175).
  - **Al arder:** desaparece con humo, como hoy; la **ceniza** se aplica en la fase de [I-16](ideas.md#i-16).
  - **Costo:** 3 de Energy por `div` más el tope por sala de la reserva de 3 tablones (Z2-10). Si resulta mucho se ajusta. La idea de que la Energy sean los tokens que gasta NAVI queda en [I-43](ideas.md#i-43) porque choca con [D-018](#d-018).
  - **Arte:** primero un color liso y después los tiles (cuando Arturo los tenga).
  - **El Mímico:** en modo cofre es de madera y se comporta como tal (flota, se moja, arde); **cuando imita a otro enemigo, toma sus características**.
  - **Enemigos y material:** usan el **mismo contacto** que el jugador, con un perfil por especie: un material puede **perjudicar más** a una, ser **inmune** para otras o curarla (las brujas son débiles al agua; un ser de fuego se apaga con agua; uno de hielo se derrite con fuego; los vampiros temen a la luz; ejemplos en [I-41](ideas.md#i-41)).
  - **Choques:** los enemigos chocan con el mundo y **no entre sí**, salvo que la especie diga otra cosa.
  - **Saltar y trepar** son capacidades **distintas** y una especie tiene la que le corresponde, las dos o ninguna: Naranjoso no tiene manos pero sí pies, así que **salta y no trepa**; el que no salta puede trepar. Saltar no se descarta. Cuándo se programa se decide con el plan de IA y el arte.
- Alternativas descartadas: celdas de madera; madera que siempre flota o siempre se hunde; el Mímico sin material propio; que los enemigos choquen entre sí; que todos trepen el mismo escalón.
- Motivo: la madera objeto es lo que ya estaba firme y lo que necesita la escalera; la tabla única evita números distintos para la misma madera; un solo contacto con perfiles por especie sirve a todo el bestiario.
- Quedan abiertas [Q-163](open-questions.md#q-163), [Q-170](open-questions.md#q-170), [Q-171](open-questions.md#q-171), [Q-174](open-questions.md#q-174) y [Q-175](open-questions.md#q-175); [Q-168](open-questions.md#q-168) queda en investigación.
- Confirma: Arturo (2026-12-20). Falta que lo confirme Horacio.
- Documentos: [materials-matrix](../03-systems/materials-matrix.md), [body-material-interaction](../03-systems/body-material-interaction.md), [bestiario](../01-narrative/bestiary.md).

<a id="d-176"></a>
## D-176 — La madera mojada se seca con reglas realistas; el idle con vida de Naranjoso; rodar contra arena y fuego
- Fecha: 2026-12-20
- Responde: [Q-163](open-questions.md#q-163), [Q-171](open-questions.md#q-171), [Q-174](open-questions.md#q-174) y [Q-175](open-questions.md#q-175).
- Decisión:
  - **Madera mojada:** se **oscurece** y **mojada no arde**. Se **seca con reglas realistas**: si le cae algo muy caliente (lava) se seca de golpe al pasar cierta temperatura y empieza a quemarse más rápido; con mucho fuego cerca se seca antes. Que el **ácido la desintegre** y la **lava la queme y la desintegre a medias** se anota como idea ([I-42](ideas.md#i-42)): el ácido es de W3 ([D-093](#d-093)) y la lava no está en el MVP.
  - **Forma por defecto:** el `div` de madera es **hueco** (flota); el tronco macizo (se hunde) entra cuando haga falta ([Q-175](open-questions.md#q-175)).
  - **Idle con vida en B4:** Naranjoso no empieza quieto mirando a un lado: mira alrededor, descansa y cambia de lado. **Oír ruidos y patrullar** quedan para **su propio plan**, para pulirlos bien.
  - **Naranjoso rodando:** contra la **arena sube** en vez de quedar trabado; contra el **Mímico en llamas sigue rodando** (no chocan entre sí, [D-175](#d-175)). **Un ser orgánico se puede incendiar**: Naranjoso podría prenderse fuego (idea abierta, [I-41](ideas.md#i-41)). Hasta qué altura de arena sube rodando se refina en [D-177](#d-177): sube si hay una rampa coherente; si no, la arena lo frena.
- Alternativas descartadas: madera mojada que no cambia de aspecto; secado fijo por tiempo; Naranjoso aturdido contra la arena; que el Mímico en llamas lo frene.
- Motivo: el secado por temperatura hace legible y consistente al fuego, y deja para el plan de IA lo que necesita sonido.
- Quedan abiertas [Q-170](open-questions.md#q-170) (Naranjoso en el agua y en la arena quieto) y [Q-168](open-questions.md#q-168), en investigación.
- Confirma: Arturo (2026-12-20). Falta que lo confirme Horacio.
- Documentos: [body-material-interaction](../03-systems/body-material-interaction.md), [bestiario](../01-narrative/bestiary.md).

<a id="d-177"></a>
## D-177 — Naranjoso en el agua y en la arena
- Fecha: 2026-12-20
- Responde: [Q-170](open-questions.md#q-170), con lo de rodar de [Q-171](open-questions.md#q-171) y [D-176](#d-176).
- Decisión:
  - **Agua:** Naranjoso **flota**; si quiere bajar **nada** y si quiere salir **salta**.
  - **Arena:** si lo cubre, **funciona como el jugador** (mismo contacto, [D-175](#d-175)), con **excepciones por especie**: un gusano cava más rápido, el fantasma la atraviesa, etc.
  - **Aire:** un ser que respira **se asfixia de a poco** enterrado o sumergido y **pierde vida**; no tiene barra de aguante, pero puede tener **oxígeno** si resulta viable (se decide al implementarlo). Naranjoso es orgánico y respira.
  - **Salir:** **salta para salir** o **se sacude y sale solo** para seguir caminando o rodando por encima.
  - **Rodando contra la arena:** si viene **muy rápido y no hay una rampa coherente**, la arena lo **para**, se **entierra un poco** y **sale** para seguir. Si **hay una rampa**, **sube rodando**. Qué cuenta como rampa coherente (ángulo y altura) queda provisorio: la misma pendiente que sube el jugador caminando.
- Alternativas descartadas: que Naranjoso atraviese todo el material (como hoy); asfixia instantánea; que nunca se entierre.
- Motivo: un solo contacto para todos, con perfiles por especie ([D-175](#d-175)), y una rodada que se frena donde el jugador entiende por qué.
- Confirma: Arturo (2026-12-20). Falta que lo confirme Horacio.
- Documentos: [body-material-interaction](../03-systems/body-material-interaction.md), [bestiario](../01-narrative/bestiary.md).

<a id="d-178"></a>
## D-178 — Naranjoso patea, no muerde; y cuatro detalles de su conducta
- Fecha: 2026-12-20
- Responde: prueba de juego de Arturo del sprite de Naranjoso ([D-132](#d-132): lo que ataca Naranjoso; [D-177](#d-177): su conducta con el material).
- Decisión:
  - **Patada, no mordida:** el dibujo elegido («4 - Orange» de *Sprite Pack 6*, CC0) ataca con una patada, así que el ataque de cerca de Naranjoso **es una patada**. Lo que ve el Scanner pasa a `data-behavior="kick"` (antes `"bite"`). El daño no cambia (medio corazón, con el mismo aviso previo). El Mímico sigue mordiendo. El resto del texto de los documentos que dice «muerde» para Naranjoso se corrige al tocarlo; los nombres internos del código (`Mood::Bite`) se renombran en una pasada aparte.
  - **Se rinde ante lo que no puede saltar:** si salta **tres veces seguidas contra el mismo obstáculo** sin avanzar 12 px, decide que no llega: deja de perseguir y, si volvía a casa, se queda donde está y **ese pasa a ser su puesto**.
  - **Nota a quien tiene al lado** (`PROPUESTA`): persiguiendo o buscando, **nota a menos de 100 px** a quien le haya saltado por encima y quedado a su espalda (aunque no lo vea por el cono) y se da vuelta. Es un sentido de cercanía, no ve a través de la sala.
  - **Busca antes de rendirse:** al perder al jugador, **mira para un lado y para el otro** (cada 0,7 s) durante los 3 s que busca, antes de volver a su puesto.
- Alternativas descartadas: que siga saltando hasta lograrlo; que no se entere de lo que pasa a su espalda; que vuelva a casa sin mirar alrededor.
- Motivo: lo pidió Arturo al probarlo; el dibujo y el dato tienen que decir lo mismo (inspeccionar → `kick`), y una criatura que se obstina o que no se da vuelta se ve torpe, no tierna.
- Confirma: Arturo (2026-12-20). Falta que lo confirme Horacio.
- Documentos: [bestiario](../01-narrative/bestiary.md), [health-plan](../06-production/health-plan.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md).


<a id="d-179"></a>
## D-179 — La IA de los enemigos: capacidades como componentes y un contrato `Intent`; el Esqueleto prueba el contrato
- Fecha: 2026-12-20
- Responde: [Q-168](open-questions.md#q-168), [Q-176](open-questions.md#q-176) y [Q-178](open-questions.md#q-178), con el informe [enemy-ai-architecture](../05-technical/enemy-ai-architecture.md). [Q-177](open-questions.md#q-177) (cerebro propio o librería) **queda abierta**.
- Decisión:
  - **Opción B de Q-168:** cada especie **combina u omite** capacidades como componentes (`Senses`, `Locomotion`, `Attacks`, `BodyProfile`) y trae su propio cerebro. Mejorar una capacidad la mejora en todas las que la tengan.
  - **Contrato cerebro → `Intent` → locomoción** (Q-176): el cerebro solo escribe lo que quiere hacer y un sistema compartido lo ejecuta con lo que esa especie puede.
  - **Orden de migración E0 a E5** del informe, un PR por paso sin cambiar el comportamiento (se toma el orden propuesto; se corrige si Arturo dice otro).
  - **Segunda especie, el Esqueleto** (Q-178), en vez del Mímico: usa el sprite «3 - Skeleton» de *Sprite Pack 6* de GrafxKid (CC0, el mismo pack que Naranjoso), que ya trae cuadros para **desarmarse** (`Crumbling_Into_Bone_Pile`), quedar como **pila de huesos** (`Bone_Pile`) y **rearmarse** (`Bone_Pile_Wakeup`), cojear (`Limping_Movement`), saltar y lanzar un hueso (`Bone_Toss`). Que lance huesos **no está decidido**: el [bestiario](../01-narrative/bestiary.md) lo define como «solo daña» y camina; el lanzamiento sería una idea nueva. El Mímico (sin `Locomotion`) se prueba después.
- Alternativas descartadas: un sistema por especie (A de Q-168); datos en un archivo hasta tener tres o cuatro especies parecidas (C); el Mímico como segunda especie.
- Motivo: es lo que pidió Arturo (que se combinen y omitan capacidades), y el Esqueleto, que camina, se desarma y se rearma, prueba el contrato con un caso más rico y con arte ya disponible.
- Confirma: Arturo (2026-12-20). Falta que lo confirme Horacio.
- Documentos: [enemy-ai-architecture](../05-technical/enemy-ai-architecture.md), [bestiario](../01-narrative/bestiary.md).

<a id="d-180"></a>
## D-180 — El Esqueleto lanza un hueso
- Fecha: 2026-12-20
- Responde: la duda sobre qué ataque tiene el Esqueleto ([D-179](#d-179)): el [bestiario](../01-narrative/bestiary.md) decía solo «solo daña» (contacto), sin proyectil.
- Decisión: el Esqueleto **lanza un hueso** a distancia (el sprite «3 - Skeleton» de *Sprite Pack 6* trae `Bone_Toss` y un hueso que gira de 16 px). Es su ataque a distancia, **además** de lo que ya decía el bestiario (se desarma al golpearlo y se rearma). Si **pega también cuerpo a cuerpo** y si puede **lanzar cosas del entorno** queda como idea en [I-48](ideas.md#i-48), sin decidir.
- Alternativas descartadas: solo daño por contacto (lo que decía el bestiario).
- Motivo: lo pidió Arturo; el hueso ya es un buen ataque, tiene arte, y obliga al jugador a usar cobertura (la vista de los enemigos lee presentación, [D-011](decision-log.md#d-011)). Es el primer proyectil enemigo: revisar contra [game-breaking-risks](game-breaking-risks.md) (daño a distancia injusto, sin aviso); el lanzamiento tiene que tener aviso, como la patada de Naranjoso.
- Confirma: Arturo (2026-12-20). Falta que lo confirme Horacio.
- Documentos: [bestiario](../01-narrative/bestiary.md), [enemy-ai-architecture](../05-technical/enemy-ai-architecture.md).

<a id="d-181"></a>
## D-181 — Cada material es su propia unidad: se recoge, se derrama, se fabrica y se rompe
- Fecha: 2026-12-20
- Responde: charla de diseño de Horacio al revisar la reserva de madera (Z2-10) y la idea [I-49](ideas.md#i-49). Resuelve [Q-126](open-questions.md#q-126). Reemplaza en parte a [D-098](#d-098) (lo derramado no volvía al inventario) y a [D-175](#d-175) (el costo con tablones).
- Decisión:
  - **Sin tablón:** el material es su propia unidad. El cofre real de W0 da **3 madera**; el inventario guarda «madera ×3», con el mismo nombre que usa el código (`data-material="wood"`).
  - **Cómo se mide:** los sólidos (madera, piedra) en **unidades**; los líquidos y los granulares en **gotas**. Una gota es una celda de la simulación y el jugador nunca ve el número. Un `div` de 48×48 px son 16×16 = **256 gotas**. Un recipiente lleno lleva **768 gotas, tres `div`**, y se ve de 0 a 100 %; si tiene menos de un tercio, el `div` derrama lo que haya.
  - **Recipientes:** el **frasco** lleva solo líquidos y la **bolsa** solo granulares (arena, ceniza), por ahora: qué más puede llevar la bolsa se revisa al sumar materiales. Cada uno lleva **un material por vez**: para cambiarlo, se vacía. Son **herramientas**: se conservan al morir y su contenido se pierde ([D-026](#d-026)).
  - **Recoger:** el líquido se junta con el frasco **en la mano**, equipado del inventario o agarrado vacío del mundo: junta lo que llega a la altura del frasco y deja de juntar si el nivel queda por debajo. Los granulares se juntan igual con la bolsa. Un líquido no se agarra ni se recoge suelto. Los sólidos caen al suelo como **unidades sueltas** y se recogen con una **tecla propia**, distinta de agarrar. Fuego, humo y vapor no se recogen.
  - **Derramar:** hace falta tener el material. Lo derramado queda en el mundo y **se puede volver a juntar**: ni se pierde ni se crea.
  - **Fabricar:** transforma el material en un objeto. El material se recupera solo **rompiendo** el objeto, y vuelve como máximo lo que costó ([D-103](#d-103)).
  - **Romper:** depende del objeto. Un `div` de madera se rompe con una o dos patadas cargadas; algo grande, como un árbol, pide una herramienta. Cada tipo de objeto suelta una cantidad según su tamaño o su importancia, que el juego no muestra: el jugador la va aprendiendo. Provisorio: `div` de madera, 1 madera; la caja grande de la sala de pruebas, 4; el Mímico vencido a patadas, 2 madera más su premio, si tiene; el bloque débil, 1 unidad de su material ([D-183](#d-183)).
  - **Costos** (provisorios, se revisan por material y por elemento): el `div` sin material es gratis ([D-139](#d-139)); un `div` de madera o de piedra cuesta **3 de Energy y 1 unidad**; uno de agua, arena o ceniza, **3 de Energy y 256 gotas**.
  - **Construir no tiene límite** mientras haya recursos ([D-098](#d-098), [D-100](#d-100)): lo que frena es que haga falta más de uno.
  - **La reserva de madera** (el estante junto al andamio, Z2-10) ofrece la madera que falta para la escalera, hasta 3. La cantidad se fija al entrar y no se rellena al gastar.
  - **En la slice** entran recoger, derramar, fabricar y romper con agua, arena, ceniza, madera y piedra. La bolsa está en la pantalla 2.
  - **Reparto:** recoger, equipar y mostrar el nivel del recipiente es de **Horacio**; agarrar, soltar y empujar siguen con **Arturo** ([D-015](#d-015)), y la «mano» que comparten es un contrato en `codex_core`. El inventario, las unidades sueltas y la patada cargada son del frente A. El arte de los materiales y del inventario es de Arturo ([D-107](#d-107)).
- Alternativas descartadas: el tablón como unidad aparte de la madera; que el cofre dé Energy en vez de madera ([I-49](ideas.md#i-49)); que lo derramado no se pueda juntar; un solo recipiente para todo.
- Motivo: un nombre por material, igual en el código y en el inventario; la simulación pasa a ser una fuente de recursos, como en Noita; el frasco del cofre tiene uso; la conservación evita las fábricas de material ([R-50](game-breaking-risks.md#r-50)). Que un `div` sean 256 gotas, un byte, queda para un guiño después del lanzamiento.
- Quedan abiertas [Q-179](open-questions.md#q-179) (recoger y equipar) y [Q-180](open-questions.md#q-180) (romper).
- Confirma: Horacio (2026-12-20). El reparto de recoger y equipar lo confirman Horacio y Arturo (2026-12-20).
- Documentos: [player](../03-systems/player.md), [materials-matrix](../03-systems/materials-matrix.md), [world-api](../05-technical/world-api.md), [editor-grammar](../05-technical/editor-grammar.md), [runs-and-death](../03-systems/runs-and-death.md), [resources](../03-systems/resources.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [slice-plan](../06-production/slice-plan.md), [team-plan](../06-production/team-plan.md).

<a id="d-182"></a>
## D-182 — La madera que arde deja humo y ceniza
- Fecha: 2026-12-20
- Responde: charla de diseño de Horacio (2026-12-20). Reemplaza en parte a [D-175](#d-175) («al arder desaparece con humo») y cambia lo resuelto en [Q-164](open-questions.md#q-164). Resuelve en parte [I-16](ideas.md#i-16).
- Decisión:
  - Un objeto de madera que arde se consume en **humo y ceniza**, y **nunca suelta madera**: tampoco el Mímico quemado.
  - La **ceniza** es una celda **granular** de densidad 0,5 (flota en el agua), como dice la [tabla de materiales](../03-systems/materials-matrix.md). Se junta con la bolsa y sirve para fabricar: `<div data-material="ash">` la derrama como la arena ([D-181](#d-181)).
  - La cantidad de ceniza depende del tamaño del objeto, sin mostrarla.
  - Solo los objetos de madera dejan ceniza: un ser orgánico que arde ([D-176](#d-176)) no.
  - Entra en la slice.
- Alternativas descartadas: que la madera quemada desaparezca sin dejar nada; que deje madera.
- Motivo: es lo que la tabla de materiales ya decía de la madera, y la ceniza queda disponible para interacciones posteriores.
- Queda abierta [Q-181](open-questions.md#q-181) (cuánta ceniza y para qué más sirve).
- Confirma: Horacio (2026-12-20) y Arturo (2026-12-28, [D-200](#d-200)).
- Documentos: [materials-matrix](../03-systems/materials-matrix.md), [bestiario](../01-narrative/bestiary.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [slice-plan](../06-production/slice-plan.md).

<a id="d-183"></a>
## D-183 — El bloque débil es un objeto, no un material; lo irrompible queda para volver; la piedra se usa en la slice
- Fecha: 2026-12-20
- Responde: charla de diseño de Horacio (2026-12-20), al definir qué suelta cada cosa ([D-181](#d-181)). Reemplaza en parte a [D-175](#d-175) (la tabla `Material` con seis materiales).
- Decisión:
  - El **bloque débil** es un objeto de algún material con poca dureza, no un material. Al romperse suelta su material: uno de piedra suelta piedra. La tabla `Material` queda con cinco: piedra, madera, metal, vidrio y hielo.
  - La **piedra** no se rompe a patadas ni suelta nada.
  - Lo que no se puede romper con lo que el jugador tiene (un bloque de metal en W0, piedra sin herramienta) queda **como marca para volver**, igual que la inscripción ([D-126](#d-126)).
  - **Todo material que entra en la slice se puede usar para fabricar**, sin un fin fijo: el editor acepta `data-material="stone"` (sólido, se hunde) y la escalera se puede armar mezclando, por ejemplo, una piedra y dos maderas.
  - Un `div` de piedra no se recupera en la slice. Si encierra al jugador, el backup de sala y la muerte devuelven la sala ([D-016](#d-016), [D-151](#d-151)).
- Alternativas descartadas: el bloque débil como material propio; que los materiales de la slice solo sirvan para su ruta.
- Motivo: lo que se rompe suelta lo que es; la creatividad del jugador no se limita a la solución prevista.
- Confirma: Horacio (2026-12-20) y Arturo (2026-12-28, [D-200](#d-200)).
- Documentos: [materials-matrix](../03-systems/materials-matrix.md), [editor-grammar](../05-technical/editor-grammar.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [slice-plan](../06-production/slice-plan.md).

<a id="d-184"></a>
## D-184 — Recoger con G, equipar desde el inventario del Codex, el recipiente junta solo
- Fecha: 2026-12-20
- Responde: [Q-179](open-questions.md#q-179). Ajusta [D-155](#d-155) (el Codex suma una pestaña) y el inventario de [D-181](#d-181) (deja de ser un panel propio). La altura de juntar y el nivel del recipiente los ajusta [D-194](#d-194). Los granulares dejan de juntarse sin tecla: los junta la bolsa solo con `Z` mantenida ([D-195](#d-195)).
- Decisión:
  - **Recoger unidades sueltas:** `G` en teclado. En joystick, `X`/▢, el mismo botón que agarrar: recoge si lo más cercano al alcance es una unidad suelta; si no, agarra.
  - **El inventario vive en el Codex:** el Codex tiene dos pestañas, *Entradas* e *Inventario*. `C` abre en *Entradas*; `I` abre directo en *Inventario*. Con el Codex abierto, la tecla de la pestaña actual lo cierra, la de la otra cambia de pestaña, y `←`/`→` también cambian; `Esc` cierra. Los ítems se recorren con `↑`/`↓`: primero el recipiente en la mano, después las unidades y los recipientes guardados. Sobre el elegido, `Enter` **equipa** el frasco o la bolsa (el que estaba en la mano vuelve al inventario) o guarda el de la mano, y `G` **tira** una unidad o el recipiente entero. Con algo agarrado, `Enter` no equipa. El Codex pausa el mundo, así que equipar no cuesta tiempo.
  - **Tirar** (desde el inventario) deja una unidad suelta en el suelo, que se recoge con `G`. El frasco o la bolsa caen al mundo con lo que tienen adentro y se agarran con `E`. Es otra acción que **soltar** (`E`), que suelta lo agarrado y deja la mano vacía ([D-185](#d-185)).
  - **Juntar gotas:** con el recipiente en la mano, junta solo, sin tecla, lo que llega a su altura, hasta llenarse. Para dejar de juntar, se guarda desde el inventario.
  - **Velocidad:** unas 150 gotas por segundo; un frasco lleno (768 gotas) tarda unos 5 s. Provisorio, se ajusta en el playtest.
  - **Nivel:** ícono del recipiente con su nivel junto a la barra de Energy.
  - **Reparto:** la vista del inventario, equipar y tirar son de Horacio (B-REC, en `codex_book`); los slots y las cantidades, de Arturo (A-INV). La «mano» se acuerda como contrato en `codex_core`.
- Tensiones: con el frasco equipado junto al estanque se puede vaciar sin buscarlo; caminar sobre arena no llena la bolsa, pero una pila que llegue a la altura de la mano sí.
- Alternativas descartadas: recoger al pasar por encima (se lleva lo que el jugador dejó de escalón); `E` también recoge en teclado (confunde con agarrar si hay las dos cosas cerca); una tecla de ciclo o atajos para equipar; juntar manteniendo una tecla; juntar al instante.
- Motivo: cada acción tiene una tecla clara en teclado; el inventario y el Codex comparten la pausa y la navegación; juntar sin tecla mantiene el recipiente simple de usar.
- Confirman: Horacio y Arturo (2026-12-20).
- Documentos: [player](../03-systems/player.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [slice-plan](../06-production/slice-plan.md), [codex](../02-pedagogy/codex.md), [hand-contract](../05-technical/hand-contract.md).

<a id="d-185"></a>
## D-185 — El contrato de la mano, con Tirar aparte de soltar
- Fecha: 2026-12-20
- Responde: [Q-182](open-questions.md#q-182). Ajusta [D-184](#d-184) (Soltar del inventario pasa a llamarse Tirar).
- Decisión:
  - Se adopta el **[contrato de la mano](../05-technical/hand-contract.md)**: el módulo `hand` en `codex_core` con `Hand`, `Container`, `LooseUnit` e `Inventory`, y los mensajes `CollectMaterial`, `MaterialCollected` y `DropInWorld`. El código pide y el mundo responde, como con `SpawnMaterial` ([D-004](#d-004)).
  - **Dos acciones con nombres distintos:** **Tirar**, desde el inventario, deja la unidad o el recipiente en el mundo y emite `DropInWorld`. **Soltar**, con `E`, suelta lo agarrado y solo deja la mano en `Hand::Empty`, sin `DropInWorld`.
  - **Firmas estables:** `add_unit`, `take_unit`, `store_container` y `take_container` de `Inventory` no cambian; A-INV resuelve los slots por categoría por dentro.
  - **`DropInWorld` no supone que lo emita el jugador:** lo usan Tirar, romper (A-DROP) y, más adelante, los enemigos ([I-48](ideas.md#i-48)).
  - **La parte del mundo del cambio común** (`Grid::take_in` y los sistemas que atienden `CollectMaterial` y `DropInWorld`, en versión mínima) la escribe Horacio y la revisa Arturo; Arturo la extiende con A-DROP.
  - **Al morir**, vaciar el contenido del recipiente en la mano y en el inventario ([D-026](#d-026)) lo hace Arturo en `respawn`, fuera del cambio común.
  - **Deuda:** un recipiente puede estar en `Hand::Equipped(Container)` o en `Hand::Grabbed(Entity)` con un `Container`, y los dos juntan igual. Sirve para la slice; después se unifica para no duplicar la lógica de juntar.
- Alternativas descartadas: un mismo nombre para las dos acciones de soltar (se confunden en pantalla).
- Motivo: cada frente sabe qué escribe y qué lee; los nombres en pantalla no se pisan.
- Confirman: Horacio y Arturo (2026-12-20), con los ajustes de esta decisión.
- Documentos: [hand-contract](../05-technical/hand-contract.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [slice-plan](../06-production/slice-plan.md), [codex](../02-pedagogy/codex.md).

<a id="d-186"></a>
## D-186 — El Esqueleto se desarma al pisarlo y renace si pasa un rato sin que lo pisen; de momento, solo para probar
- Fecha: 2026-12-20
- Responde: el rol del Esqueleto en la rebanada y cómo se lo desarma ([Q-183](open-questions.md#q-183), [Q-184](open-questions.md#q-184)). Continúa [D-179](#d-179) y [D-180](#d-180).
- Decisión:
  - **Rol:** de momento el Esqueleto es **solo para probar** (la tecla `F8` lo pone delante del jugador). Dónde vive en la sala y qué papel tiene se decide **al armar el nivel**.
  - **Cómo se desarma, por ahora:** **pisándolo**. Caerle encima lo deshace en una pila de huesos, y **pisar la pila (o quedarse sobre ella) la mantiene desarmada**; si pasa un rato sin que la pisen, **renace** y vuelve a seguirte. Los otros métodos (los ya planeados: patada cargada, fuego, llevarse el cráneo) se agregan después.
  - **Detalles que propuse y Arturo aceptó (provisorios):** el pisotón **no lastima** al jugador y lo hace **rebotar un poco** (un 55 % de un salto); **chocarlo de costado o pegarle sin caer encima sí lastima**; la pila es inofensiva y no bloquea el paso; renace a los **4 s** sin pisarla; sigue desarmándose con cualquier daño.
- Alternativas descartadas: que no se pueda desarmar hasta tener la patada cargada (deja la mecánica sin probar); que el pisotón dañe al Esqueleto en cuartos de corazón (no es lo que enseña el bestiario: se desarma y se rearma).
- Motivo: el jugador todavía no tiene un ataque; pisar es el primero que cabe en lo que ya existe (caer y chocar cajas). Se parece al «aplastado» del dibujo de Naranjoso ([I-50](ideas.md#i-50)).
- Riesgos revisados contra [game-breaking-risks](game-breaking-risks.md): quedarse sobre la pila para anularlo es inofensivo (no hay premio); la pila no es sólida, así que no corta rutas; el rebote (unos 41 px) es mucho menor que un salto (unos 136), así que no sirve para saltar plataformas.
- Confirma: Arturo (2026-12-20). Falta que lo confirme Horacio.
- Documentos: [enemy-ai-architecture](../05-technical/enemy-ai-architecture.md), [bestiario](../01-narrative/bestiary.md).

<a id="d-187"></a>
## D-187 — Al morir, lo tirado al mundo: las unidades se van, los recipientes vuelven vacíos
- Fecha: 2026-12-20
- Responde: revisión de Arturo del PR #81, que pidió marcar con `RoomObject` lo que deja `DropInWorld`. Precisa la regla de muerte de [D-185](#d-185).
- Decisión:
  - Una **unidad tirada** (madera, piedra) lleva `RoomObject` y se va con la sala al morir: los materiales se pierden al morir.
  - Un **frasco o una bolsa tirados** no llevan `RoomObject`: al morir, `respawn` los devuelve **vacíos al inventario**. Son herramientas y se conservan ([D-181](#d-181), [D-026](#d-026)).
  - Devolver los recipientes y vaciar el de la mano y los del inventario lo hace `respawn` (hecho, [PR #84](https://github.com/ArturoGabrielRamirez/the-codex/pull/84)).
- Alternativas descartadas: `RoomObject` para todo lo tirado (el jugador perdería el frasco para siempre, contra D-181); dejar el recipiente tirado donde estaba (hay que volver a buscarlo).
- Motivo: la muerte se lleva lo que el jugador juntó, no sus herramientas.
- Confirman: Horacio y Arturo (2026-12-20).
- Documentos: [hand-contract](../05-technical/hand-contract.md).

<a id="d-188"></a>
## D-188 — El Esqueleto no lastima al tocarlo, el hueso sale a mitad de la animación y los enemigos cavan a saltitos
- Fecha: 2026-12-20
- Responde: la prueba a mano del Esqueleto con `F8`. Ajusta [D-186](#d-186) (el pisotón) y [D-180](#d-180) (el hueso); el bestiario decía «solo daña» por contacto.
- Decisión (Arturo, tras probarlo):
  - **Tocarlo no lastima**, ni de costado ni pisándolo: su ataque es el **hueso**, como los de Naranjoso son los suyos. Para que no quede indefenso de cerca, el hueso se puede lanzar desde 30 px (con el aviso de 0,6 s). Un golpe cuerpo a cuerpo con su animación (un manotazo) queda como idea ([I-48](ideas.md#i-48)); el pack no trae dibujo para eso.
  - **El hueso sale de la mano a mitad de la animación** del lanzamiento (el cuadro 3 de 5, con el brazo en pleno movimiento), no al terminar. Sale de adelante del cuerpo, a la altura de la mano.
  - **Desarmado, no se mueve:** hecho pila de huesos (o rearmándose) **no camina, no salta ni cava**; si la arena lo cubre, se queda donde está hasta renacer. Recién entonces puede moverse.
  - **Los enemigos cavan a saltitos**, no con una subida continua: Naranjoso y el Esqueleto armado, enterrados, dan un impulso hacia arriba cada medio segundo (unos 20 px), como el toque de salto del jugador ([D-177](#d-177)). Antes subían parejo y rápido, como si se trasladaran.
  - **La arena y las paredes frenan el hueso**, como a la caja del medio. Un hueso lanzado en arco pasa por encima de un obstáculo bajo y se frena contra uno alto (cobertura). **El agua lo hace ir lento y decaer pesado hacia el piso** (pierde velocidad lateral sin desviarse y cae más rápido que en el aire, también al entrar desde afuera; así, un Esqueleto con la mano en el agua no lo tira «de golpe» a sus pies): bajo el agua el jugador queda cubierto, pero se le acaba el aire ([D-152](#d-152)).
  - **Pisotón:** cuenta con un margen de 4 px, para que el contacto cercano no se confunda con un golpe.
- Alternativas descartadas: un manotazo con animación propia (no hay dibujo; queda como idea); que la pila se desentierre sola (contradice que esté desarmada).
- Motivo: tocarlo lastimando no se leía como un ataque, y Naranjoso no lo hace; un hueso que sale tarde no se esquiva con lo que se ve; subir parejo por la arena parecía un traslado y no un esfuerzo.
- Confirma: Arturo (2026-12-20). Falta que lo confirme Horacio.
- Documentos: [enemy-ai-architecture](../05-technical/enemy-ai-architecture.md), [bestiario](../01-narrative/bestiary.md).

<a id="d-189"></a>
## D-189 — Patada, empujar y agarrar: alcance del primer paso (A-KICK + A-PUSH) y Naranjoso se puede eliminar a patadas
- Fecha: 2026-12-20
- Responde: el plan de preguntas de A-KICK y A-PUSH. Ajusta [D-015](#d-015) (verbos físicos y patadita), [D-181](#d-181) (patada cargada), [D-186](#d-186) (el Esqueleto se desarma) y resuelve [Q-184](open-questions.md#q-184).
- Decisión (Arturo):
  - **Alcance del primer paso:** la **patada** (simple y cargada) contra enemigos y **empujar** objetos sueltos. **Romper** objetos queda para A-DROP, que viene después.
  - **La patada desarma al Esqueleto**, por ser el enemigo más débil: por lógica queda una pila de huesos. Una **patada cargada sobre la pila** podría hacer rodar la cabeza fuera de ella, y entonces el Esqueleto tendría que ir a buscarla o desaparecería ([Q-188](open-questions.md#q-188)).
  - **Se quita la regla «la patada no mata a Naranjoso»:** ahora **se lo puede eliminar a patadas**. Patearlo mientras **rueda** le hace daño y lo **desvía**, y sigue rodando. `PROPUESTA`: Naranjoso solo le hace daño a otro enemigo con **el rebote de una patada del jugador**, no por su cuenta. Qué pasa con la viñeta y con el tono («era bueno», [D-132](#d-132)) queda en [Q-190](open-questions.md#q-190).
  - **La patada cargada empuja más** que la simple.
  - **Costo de la patada cargada:** no se decide (¿Energy o aguante?). Análisis en [Q-187](open-questions.md#q-187). Mientras tanto, en el prototipo no gasta recurso: limita el tiempo de carga y la espera.
  - **Empujar:** lo liviano se empuja fácil, lo pesado cuesta más y algunas cosas no se mueven, según tamaño y peso ([Q-189](open-questions.md#q-189) fija los números). **Sí se empuja sobre la arena** (más lento) y **en el agua flota**, como el `div` de madera.
  - **Agarrar (`E`):** botones, **una sola caja a la vez**, invocables de tamaño lógico y herramientas. Lo grande se empuja, o se empujan varias cajas **hasta un punto**: con muchas, el peso acumulado cuesta más y llega a ser imposible. Se puede **tirar una caja a un enemigo**.
  - **Lo agarrado** va delante del jugador, **sigue su caída**, y `E` lo suelta (Soltar, [D-185](#d-185)). Caminar y saltar con él es más lento si pesa.
  - **Arrojar lo agarrado: sí, se podrá.** No entra en el primer paso: la física de lo arrojado (giro, rodar, seguir una rampa, como las cajas de Noita) necesita planearse y analizarse antes ([I-51](ideas.md#i-51)).
  - **Arte:** se hace con **placeholders** para probar; el listado de lo que falta dibujar está en [art-pending](../00-overview/art-pending.md).
  - **Prueba:** una tecla de debug que pone frente al jugador un objeto liviano, uno pesado y un frasco para empujar y agarrar.
- Alternativas descartadas: dejar la patada solo contra enemigos (no se prueba el empuje, que es lo que destraba A-DROP); que Naranjoso siga sin poder morir a patadas (le saca gracia a patearlo cuando viene rodando); incluir arrojar en el primer paso (la física del giro es un tema aparte).
- Riesgos revisados ([game-breaking-risks](game-breaking-risks.md)): **(1)** pilas de cajas que tapan un paso: el jugador siempre tiene salida ([Q-155](open-questions.md#q-155)) y morir reinicia la sala. **(2)** Matar a Naranjoso con una patada quita un obstáculo con poco esfuerzo: tiene 2 corazones y rueda y patea, así que no es gratis. **(3)** Arrojar una caja a un enemigo puede volver trivial un combate: queda para cuando se planee ([I-51](ideas.md#i-51)).
- Motivo: la patada de Naranjoso rodando se siente bien de probar, y el empuje y el agarrar son lo que falta para A-DROP y para el santuario.
- Confirma: Arturo (2026-12-20). `Hand::Grabbed` ya está en el contrato de Horacio ([D-185](#d-185)); no cambia.
- Documentos: [player](../03-systems/player.md), [bestiario](../01-narrative/bestiary.md), [health-plan](../06-production/health-plan.md), [slice-plan](../06-production/slice-plan.md).

<a id="d-190"></a>
## D-190 — La cabeza del Esqueleto rueda y, si no se recoge a tiempo, se pierde en humo violeta; pesos de prueba
- Fecha: 2026-12-20
- Responde: [Q-188](open-questions.md#q-188) y [Q-189](open-questions.md#q-189). Completa [D-189](#d-189).
- Decisión (Arturo):
  - **La cabeza rueda fuera de la pila** al patear la pila con una patada cargada, y el Esqueleto sin cabeza **va a buscarla**. Si la recupera, se rearma. Si pasa un tiempo sin que se la recoja, la cabeza **pierde el «hechizo» y se pierde en un humo violeta oscuro**: el Esqueleto queda eliminado. `PROPUESTA`: unos 15 s, a ajustar al probar. Quién cuenta como «recogerla» (el Esqueleto, y si el jugador también puede llevársela, [Q-185](open-questions.md#q-185)) queda a confirmar.
  - **Pesos y umbrales de empujar y agarrar: valores de prueba** (la `mass` de la [matriz de materiales](../03-systems/materials-matrix.md)); los números finales se ajustan al probar. Cierra la parte de diseño de Q-189; lo que falta es de afinación.
- Alternativas descartadas: que la cabeza desaparezca sin más (no da reacción al jugador); que el Esqueleto sin cabeza se quede quieto.
- Motivo: es la interacción que usa el rodar y le da una respuesta al jugador, y el humo violeta se lee como «dejó de estar animado».
- Confirma: Arturo (2026-12-20).
- Documentos: [art-pending](../00-overview/art-pending.md) (cabeza sola y humo violeta), [bestiario](../01-narrative/bestiary.md).

<a id="d-191"></a>
## D-191 — El mundo digital es la web caída; las criaturas son datos e IAs cautivas de NULL, y vencerlas las libera
- Fecha: 2026-12-20
- Responde: [Q-190](open-questions.md#q-190) (la parte de historia). Aclara el origen que el [story](../01-narrative/story.md) no decía; no cambia [D-051](#d-051), [D-053](#d-053) ni [D-120](#d-120).
- Decisión (Arturo; es el origen que tenía la historia y no estaba escrito):
  - **El mundo digital es la web.** Se cayó **toda internet** (el apagón: las computadoras del mundo real quedaron muertas). **El protagonista entra a la web** por la pantalla que NAVI enciende, y NAVI le pide ayuda.
  - **Las criaturas son datos e IAs que NULL tiene prisioneras.** NULL, al separarse de NAVI, **perdió la creatividad**; por eso recurre al folclore de internet y de los humanos (fantasía, terror) para darles forma: de ahí el bestiario.
  - **No mueren: se liberan.** Vencerlas las **libera**: dejan de ser prisioneras de NULL y **vuelven a la web** (a la nube, en _standby_). Cada una que se libera hace que **la web se vaya recuperando** y soltando de NULL, en línea con las señales del exterior de [D-120](#d-120).
  - **Los jefes también son IAs**, y vencerlos obedece a lo mismo.
  - Es el **marco**: no cambia cómo se vence cada criatura ([bestiario](../01-narrative/bestiary.md), «cómo se vence») ni que la sala se reinicie al morir. Vale para todas, también las que se eliminan a patadas ([D-189](#d-189)).
  - Lo de **invocar a una criatura liberada** desde el Hacker Mode ([I-52](ideas.md#i-52)) y los **dos finales** ([I-53](ideas.md#i-53)) siguen siendo ideas.
- Alternativas descartadas: que las criaturas mueran de verdad (choca con que sean datos); dejar la historia sin explicar por qué hay monstruos de fantasía.
- Motivo: cubre muchos huecos con una sola idea: por qué hay criaturas de folclore, qué pasa cuando se las vence, por qué la sala las trae de vuelta y por qué la red se recupera mundo a mundo.
- Confirma: Arturo (2026-12-20), dueño de la historia ([D-107](#d-107)). Falta que lo vea Horacio.
- Documentos: [story](../01-narrative/story.md), [bestiario](../01-narrative/bestiary.md), [null](../01-narrative/null.md).

<a id="d-192"></a>
## D-192 — La patada cargada gasta aguante, no Energy
- Fecha: 2026-12-20
- Responde: [Q-187](open-questions.md#q-187). **Reemplaza** el uso **E2** (patada cargada) de [D-032](#d-032) y lo de «patada cargada 1» de la slice.
- Decisión (Arturo): **la patada simple es gratis y la cargada gasta aguante** (la barra física de [I-40](ideas.md#i-40)); la **Energy** queda para el código y el Hacker Mode. Por ser algo físico, depende del aguante, y el aguante se podrá recuperar también con **consumibles**.
  - **Mientras no exista el aguante**, la patada cargada **no gasta ningún recurso** en el prototipo: la limitan el tiempo de carga y la espera.
  - El diseño del aguante (qué más lo gasta, cómo se recupera, cómo se ve, qué pasa en cero) queda en [Q-191](open-questions.md#q-191).
- Alternativas descartadas: que la patada gaste Energy (le quita a lo que sirve para hackear, y la Energy es privada de `codex_hack`, el frente de Horacio); sin costo (la cargada no pesaría).
- Motivo: es física, no código; deja la Energy (base 10, solo se recarga en el santuario o con bayas, [D-164](#d-164)) para lo que enseña.
- Confirma: Arturo (2026-12-20). Falta que lo vea Horacio, porque quita un uso de la Energy.
- Documentos: [resources](../03-systems/resources.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [player](../03-systems/player.md).

<a id="d-193"></a>
## D-193 — El Hada: enemiga voladora a distancia, con debilidades del folclore
- Fecha: 2026-12-21
- Responde: [Q-192](open-questions.md#q-192), [Q-194](open-questions.md#q-194) a [Q-198](open-questions.md#q-198). [Q-193](open-questions.md#q-193) queda **parcial**: se discute en un brainstorm propio ([I-55](ideas.md#i-55)).
- Decisión (Arturo):
  - **Es una enemiga**, no una guía: un hada que acompaña se parecería demasiado a la Navi de Zelda (regla de arquetipo genérico del [bestiario](../01-narrative/bestiary.md)); además ya tenemos a NAVI.
  - **Vuela** y **no entra en la arena ni en el agua**. Su ataque es el de [Q-195](open-questions.md#q-195): proyectil lento de ¼ de corazón, con aviso (la carga); la arena lo frena y el agua lo apaga. Tocarla no lastima ([D-188](#d-188)).
  - **Se cansa:** dispara **dos o tres veces** y después **baja a retomar fuerzas** y puede volver a atacar.
  - **Historia:** una hada que engaña con luces, dato cautivo de NULL como las demás ([D-191](#d-191)).
  - **Sin muerte dibujada:** el pack no trae una hoja de muerte para el Hada (9 hojas: vuelo parado y avanzando, carga, disparo, proyectil normal y cargado, estela de chispas, golpe de 1 cuadro y parada en el suelo).
  - **Debilidades:** Arturo pasó las del folclore europeo (hierro frío, campanas, sal, agua corriente, hierbas, ropa al revés, decir su verdadero nombre, no darle las gracias). **Regla:** se usan las que **ya existen en el mundo** y el resto se **obvia**. Hoy existe solo el **agua** (ya no la cruza). Quedan guardadas, sin decidir: la **sal** (un grano nuevo, un círculo de sal que no puede cruzar), el **hierro** (un objeto o material metálico, hoy no hay) y el **verdadero nombre** (un atributo legible con el inspector, encaja con [D-004](#d-004)).
- `PROPUESTA` (sin confirmar):
  - **Entra después de la slice**, primero con una tecla de depuración (como el Esqueleto).
  - **Mantiene distancia** y dispara; si te acercás, se aleja. Cuando se cansa **se teletransporta** a descansar y, ya recuperada, vuelve a su puesto o, a veces, a un punto al azar (con semilla fija, y solo puntos válidos: nunca dentro de un sólido ni encima del jugador, [Q-186](open-questions.md#q-186)). Sirve la capacidad de vuelo nueva `fly` y otra de teletransporte en `Locomotion` ([D-179](#d-179)).
  - **Sin muerte propia por ahora:** al eliminarla se **disuelve en su estela de chispas** (`Magic_Sparkle_Trail`, 5 cuadros), que además encaja con que vuelve a la nube ([D-191](#d-191)). Al caer cansada usa su parada en el suelo.
  - Otras mecánicas posibles, sin decidir: la **patada rebota su proyectil** hacia ella; un disparo **cargado** cada tres; su estela de chispas como **rastro que marca por dónde pasó**; el hechizo de **desorientación** del folclore (invertir un instante las flechas, riesgoso para el control: revisar contra [game-breaking-risks](game-breaking-risks.md)).
- **Queda abierto ([Q-193](open-questions.md#q-193)):** qué concepto de código representa y cómo se vence. Se llegó a que **resolver todo con código sería tedioso**: matar monstruos sería con **patada, a veces saltándoles encima y con armas** cuerpo a cuerpo y de proyectiles, y el Hacker Mode serviría más para **hackear el mundo**, combinar elementos y resolver puzzles. Mientras tanto el Hada se vence sin código (patada o pisotón cuando baja cansada). Choca con la columna «Cómo se vence» del bestiario, que liga cada criatura a una solución de código; por eso va a un brainstorm propio y Horacio tiene que verlo.
- **Ajuste de Arturo (2026-12-21, mismo día):**
  - **Disparos:** **dos normales y el tercero cargado**; el cargado es el que **la cansa**.
  - **«Engaña con luces»** es del **folclore** (fuegos fatuos, ilusiones que pierden al viajero), **no** la luz programada por Horacio (`light-btn`, el panel de luz del botón creado). Qué ilusión hace queda sin decidir.
  - **La patada devuelve el proyectil:** le gusta; falta ver por qué hoy no lo hace con el hueso y si debería ([Q-204](open-questions.md#q-204)).
  - **Rastro de chispas:** se reutilizará en lo **eléctrico, lo mágico** y similares (un efecto común).
  - **Desorientación:** a investigar.
  - **Muerte:** Arturo editará su dibujo de **golpe** (`hurt`) para que se **vaya desintegrando**; sirve de golpe y de muerte hasta que se mejore uno aparte. Se disuelve en su estela de chispas, que encaja con que vuelve a la nube ([D-191](#d-191)).
  - **Invocable con la tableta** para ayudar, además de enemiga ([I-52](ideas.md#i-52)).
  - **Hasta que existan las armas y proyectiles del jugador** se la vence con patada o pisotón cuando baja cansada; el reparto entre combatir y hackear va a [Q-199](open-questions.md#q-199) a [Q-203](open-questions.md#q-203).
- Alternativas descartadas: una hada guía o aliada (Navi, [I-52](ideas.md#i-52) sigue aparte); vencerla pausando una animación (el currículo de CSS no tiene animaciones y obligaba a resolver todo con código).
- Motivo: abre la primera criatura voladora y prueba el contrato de capacidades ([D-179](#d-179)) sin tocar los demás cerebros; el folclore da sus debilidades sin inventar reglas.
- Confirma: Arturo (2026-12-21). **Falta que lo vea Horacio**, porque lo del Hacker Mode toca su frente.
- Documentos: [bestiary](../01-narrative/bestiary.md), [art-pending](../00-overview/art-pending.md), [enemy-ai-architecture](../05-technical/enemy-ai-architecture.md).

<a id="d-194"></a>
## D-194 — Volcar con V a media altura, con chorro en curva; el material pagado con la respuesta
- Fecha: 2026-12-21
- Responde: [I-56](ideas.md#i-56). Ajusta [D-184](#d-184) (la altura del recipiente) y [D-181](#d-181) (el tope de gotas del `div` y de volcar). La tecla de volcar, `V`, la reemplaza el click de [D-196](#d-196).
- Decisión (Horacio, en conversación):
  - **Volcar:** mantener `V` vuelca el frasco o la bolsa de la mano. Sale un chorro de unas 150 gotas por segundo, provisorio, como juntar. Es gratis y solo corre con el mundo andando. Mientras vuelca, el recipiente no junta.
  - **Altura:** el recipiente se sostiene a **media altura del cuerpo**, para todo (juntar, volcar y el `div`). No a la altura de los pies.
  - **Inclinación:** mientras vuelca, el recipiente se inclina unos 20° con la boca hacia adelante y abajo. Al soltar `V`, vuelve a quedar derecho.
  - **Chorro con curva:** la grilla no tiene velocidad, así que lo volcado sale como gotas en vuelo, con impulso hacia adelante y arriba, y gravedad de 900 px/s² (la del hueso del Esqueleto). Al tocar algo, cada gota se vuelve una celda en el último lugar libre de su camino, o en el primero libre hacia arriba. Ninguna se pierde.
  - **Tope y pago:** `SpawnMaterial` lleva un tope de gotas. El `div` con material pide hasta 256 (`DIV_DROPS`); volcar pide lo que tiene el recipiente. El mundo responde con `MaterialPoured`, con las gotas que de verdad llenó y el origen del pedido, y el recipiente descuenta solo eso. La Energy y las unidades del `div` se cobran al aplicar.
  - **Re-ingreso:** lo volcado puede volver a entrar al recipiente si se vuelca parado dentro del agua. Está permitido.
  - **Lo que deja:** el `div` con material da el material con forma cuadrada; un líquido se derrama igual que del frasco, y el jugador lo aprende solo. Se mantiene así.
- Alternativas descartadas:
  - Celdas ya puestas sobre una curva fija: se ven como una cortina que nace en el aire.
  - Velocidad en las celdas de `codex_sim`: cambia la simulación entera, fuera de la slice.
- Motivo: volcar es una acción física y el material lo mueve el mundo ([D-004](#d-004)). Usa el mismo tope y la misma respuesta que el `div`, así la conservación queda en un solo lugar.
- Confirma: Horacio (2026-12-21).
- Pruebas: teclas `F10` (bolsa vacía) y `F12` (piedra), porque `F11` es pantalla completa.
- Documentos: [hand-contract](../05-technical/hand-contract.md), [player](../03-systems/player.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [editor-grammar](../05-technical/editor-grammar.md), [slice-plan](../06-production/slice-plan.md).

<a id="d-195"></a>
## D-195 — Los granulares se juntan con la bolsa solo mientras se mantiene Z
- Fecha: 2026-12-21
- Responde: pedido de Horacio al probar la bolsa: estar parado en la arena no la llenaba. Ajusta [D-184](#d-184) (juntar sin tecla), solo para los granulares. La tecla `Z` la reemplaza `E` ([D-196](#d-196)).
- Decisión (Horacio, en conversación):
  - **Granulares:** la bolsa junta arena (y ceniza, cuando exista) **solo mientras se mantiene `Z`**, como `V` para volcar. Sin `Z`, no junta.
  - **Dónde junta:** la bolsa no toma de la caja de la mano. Toma de una **franja bajo los pies**: 6 px de alto, con el ancho del cuerpo y 3 px a cada lado. Así junta la arena en la que estás parado o que tocás, aunque esté más abajo que la mano.
  - **Agua:** el frasco sigue juntando solo, sin tecla, como dice [D-184](#d-184).
- Causa del problema: la caja de la mano está a media altura del cuerpo. La arena que está en el piso, a la altura de los pies, no entra en esa caja, así que parado encima no se junta nada. Por eso la bolsa toma de la franja de los pies.
- Alternativas descartadas:
  - **Juntar siempre que haya arena en la caja (lo de D-184):** el jugador no decide cuándo junta, y la bolsa se llena sin querer al pasar cerca de un montículo.
  - **Pedir `Z` también para el agua:** no se pidió, y el frasco ya funciona sin tecla.
- Tensión que queda: la franja de los pies toma arena de costado que el jugador quizá no esperaba. Se ve en el playtest.
- Confirma: Horacio (2026-12-21).
- Documentos: [hand-contract](../05-technical/hand-contract.md), [player](../03-systems/player.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md).

<a id="d-196"></a>
## D-196 — Volcar con el click izquierdo hacia el cursor; granulares con E
- Fecha: 2026-12-21
- Responde: pedido de Horacio al probar el volcado: que el click apunte el chorro. Reemplaza las teclas `V` ([D-194](#d-194)) y `Z` ([D-195](#d-195)).
- Decisión (Horacio, en conversación):
  - **Volcar:** mantener el **click izquierdo** vuelca el frasco o la bolsa de la mano. El chorro apunta **hacia el cursor** desde la boca del recipiente, con la misma velocidad de antes (la magnitud de `(120, 40)` px/s). La gravedad sigue igual.
  - **Sin cursor:** si el cursor está fuera de la ventana, o encima del recipiente, el chorro sale hacia adelante, como antes.
  - **Granulares:** mantener `E` hace juntar a la bolsa arena de la franja bajo los pies ([D-195](#d-195)). El frasco sigue juntando agua sola.
  - **Herramienta de prueba S1:** el click izquierdo ya no pinta agua y el derecho ya no pinta arena, porque el izquierdo ahora vuelca. Queda el botón del medio, que pone fuego.
- Alternativas descartadas:
  - **Dejar las teclas y sumar el click como alternativa:** dos formas de hacer lo mismo, y el teclado no apunta.
  - **Juntar granulares con el click:** el mismo botón no puede volcar y juntar a la vez.
- Tensiones que quedan:
  - `E` ya abre cosas (botones, revelar, agarrar). Apretarla para juntar, al lado de un botón, también lo activa. Mantenerla no lo vuelve a disparar.
  - Sin mouse no hay apuntado: el joystick vuelca hacia adelante hasta que exista un stick de apuntado ([B-CTRL](../06-production/slice-plan.md)).
- Confirma: Horacio (2026-12-21).
- Documentos: [hand-contract](../05-technical/hand-contract.md), [player](../03-systems/player.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md).

<a id="d-197"></a>
## D-197 — Criaturas: rango, estudio, guardianes con pelea de jefe, y entrar en una criatura
- Fecha: 2026-12-23
- Responde: [Q-199](open-questions.md#q-199), [Q-200](open-questions.md#q-200) y [Q-203](open-questions.md#q-203), **en parte** (falta decidir cada criatura en las fichas del [taller de criaturas](../04-content/creature-workshop.md)). Abre [Q-205](open-questions.md#q-205) a [Q-208](open-questions.md#q-208) e [I-59](ideas.md#i-59).
- Decisión (Arturo), tras recorrer las reglas `G-1` a `G-15` del taller:
  - **Rango.** Las criaturas son **comunes** (viven en las salas, se investigan y se estudian; su papel es combate, mixto o puzzle de sala) o **guardianes** (jefes o IAs que cuidan un paso).
  - **El guardián y su pelea.** Una terminal de la sala controla al guardián. **Resolver su puzzle lo libera de su guardia y desbloquea la pelea.** En ese momento **NULL pasa de la terminal al guardián**, cuyos **ojos toman el color de NULL** (rojo sangre o el color que se elija para representarlo), y empieza una **batalla de jefe, como en un juego normal**. La **liberación total del control de NULL ocurre en la batalla.** Algunas batallas pueden ser **temáticas** ([I-59](ideas.md#i-59)). NULL **potencia y agranda a un monstruo común**: el guardián es una **IA con nombre propio** (no una especie genérica) que toma la forma grande de una especie del bestiario, y hay **varios por mundo, uno por cada camino**.
  - **Si se pierde, el puzzle queda resuelto** y solo se repite la pelea con el jefe. Es una **excepción** a la regeneración del tramo y a [D-024](#d-024): las criaturas comunes reaparecen, el puzzle del guardián no ([runs-and-death](../03-systems/runs-and-death.md)). Dónde reaparece y qué más se conserva: [Q-208](open-questions.md#q-208).
  - **G-1.** La atadura es **visible sobre la criatura y también una terminal en la sala** (mezcla de las dos); al entrar NULL, la atadura pasa de la terminal al jefe y el **color de ojos de NULL** marca a quien controla.
  - **G-2.** La **patada aparta** al guardián: si lo empuja hacia atrás, **vuelve a su puesto**, o **ataca** al jugador y **vuelve a su puesto**; no lo daña ni lo libera: lo aparta para que no moleste hasta resolver el puzzle.
  - **G-4.** Confirmada la **excepción**: al perder, el **puzzle del guardián queda resuelto** y solo se repite la pelea; las criaturas comunes reaparecen como siempre ([D-024](#d-024)).
  - **G-3.** **Pistas en dos niveles**: el Scanner siempre y **NAVI después de más intentos** (no tan pocos), con consejos modulares: ayuda para quien no sabe programar, **tips de desarrollo web** de la materia y **curiosidades**. **No se fija hasta hacer un análisis previo** ([Q-205](open-questions.md#q-205)).
  - **G-5.** **Se permiten compuertas «prematuras»** que prometen algo para volver más tarde (con el `???` de [D-090](#d-090)).
  - **G-6.** **La primera liberación da Energy y un dato del Codex.** El balance de Energy se resuelve cuando se mida lo que necesita el jugador al reiniciar el nivel y si se consigue de otras formas.
  - **G-7.** El trabajo se **divide con Horacio** para no frenar ninguno de los dos frentes: **Horacio** = compuertas, terminales y lógica de código; **Arturo** = cuerpos, arte, animaciones y entradas del bestiario. **Los materiales y objetos se reparten más adelante**, cuando toque.
  - **G-8.** Se estudia **jugando** (cuatro capas: aspecto, conducta, debilidad, atadura) **y con un escaneo largo** que mira a la criatura un rato.
  - **G-9.** Se desbloquea la **especie**: aparecen **otros individuos** y los monstruos de niveles anteriores **siguen apareciendo** (las especies se acumulan). El individuo liberado queda para invocar.
  - **G-11.** El Codex suma una **sección «Bestiario»**, con `???` en lo no estudiado. **G-12.** Cada plantilla de sala declara qué especies admite y el generador usa las desbloqueadas más las del mundo.
  - **G-13.** Se puede **entrar en una criatura invocada** y jugar como ella, como una **segunda forma de jugar** que se desbloquea con sus cuatro capas ([I-58](ideas.md#i-58)). **G-14.** Con **sus** capacidades, por **tiempo limitado**, con el **cuerpo del jugador quieto y vulnerable**; si la criatura cae, se vuelve sin daño y queda en _standby_ un rato. **La moneda no sería Energy**, o no solo, para que gastarla no sea abusivo: se analiza en [Q-206](open-questions.md#q-206).
  - **G-15.** **No se puede ser un jefe**: NULL potencia y agranda a un monstruo común, así que se puede ser la **versión chica de cualquier monstruo común**; si no, liberarlos no tendría sentido. Entrar quizá requiera que **te infecte un virus como NULL** (o algo parecido), solo en casos específicos y controlados, **o no**: [Q-207](open-questions.md#q-207).
- Alternativas descartadas: que resolver el puzzle libere al guardián del todo y abra el paso sin pelea; guardianes que son una especie genérica en grande, sin nombre; poder ser un jefe.
- Motivo: la pelea de jefe es lo que espera quien juega un juego; el puzzle es la llave que la desbloquea. Separar lo que cuida el paso de lo que se estudia en salas deja al jugador aprendiendo en las criaturas comunes y usando eso contra los jefes.
- Confirma: Arturo y Horacio (2026-12-23), leyendo el cuestionario juntos.
- Documentos: [creature-workshop](../04-content/creature-workshop.md), [bestiary](../01-narrative/bestiary.md), [runs-and-death](../03-systems/runs-and-death.md).

<a id="d-198"></a>
## D-198 — NAVI: primer recorte, con globo, tecla para avanzar y comentarios ante los intentos fallidos

- **Presentación modificada por [D-206](#d-206)**; la regla sigue vigente.
- Contexto: NAVI es el frente B como sistema; hay líneas en borrador en la [spec de la slice](../06-production/vertical-slice-spec.md) y hacía falta saber cómo se ven y cuándo salen en la sala de pruebas ([D-159](#d-159)).
- Decisión (Horacio):
  - **El globo.** Abajo de la pantalla (centrado también con el Hacker Mode abierto; el panel va arriba a la derecha, con el mismo aire arriba que al costado, y por encima del globo), con el nombre `_ _ _ _` que pasa a `N _ _ _` al descansar en el santuario. Los textos largos se cortan en páginas de dos renglones. El globo no pasa de página ni se cierra solo, y muestra la tecla con la que se sigue.
  - **Diálogos que frenan.** La bienvenida y la N pausan el mundo, lo oscurecen y solo dejan responder a `Q` hasta cerrarlas. Es para lo que no debe pasar de largo: un momento de historia o algo sin lo cual no se puede seguir. Las demás líneas no pausan.
  - **El retrato.** Dentro del globo, una cara de píxeles incompleta que gana pedazos a medida que NAVI recupera las letras ([D-069](#d-069)). NAVI no flota por la sala.
  - **`Q` avanza y cierra** el globo; con el Hacker Mode abierto es `Ctrl+Q`. `AltGr+Q` sigue escribiendo `@`. En el mando corresponde a `LB`, con los controles reasignables.
  - **Cada línea sale una vez** ([D-128](#d-128)).
  - **Dos grupos.** Los comentarios del momento (salto, Naranjoso, Mímico, primer botón e intentos) solo salen con el globo libre; si no, se descartan sin darse por dichos («Retiro lo dicho» sí puede seguir a «le caíste bien»). El saludo, la N, la compuerta, la inscripción y la pista del `div` esperan en fila.
  - **Intentos con la compuerta.** Marcada la compuerta, cualquier botón equivocado cuenta una vez (los `id` con `light` no). Los tres primeros tienen líneas que se encadenan; después NAVI habla una de cada tres veces, sin repetir la última frase.
  - **NAVI es una pieza propia** (`codex_navi`): el mundo y el Hacker Mode avisan lo que pasa con `codex_core::Happened` y NAVI no depende del mundo.
- Alternativas descartadas: NAVI dentro del Hacker Mode o del Codex; una sola línea para el `id` `gatebtn`; globo sin tecla; globo que pasa y se cierra solo.
- Quedan para después: pistas, Tokens, frases por cada resultado del editor y ayuda automática ([Q-205](open-questions.md#q-205)).
- Confirma: Horacio (2026-12-26).
- Documentos: [diseño](../superpowers/specs/2026-12-26-navi-dialogue-design.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [slice-plan](../06-production/slice-plan.md).

<a id="d-199"></a>
## D-199 — Naranjoso, Esqueleto y Hada: rango, estudio, atajos de código y lo que dan al liberarse
- Fecha: 2026-12-28
- Responde: [Q-199](open-questions.md#q-199) **en parte** (las 3 primeras fichas de 18 del [taller de criaturas](../04-content/creature-workshop.md)), [Q-193](open-questions.md#q-193) (el concepto del Hada) y [Q-209](open-questions.md#q-209) en parte. **No cierra** [Q-120](open-questions.md#q-120), [Q-188](open-questions.md#q-188) ni [Q-201](open-questions.md#q-201). Aplica [D-197](#d-197). Abre [I-61](ideas.md#i-61) a [I-65](ideas.md#i-65).
- **Corrige a [D-132](#d-132) en un punto:** el Naranjoso **patea, no muerde**. El código ya lo marca `data-behavior="kick"`; falta cambiar el bestiario (hecho) y el nombre de las constantes `BITE` (pendiente, cambio chico por PR).
- **Excepción a [D-191](#d-191)** (liberar = _standby_ en la nube): un **Naranjoso calmado puede quedarse en el mundo ayudando**. Por ahora solo él, por ser de cuerpo a cuerpo; en las demás especies se decide caso por caso (quedarse sin ayudar o irse).
- Decisión (Arturo):
  - **Regla general ([I-63](ideas.md#i-63)):** para usar una etiqueta o un atributo hay que **desbloquearlo**, y el desbloqueo queda en el registro. Da la excusa del atajo del Naranjoso.
  - **Naranjoso:** común, combate. Cambiar su `data-behavior` a `friendly` lo calma sin pelear (con el atributo desbloqueado). Calmado no vuelve en la misma partida y eliminado sí; **que el nivel no quede vacío al reiniciar** se resuelve con el generador (a pulir). Capas de estudio: se ganan jugando; el Codex enseña **presentación contra comportamiento**, **por comparación** con un Naranjoso sin contaminar. Liberado, se invoca, o se queda ayudando. Entrar en él es ser su **versión chica** con sus poderes de **defensa** (el giro aparta a todos). Se conectan `roll_stop` y `blink`. Su nivel: un Naranjoso gigante preso y una horda de chicos ([I-61](ideas.md#i-61)).
  - **Esqueleto:** común, combate con giro. El cráneo separado se puede **dañar y romper**; **sin cráneo no dispara** (no ve); el cuerpo va a buscar el suyo u otro; el cráneo puede rodar o dar saltitos hacia su cuerpo. **Lanzar un hueso le cuesta un hueso**, que recoge del suelo; **sin huesos se desarma**; un hueso suelto puede **volver saltando** (todo está encantado). Se mantiene el rearmado al azar de [D-064](#d-064). Atajo opcional con `<ul>` y `<li>` (el cráneo, un `li` con vida o un atributo «encantado»): **a pulir y, si es muy complejo, basta vencerlo**. **Enseña `ul`, `ol` y `li`** (opción C de [Q-209](open-questions.md#q-209): `array` queda para JS). **No se queda ayudando**: se invoca. Entrar en él: huesos de poca potencia y desarmarse para esquivar, con **inmunidad controlada** a la falta de oxígeno (agua) y a los proyectiles; **a resolver:** el agua les quita peso a los huesos. Se conectan los sprites sin usar. La cabeza que rueda sigue en Q-188.
  - **Hada:** común, combate. **Enseña `img` y su texto alternativo (`alt`)**: sus luces son una imagen falsa y su verdadero nombre está en el `alt`. Atajo: a pulir con HTML (el `alt`, o **ayudarla a sacarse el atributo que la corrompe**). Sin sal por ahora ([I-65](ideas.md#i-65)). Su ilusión es un señuelo, quizá también de enemigos o de ella, con un solo original que daña ([I-64](ideas.md#i-64)). Se la estudia **antes de implementar y durante el testeo**. Liberada **se queda en el mundo haciendo lo suyo** (o se va a otro lado) y se invoca. Entrar en ella: volar y disparar con poco aguante; las espinas la afectan si se cansa; sirve para **alturas y lagos de ácido**. Se conectan sus sprites; muere disolviéndose en la estela de chispas.
- Alternativas descartadas: que el Naranjoso muerda; que el Esqueleto enseñe `array` en W1 (queda para JS); que el Hada enseñe solo identificadores; sal desde ya.
- Motivo: cada criatura enseña un concepto distinto, el combate físico sigue siendo el camino principal y el código un atajo con excusa; el Naranjoso, de cuerpo a cuerpo, puede ayudar sin pasar por la nube.
- Confirma: Arturo (2026-12-28). **Horacio (2026-12-28) confirma dos puntos:** que las etiquetas y los atributos se desbloqueen ([I-63](ideas.md#i-63)) y el atajo opcional del Esqueleto con `<ul>` y `<li>`. Cómo se consiguen las primeras etiquetas queda en [Q-210](open-questions.md#q-210). **Falta que vea el resto.**
- Documentos: [creature-workshop](../04-content/creature-workshop.md), [bestiary](../01-narrative/bestiary.md).

<a id="d-200"></a>
## D-200 — Valores provisorios de romper, ceniza y aguante, para destrabar a los dos frentes
- Fecha: 2026-12-28
- Responde: [Q-180](open-questions.md#q-180) (qué rompe qué), [Q-181](open-questions.md#q-181) (ceniza) y [Q-191](open-questions.md#q-191) (aguante), **todas en forma provisoria**: los números son constantes que se ajustan al probar. Confirma [D-182](#d-182) y [D-183](#d-183). Abre [I-66](ideas.md#i-66).
- Decisión (Arturo):
  - **Qué rompe qué** (provisorio): `div` de madera, **2 patadas cargadas**, suelta 1 madera; caja grande de la sala de pruebas, **3 cargadas**, 4 madera; bloque débil, **3 patadas simples**, 1 unidad de su material; el Mímico, como dice [D-181](#d-181); piedra y metal no se rompen ([D-183](#d-183)); el árbol queda fuera de la slice (herramienta, después). **El daño al objeto se acumula y no se repara solo**, y se ve con grietas.
  - **Ceniza:** una celda granular que **se queda en el suelo** y solo se levanta un poco con mucha agresividad (fuego fuerte); en el agua flota, como dice la [matriz](../03-systems/materials-matrix.md). Un objeto de madera que arde **no se vuelve toda ceniza**: **cerca de un 25 % se disuelve en humo** y el resto es ceniza. **A medir** si queda el **50 % o el 75 %** de las gotas del objeto (un `div` son 256). En la slice la ceniza solo se junta, se derrama, flota y sirve para fabricar (absorber, sofocar fuego y mezclas quedan como idea). **A-ASH en dos pasos:** primero la **celda de ceniza** en la simulación (lo que necesita el `div` de ceniza del editor) y después que la madera al arder la deje.
  - **Aguante** (provisorio): barra de 100; la patada cargada cuesta **35**; se recupera sola, **más rápido quieto (30 por segundo) que caminando (10)**, tras medio segundo sin gastar; en cero **la cargada no sale** (queda como simple) y **nunca quita vida a quien la usa** (tampoco enterrado, [Q-155](open-questions.md#q-155)). Se dibuja como **barra fina junto al jugador, solo si no está llena**, y **convive con la del oxígeno** (una arriba y otra abajo, o las dos arriba, según qué se esté gastando). Se guarda como un contrato `Stamina` genérico (gastar y recuperar). Correr, cavar, bracear y consumibles, después.
  - **A probar, sin decidir:** que la **patada simple** también gaste un poco de aguante y que **sin aguante no haga daño**. Contradice a [D-192](#d-192) (la simple es gratis), que sigue en pie hasta probarlo. Riesgo a revisar: que quien se queda sin aguante no pueda defenderse.
  - **La moneda de entrar en una criatura** ([Q-206](open-questions.md#q-206)): se estudia con estas condiciones: dentro de una criatura **no se usa el Codex, ni armas, ni nada fuera de lo suyo**, así que **gastar Energy por poco tiempo sería injusto**, y limitarlo mucho por el aguante también. Una opción: una **recompensa o carga que la criatura consume para seguir sincronizados**.
- Alternativas descartadas: dejar los tres bloqueados hasta cerrar todo el diseño; que la madera quemada se vuelva 100 % ceniza.
- Motivo: cada pieza de código solo necesita un número a ajustar, no el diseño final; los valores salen de [D-181](#d-181), [D-182](#d-182) y [D-192](#d-192) y se corrigen al probar.
- Confirma: Arturo (2026-12-28). **Falta que lo vea Horacio**, porque toca su HUD junto a la Energy y el `div` de ceniza del editor.
- Documentos: [materials-matrix](../03-systems/materials-matrix.md), [player](../03-systems/player.md), [slice-plan](../06-production/slice-plan.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md).

<a id="d-201"></a>
## D-201 — Feedback del código en tres niveles: ícono, frase de NAVI y entrada del Codex

- Contexto: [D-084](#d-084) fija tres niveles de feedback y [D-198](#d-198) dejó para después las frases por cada resultado del editor. Un error tiene que leerse como una pista y no como un bloqueo (V-5), sin regalar la solución ([R-16](game-breaking-risks.md#r-16)).
- Decisión (Horacio):
  - **El ícono.** Una forma propia por resultado, que se distingue sin el color: tilde (`Applied`), círculo vacío (`NoEffect`), `!` (`SyntaxError`), candado (`Denied`) y cruz (`Unsupported`). Aparece 1 segundo sobre lo creado o sobre el botón pulsado, y acompaña al texto del resultado en el panel del Hacker Mode.
  - **NAVI habla dos veces por clase de fallo:** la primera vez y al tercer fallo seguido de la misma clase, con una ayuda más. Es gratis. La frase espera su turno si el globo está ocupado, y se descarta si el problema ya se resolvió.
  - **Las cuentas.** Escribir código y pulsar botones se cuentan aparte. Crear algo corta la cuenta de escritura; que un mecanismo responda corta la de botones. Cada botón cuenta una vez. Con la compuerta marcada y cerrada, los botones equivocados usan solo las líneas de [D-198](#d-198), salvo los `id` con `light`, que usan las frases generales. Los comandos no cuentan.
  - **El Codex.** Una entrada por cada fallo, en el grupo MUNDO, que se desbloquea al chocar con él.
  - **Un aviso común.** El editor avisa el resultado de cada línea con `codex_core::Happened`, y cada parte reacciona por su cuenta.
- Alternativas descartadas: que NAVI mire el último resultado del panel (se borra al cerrarlo y no guarda cuántos fallos hubo); un módulo central de feedback (duplica las reglas de NAVI).
- Quedan para después: el sonido ([Q-146](open-questions.md#q-146)) y el sistema de pistas ([Q-205](open-questions.md#q-205)).
- Confirma: Horacio (2026-12-28).
- Documentos: [diseño](../superpowers/specs/2026-12-28-code-feedback-design.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md), [slice-plan](../06-production/slice-plan.md), [codex](../02-pedagogy/codex.md).

<a id="d-202"></a>

## D-202 — La ceniza se comporta con los cuerpos como la arena
- Fecha: 2026-12-28
- Responde: K-06 (el jugador atravesaba la ceniza y la bolsa no la juntaba del piso), visto al probar el `div` de ceniza. Completa a [D-182](#d-182) y [D-200](#d-200).
- Decisión (Horacio): la ceniza **sostiene, entierra y ahoga igual que la arena**, y la bolsa la junta de lo que toca los pies ([D-195](#d-195)). La **bolsa vacía toma el material que más toque** (empatados, la arena); la que ya lleva uno sigue con ese ([D-181](#d-181)). Que una bolsa lleve varios queda en [Q-201](open-questions.md#q-201). El contacto vale para el jugador, los enemigos y los objetos; también frena el hueso del Esqueleto ([D-188](#d-188)).
- `PROPUESTA` (la agregó la implementación, sin confirmar):
  - **La ceniza que flota en el agua no sostiene ni tapa.** La arena se hunde y nunca queda arriba del agua; si la capa flotante sostuviera, un `div` de ceniza sería un puente sobre cualquier estanque.
  - **Cubrirse de ceniza no apaga a quien arde**, a diferencia de la arena: que la ceniza sofoque el fuego sigue siendo una idea ([D-200](#d-200)).
- Alternativas descartadas: una ceniza más blanda que la arena, con números propios.
- Confirma: Horacio (2026-12-28). **Falta que lo vea Arturo**, porque el contacto del cuerpo con el material es de su frente.
- Documentos: [materials-matrix](../03-systems/materials-matrix.md), [body-material-interaction](../03-systems/body-material-interaction.md).

<a id="d-203"></a>

## D-203 — El Naranjoso calmado: cómo se ve y que patrulle
- Fecha: 2026-12-31
- Responde: las dos preguntas de la Fase 1 del [plan de criaturas](../06-production/creatures-plan.md#fase-1-naranjoso) (cómo se ve el Naranjoso calmado y si sigue al jugador o patrulla). Aplica [D-199](#d-199). Abre [I-67](ideas.md#i-67), [Q-212](open-questions.md#q-212) y [Q-213](open-questions.md#q-213).
- Decisión (Arturo):
  - **El aspecto es el mismo dibujo con un detalle**, no un arte nuevo. El detalle es el de la **infección de NULL**: **ojos negros con la pupila de rojo error** (bermellón o escarlata), o en **el color propio de NULL**. Es coherente con [D-197](#d-197), donde los ojos de quien NULL ocupa **toman su color**.
  - **El calmado patrulla** (por ahora). Seguir al jugador de cerca ([D-199](#d-199), «queda ayudando») queda **como otra conducta posible de la misma propiedad**, no como la de arranque. La propiedad también tiene que servir para que un Naranjoso **resguarde un lugar** o esté **cautivo** ([I-67](ideas.md#i-67)). Así no se queda quieto en un punto.
- `PROPUESTA` (la agregó quien lo escribe, sin confirmar): que el detalle de NULL lo lleve **el Naranjoso hostil** y que **al calmarlo desaparezca** (ojos normales). Es la lectura más natural, pero la respuesta de Arturo no lo dice: se confirma en [Q-212](open-questions.md#q-212) **antes de dibujar o de cambiar el sprite**.
- Alternativas descartadas: un dibujo nuevo para el calmado (frena el código hasta tener el arte); que el calmado siga siempre al jugador desde el principio.
- Confirma: Arturo (2026-12-31). **Falta que lo vea Horacio**, porque el estado calmado cuelga de su registro de etiquetas (N-4) y del inspector (N-3).
- Documentos: [creatures-plan](../06-production/creatures-plan.md), [bestiary](../01-narrative/bestiary.md).

<a id="d-204"></a>

## D-204 — El detalle de NULL lo lleva el Naranjoso hostil y desaparece al calmarlo
- Fecha: 2026-12-31
- Responde: [Q-212](open-questions.md#q-212) **en parte** (qué Naranjoso lleva el detalle). Confirma la `PROPUESTA` de [D-203](#d-203). Nota para [Q-213](open-questions.md#q-213) e [I-67](ideas.md#i-67).
- Decisión (Arturo): **el Naranjoso hostil lleva la marca de NULL** (ojos negros con la pupila de rojo error) y **al calmarlo desaparece**: vuelve a tener ojos normales. Se lee como una infección que se cura, y el jugador ve el efecto de lo que cambió en el código.
- **Una opción para la sociedad de Naranjosos ([Q-213](open-questions.md#q-213)), sin decidir:** que a los Naranjosos **no se los mate**. Al liberarlos de su atadura a NULL podrían **navegar por la web o la nube y volver**, porque **son datos**: no se destruyen, **quedan**. Es coherente con [D-191](#d-191) (liberar es quedar en _standby_ en la nube), y cambia la pregunta de si vencer a uno es matar a un vecino.
- **Sigue abierto de Q-212:** qué otras conductas tiene la propiedad del calmado (seguir, resguardar, cautivo). Hoy solo se decidió que **patrulla** ([D-203](#d-203)).
- Alternativas descartadas: que el calmado lleve la marca ([Q-212](open-questions.md#q-212), opción B); que solo la lleve el guardián.
- Confirma: Arturo (2026-12-31). **Falta que lo vea Horacio.**
- Documentos: [creatures-plan](../06-production/creatures-plan.md), [bestiary](../01-narrative/bestiary.md).

<a id="d-205"></a>

## D-205 — Las primeras etiquetas se desbloquean al verlas en un objeto ya hecho
- Fecha: 2027-01-01
- Responde: [Q-210](open-questions.md#q-210) (cómo consigue el jugador sus primeras etiquetas si no sabe HTML). Aplica [I-63](ideas.md#i-63) y [D-199](#d-199). Destraba **N-4** (el registro de etiquetas desbloqueadas) del [plan de criaturas](../06-production/creatures-plan.md).
- Decisión (Arturo): opción **B**. Las primeras etiquetas y atributos se desbloquean **al verlas por primera vez en un objeto ya hecho**, **antes de la sala que las pide**. Va acompañado de **una sola frase de NAVI** y de **un primer código para completar** (B-ED2) antes de pedirle al jugador que escriba solo.
- Alternativas descartadas: que `button`, `div` y sus atributos **vengan de entrada** (opción A; no enseña nada y hace innecesario el registro); que **NAVI presente cada etiqueta con un diálogo** (opción C; exige escribir un diálogo por etiqueta y no hay diálogos previstos).
- Queda abierto: **qué etiquetas y atributos** se desbloquean primero y en qué orden, y cómo se desbloquean las del resto de la slice (un cofre, una quest, una criatura estudiada, [I-57](ideas.md#i-57)). Que nadie quede trabado si le falta uno ([G-5](../04-content/creature-workshop.md#parte-0-reglas-comunes), [R-55](game-breaking-risks.md#r-55)).
- Confirma: Arturo (2027-01-01). **Falta que lo vea Horacio**, porque el registro (N-4), el inspector (N-3) y el editor son de su frente.
- Documentos: [slice-plan](../06-production/slice-plan.md), [creatures-plan](../06-production/creatures-plan.md), [vertical-slice-spec](../06-production/vertical-slice-spec.md).

<a id="d-206"></a>

## D-206 — El Hacker Mode se lee junto al objeto y se escribe en una consola bajo el suelo
- Fecha: 2026-12-29
- Responde: el pedido de Horacio de cambiar el estilo visual del Hacker Mode. Modifica la **presentación** de [D-133](#d-133), [D-140](#d-140), [D-171](#d-171) y [D-198](#d-198), no sus reglas.
- Decisión:
  - **La consola.** El código se escribe en una consola fija debajo del suelo, con NAVI a su izquierda.
  - **La tarjeta.** Los datos del objeto elegido van en una tarjeta junto a él; `escucha` y `evento`, en etiquetas unidas al objeto. Los nombres se muestran sin `#`, que es notación de CSS y todavía no se enseña.
  - **La conexión.** La línea entre un mecanismo y su control se dibuja, menta y continua, cuando el control ya se pulsó y el mecanismo respondió: antes, las etiquetas, las líneas y los nombres no dicen si el `id` es el correcto. El HTML del mecanismo sí muestra el botón apenas se crea ([D-140](#d-140)).
  - **La Energy** se lee solo en la barra del HUD.
  - **Objetos hechos de código.** Todo lo visible en pantalla (objetos, enemigos y materiales, cerca o lejos) se dibuja con caracteres; los que tienen HTML, con el suyo, y los materiales, en su color. El jugador, no ([D-086](#d-086)); lo oculto y el fondo, tampoco. Elegir y editar sigue limitado al alcance del Scanner, y los nombres marcan qué está a tiro.
  - **La vista previa.** Una línea que se puede aplicar anticipa qué crea y cuánto cuesta, pero nunca si su `id` es el que espera un mecanismo ([R-16](game-breaking-risks.md#r-16)).
- Se mantienen: el objeto más cercano elegido al abrir ([D-137](#d-137)), lo recién creado elegido ([D-146](#d-146)) y `script: ???` ([D-171](#d-171)).
- Alternativas descartadas: abrir sin nada elegido (la pista promete «Inspeccionar» y habría que apretar otra tecla); convertir en código solo lo que alcanza el Scanner (el resto de la pantalla queda como si el modo no lo viera); nombres con `#`; unir la vista previa con la compuerta (anula el error didáctico de `gatebtn`).
- Se hace en tres etapas: consola y Energy; tarjeta, nombres y conexiones; objetos hechos de código.
- Confirma: Horacio (2026-12-29; que se convierta todo lo visible, 2027-01-01).
- Documentos: [diseño de la etapa 1](../superpowers/specs/2026-12-29-hacker-mode-console-design.md), [plan de la etapa 1](../superpowers/plans/2026-12-29-hacker-mode-console.md), [diseño de la etapa 2](../superpowers/specs/2026-12-29-hacker-mode-card-design.md), [plan de la etapa 2](../superpowers/plans/2026-12-29-hacker-mode-card.md), [diseño de la etapa 3](../superpowers/specs/2026-12-29-hacker-mode-code-design.md), [plan de la etapa 3](../superpowers/plans/2026-12-29-hacker-mode-code.md).
