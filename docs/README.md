# THE CODEX — Documentación de diseño

Fuente de verdad del diseño del juego. Todo lo que el código implemente debe poder rastrearse a un documento de esta carpeta.

## El juego

[THE CODEX](00-overview/vision.md) es una aventura de exploración 2D. El jugador aprende a leer las reglas de un mundo digital y a intervenirlo con código. La campaña está definida en las [20 decisiones de cierre](07-audit/decision-log.md#d-109) (D-109–D-128). Si una propuesta anterior difiere de una decisión posterior, prevalece esta última.

**En construcción:** [dos pantallas](06-production/vertical-slice-spec.md) del final de W0 y el inicio de W1. El código está en `crates/` ([cómo se integra](06-production/team-plan.md#cómo-se-integra)). El [team-plan](06-production/team-plan.md#fases) ordena el trabajo en fases ([D-159](07-audit/decision-log.md#d-159)), el [roadmap](06-production/prototype-roadmap.md) da el criterio para pasar de una a otra y el [plan de la slice](06-production/slice-plan.md) lista cada pieza. Termina en una [prueba con jugadores](06-production/validation-metrics.md). Hasta revisarla, no ampliar sistemas ni iniciar el MVP ([D-128](07-audit/decision-log.md#d-128)). Los tiempos y costos de prueba no son resultados medidos.

**Campaña posterior:** [regiones y hub](01-narrative/world-map.md), [riesgo y santuarios](03-systems/runs-and-death.md), [aprendizaje](02-pedagogy/philosophy.md), [jefes](01-narrative/bosses.md) e [historia](01-narrative/story.md). Las cuestiones de arte, balance y viabilidad técnica siguen en la [auditoría](07-audit/README.md).

## Cómo está organizada

| Carpeta | Contenido | Para qué sirve al programar |
|---|---|---|
| [00-overview](00-overview/) | Visión, pilares, bucle principal, glosario, dirección visual | Vocabulario común y criterios de decisión |
| [01-narrative](01-narrative/) | Premisa, estructura de mundos, NAVI, NULL, jefes, tono | Contenido narrativo, diálogos, progresión |
| [02-pedagogy](02-pedagogy/) | Filosofía, ciclo de quest, currículo HTML/CSS/JS, evaluación, The Codex | Qué se enseña, en qué orden, cómo se verifica |
| [03-systems](03-systems/) | Interacción universal, modelo de entidad, simulación, Hacker Mode, Tokens | Reglas del motor (sistemas de juego) |
| [04-content](04-content/) | Catálogo de quests y quests desarrolladas | Diseño de niveles y misiones |
| [05-technical](05-technical/) | Arquitectura, World API, runtime, editor | Implementación |
| [06-production](06-production/) | Vertical slice, fases y reparto, planes por sistema, problemas conocidos, métricas | Planificación |
| [07-audit](07-audit/) | Contradicciones, riesgos que rompen el juego, huecos, preguntas abiertas, registro de decisiones | Qué falta decidir y por qué se decidió lo que hay |
| [superpowers](superpowers/) | Planes y diseños de cada tarea de código, con fecha | Cómo se armó cada pieza |

## Leyenda de estados

Cada documento (y a veces cada sección) indica su estado:

- **`FIRME`** — principio definido en la fuente o decisión tomada y registrada en el [decision log](07-audit/decision-log.md). No se cambia sin registrar una nueva decisión.
- **`PROPUESTA`** — idea de diseño ya explorada, pero que es semilla de contenido, no cerrada.
- **`PENDIENTE`** — decisión abierta. Debe tener una pregunta asociada en [open-questions](07-audit/open-questions.md) o un hueco en [gaps](07-audit/gaps.md).

## Referencias cruzadas

- **Fuentes**: `[00 §7]` = PDF `00_THE_CODEX_Documento_Maestro.pdf`, sección 7. Los PDFs originales están en `THE_CODEX_Paquete_Documentacion/`.

  | Código | PDF |
  |---|---|
  | `00` | Documento Maestro (volumen general) |
  | `01` | Visión y Narrativa |
  | `02` | Diseño Pedagógico |
  | `03` | Simulación y Hacking |
  | `04` | NAVI, NULL y Tokens |
  | `05` | Arquitectura y MVP |

- **Auditoría**: `C-xx` contradicción · `R-xx` riesgo que rompe el juego · `G-xx` hueco (sistema no definido) · `Q-xx` pregunta abierta · `D-xxx` decisión tomada. Ver [07-audit](07-audit/README.md).

### Nomenclatura de ítems

| Prefijo / Serie | Significado | Dónde se define | Ejemplo |
|---|---|---|---|
| `C-xx` | Contradicción entre fuentes | [contradictions.md](07-audit/contradictions.md) | C-47 |
| `R-xx` | Riesgo que rompe el juego (exploit, softlock, etc.) | [game-breaking-risks.md](07-audit/game-breaking-risks.md) | R-12 |
| `G-xx` | Hueco: sistema o definición que falta | [gaps.md](07-audit/gaps.md) | G-05 |
| `Q-xx` | Pregunta abierta para el diseñador | [open-questions.md](07-audit/open-questions.md) | Q-16 |
| `D-xxx` | Decisión tomada (inmutable; una nueva puede reemplazar a otra) | [decision-log.md](07-audit/decision-log.md) | [D-163](07-audit/decision-log.md#d-163) |
| `I-xx` | Idea guardada sin decidir | [ideas.md](07-audit/ideas.md) | I-35 |
| `K-xx` | Problema conocido (bug visto, no arreglado) | [known-issues.md](06-production/known-issues.md) | K-01 |
| `V-xx` | Pregunta de validación de la slice | [validation-metrics.md](06-production/validation-metrics.md) | V-4 |
| `N-x` | Regla de diseño de niveles | [level-design.md](04-content/level-design.md) | N-3 |
| `RP-x` | Regla global de reaparición | [runs-and-death.md](03-systems/runs-and-death.md) | RP-9 |
| `S0–S3` | Spikes técnicos (pruebas de viabilidad) | [prototype-roadmap.md](06-production/prototype-roadmap.md) | S1 (simulación) |
| `R-S1–R-S4` | Rutas de solución de la pared de la slice ([D-163](07-audit/decision-log.md#d-163)) | [vertical-slice-spec.md](06-production/vertical-slice-spec.md) | R-S2 (fuego) |
| Fases 0–4 | Fases del plan de trabajo de la slice ([D-159](07-audit/decision-log.md#d-159)) | [team-plan.md](06-production/team-plan.md#fases) | Fase 2 (sistemas) |
| `H1–H5` | Pasos del plan de vida del jugador | [health-plan.md](06-production/health-plan.md) | H4 (Naranjoso) |
| `B0–B5` | Pasos del modelo de cuerpos y materiales | [body-material-interaction.md](03-systems/body-material-interaction.md) | B1 (objetos con cuerpo) |
| `E1–E8`, `X1–X8` | Usos de Energy (solos y combinados) | [resources.md](03-systems/resources.md) | E3 (escaneo de área) |
| `T1–T9` | Sumideros de Tokens | [tokens-and-assistance.md](03-systems/tokens-and-assistance.md) | T7 (pistas de secretos) |
| `W0–W4` | Mundos / etapas de aprendizaje | [world-structure.md](01-narrative/world-structure.md) | W1 (HTML) |
| `[00]–[05]` | PDFs originales (fuente, solo lectura) | [docs/README.md (esta tabla)](#referencias-cruzadas) | [03 §7] |

## Convenciones

- Documentos en español; **identificadores técnicos en inglés** (`Renderable`, `setProperty`, `STONE_WALL_042`) tal como irán al código.
- Nombres propios del juego en inglés tal como aparecen en la fuente (`World 1 — HTML: The Structure`, `Missing Button`).
- Un tema = un archivo. Si un archivo pasa de ~300 líneas, dividirlo.
- Los documentos hablan en presente. La historia vive en el [`CHANGELOG`](../CHANGELOG.md), el decision log, la auditoría, [known-issues](06-production/known-issues.md), `superpowers/` y git ([D-162](07-audit/decision-log.md#d-162)).
- Cuando se responde una pregunta `Q-xx`: registrar `D-xxx` en el decision log, actualizar el documento afectado (cambiar estado) y marcar la pregunta como resuelta.

## Índice completo

### 00 — Overview
- [vision.md](00-overview/vision.md) — Visión, fantasía del jugador, pilares, frase de diseño
- [core-loop.md](00-overview/core-loop.md) — Bucle principal de juego
- [art-direction.md](00-overview/art-direction.md) — Dirección visual
- [art-style-guide.md](00-overview/art-style-guide.md) — Guía de estilo de arte (paleta, escala, proceso)
- [art-pending.md](00-overview/art-pending.md) — Arte que falta dibujar, por personaje y objeto
- [glossary.md](00-overview/glossary.md) — Glosario canónico

### 01 — Narrativa
- [premise-and-world.md](01-narrative/premise-and-world.md) — Premisa y estado del mundo
- [story.md](01-narrative/story.md) — Protagonista, el Modelo, NAVI y NULL
- [endings.md](01-narrative/endings.md) — Finales múltiples
- [bestiary.md](01-narrative/bestiary.md) — Bestiario de NULL: miedos humanos hechos código
- [world-structure.md](01-narrative/world-structure.md) — World 0–4 y arcos
- [world-map.md](01-narrative/world-map.md) — Mapa del mundo como sitio web reconstruible
- [navi.md](01-narrative/navi.md) — NAVI
- [null.md](01-narrative/null.md) — NULL
- [bosses.md](01-narrative/bosses.md) — Jefes
- [themes-and-tone.md](01-narrative/themes-and-tone.md) — Temas, tono, experiencia emocional

### 02 — Pedagogía
- [philosophy.md](02-pedagogy/philosophy.md) — Filosofía y escalera de interacción con código
- [quest-cycle.md](02-pedagogy/quest-cycle.md) — Ciclo de quest
- [curriculum-html.md](02-pedagogy/curriculum-html.md)
- [curriculum-css.md](02-pedagogy/curriculum-css.md)
- [curriculum-js.md](02-pedagogy/curriculum-js.md)
- [challenges-and-evaluation.md](02-pedagogy/challenges-and-evaluation.md) — Tipos de desafío, evaluación, mastery
- [codex.md](02-pedagogy/codex.md) — The Codex (memoria de aprendizaje)

### 03 — Sistemas
- [universal-interaction.md](03-systems/universal-interaction.md) — Interacción universal y estados de resultado
- [entity-model.md](03-systems/entity-model.md) — Entidades, propiedades, capacidades, componentes
- [simulation-and-materials.md](03-systems/simulation-and-materials.md) — Simulación física/digital y materiales
- [materials-matrix.md](03-systems/materials-matrix.md) — Tabla de materiales, unidades e interacciones (borrador)
- [css-world-effects.md](03-systems/css-world-effects.md) — Qué puede afectar CSS en el mundo
- [property-permissions.md](03-systems/property-permissions.md) — Qué se puede cambiar por código
- [player.md](03-systems/player.md) — Vida, verbos, patadita, inventario
- [body-material-interaction.md](03-systems/body-material-interaction.md) — Cuerpos y materiales: un solo modelo ([D-156](07-audit/decision-log.md#d-156), [D-157](07-audit/decision-log.md#d-157); pasos B0 a B5)
- [resources.md](03-systems/resources.md) — Tokens, Energy, Electricity, Data y conversiones
- [recovery.md](03-systems/recovery.md) — Restaurar backup y objetos protegidos
- [runs-and-death.md](03-systems/runs-and-death.md) — Estructura roguelite, santuarios y generación
- [viruses.md](03-systems/viruses.md) — Virus físicos y de red
- [hacker-mode.md](03-systems/hacker-mode.md) — Hacker Mode y niveles de acceso
- [tokens-and-assistance.md](03-systems/tokens-and-assistance.md) — Economía de Tokens y asistencia de NAVI

### 04 — Contenido
- [quest-catalog.md](04-content/quest-catalog.md) — Catálogo de quests semilla
- [level-design.md](04-content/level-design.md) — Reglas de diseño de niveles (N-1 a N-3)
- [creature-workshop.md](04-content/creature-workshop.md) — Taller de criaturas: papel y solución de cada una (combate, compuerta, mixto), para decidir entre Arturo y Horacio
- Archivo de rutas: [protocolo de mesa](04-content/quest-catalog.md#archivo-de-rutas-prueba-en-papel), fuera de la slice.
  - [Broken Connection](04-content/quests/broken-connection.md) — W1, destinos y regreso.
  - [Growing Bridge](04-content/quests/growing-bridge.md) — W2, selectores y reintentos.
  - [The Way Home](04-content/quests/the-way-home.md) — W3, regreso al Archivo y eventos.
- [quests/unbreakable-floor.md](04-content/quests/unbreakable-floor.md) — Quest desarrollada

### 05 — Técnico
- [engine-evaluation.md](05-technical/engine-evaluation.md) — Evaluación de motor (Rust y alternativas)
- [architecture.md](05-technical/architecture.md) — Capas y flujo de ejecución
- [world-api.md](05-technical/world-api.md) — API del mundo expuesta a JavaScript
- [editor-grammar.md](05-technical/editor-grammar.md) — Gramática del editor por mundo (borrador)
- [runtime-security.md](05-technical/runtime-security.md) — Sandbox y límites
- [editor.md](05-technical/editor.md) — Editor y experiencia de autoría
- [enemy-ai-architecture.md](05-technical/enemy-ai-architecture.md) — Cómo se arman los enemigos (informe de Q-168, propuesta)
- [hand-contract.md](05-technical/hand-contract.md) — Contrato de la mano: recoger, equipar, tirar y el inventario mínimo ([D-185](07-audit/decision-log.md#d-185))

### 06 — Producción
- [mvp-and-vertical-slice.md](06-production/mvp-and-vertical-slice.md) — Qué prueba la slice y qué el MVP
- [vertical-slice-spec.md](06-production/vertical-slice-spec.md) — Especificación de la vertical slice (2 pantallas)
- [team-plan.md](06-production/team-plan.md) — Plan de trabajo en equipo: reparto, cómo se integra y fases
- [creatures-plan.md](06-production/creatures-plan.md) — Plan de implementación de Naranjoso, Esqueleto y Hada (D-199, D-200)
- [prototype-roadmap.md](06-production/prototype-roadmap.md) — Criterio para pasar de fase y pendientes
- [slice-plan.md](06-production/slice-plan.md) — Plan de la slice pieza por pieza: fase, estado, responsable y los dos niveles (`PROPUESTA`)
- [s1-simulation-plan.md](06-production/s1-simulation-plan.md) — Simulación de materiales (S1): grilla, rendimiento y jugador
- [health-plan.md](06-production/health-plan.md) — Vida, daño y muerte del jugador (reglas [D-148](07-audit/decision-log.md#d-148) a [D-152](07-audit/decision-log.md#d-152) y [D-161](07-audit/decision-log.md#d-161); números provisorios)
- [known-issues.md](06-production/known-issues.md) — Problemas conocidos (K-xx): lo que se ve fallar y no se arregló
- [art-workflow.md](06-production/art-workflow.md) — Flujo de trabajo del arte (herramientas, reparto, mini guía de LibreSprite)
- [validation-metrics.md](06-production/validation-metrics.md) — Métricas V-1 a V-10

### 07 — Auditoría
- [README.md](07-audit/README.md) — Cómo funciona la auditoría
- [contradictions.md](07-audit/contradictions.md)
- [game-breaking-risks.md](07-audit/game-breaking-risks.md)
- [gaps.md](07-audit/gaps.md)
- [open-questions.md](07-audit/open-questions.md)
- [decision-log.md](07-audit/decision-log.md)
- [ideas.md](07-audit/ideas.md) — Ideas guardadas para re-explorar

### Superpowers
- [plans/](superpowers/plans/) y [specs/](superpowers/specs/) — Planes y diseños de cada tarea de código, con su estado arriba ([D-162](07-audit/decision-log.md#d-162))
