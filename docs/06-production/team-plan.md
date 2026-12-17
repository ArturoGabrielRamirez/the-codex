# Plan de trabajo en equipo

> Estado: `PROPUESTA` · Equipo: **Horacio Gutierrez** y **Arturo Gabriel Ramirez** ([D-105](../07-audit/decision-log.md)) · Reparto [D-107](../07-audit/decision-log.md)

## El equipo ([D-105](../07-audit/decision-log.md))

| | Horacio | Arturo |
|---|---|---|
| Experiencia previa en juegos / Rust | Ninguna | Ninguna |
| Fuerte en | Diseño del juego y su pedagogía (viene definiendo las reglas) | Personajes, lore y arte |
| Ritmo ideal | 4–6 h por día | 4–6 h por día |

### Reparto ([D-107](../07-audit/decision-log.md))

| Persona | Frente | Además |
|---|---|---|
| **Arturo** | **A — Mundo**: jugador, simulación, materiales, **criaturas** (Mímico, Naranjoso…) | **Dueño de personajes, lore y arte**: fichas de personajes, guía de estilo visual, prompts para generar sprites, revisión de diálogos |
| **Horacio** | **B — Código**: Hacker Mode, editor, HTML → mundo, feedback, NAVI como sistema | **Última palabra en reglas de juego y pedagogía** (decision log) |

Por qué así: las criaturas y el mundo son donde más se luce lo visual y el lore (Arturo), y el editor y el feedback son el corazón pedagógico que Horacio viene diseñando. En historia y personajes deciden juntos; si no se ponen de acuerdo, propuesta: Arturo decide personajes y lore, Horacio reglas y pedagogía.

### Arte con IA

- Durante los spikes: **placeholders** (rectángulos de colores). No hace falta arte para validar.
- Antes de generar sprites: una **guía de estilo** (paleta, tamaño de sprite, contorno, iluminación) basada en [art-direction](../00-overview/art-direction.md). Sin guía, los sprites generados por IA salen con estilos distintos entre sí.
- Revisar licencias del generador y las reglas de las tiendas: por ejemplo, Steam pide **declarar** el contenido generado con IA.


Objetivo: que los dos avancen **al mismo tiempo** sin pisarse, desde aprender Rust hasta tener la [vertical slice](vertical-slice-spec.md) jugable.

## Idea central: dos frentes y un contrato

El juego se parte naturalmente en dos mitades que se tocan en un solo punto: **el modelo de entidades** ([entity-model](../03-systems/entity-model.md)).

| Frente | Qué es | Spike propio | Responsable ([D-107](../07-audit/decision-log.md)) |
|---|---|---|---|
| **A — Mundo** | Todo lo que se mueve, cae, arde y muerde: jugador, simulación, materiales, criaturas, santuario | **S1** (simulación) | Arturo |
| **B — Código** | Todo lo que se lee y se escribe: Hacker Mode, Scanner, editor, parser HTML, listeners, feedback, NAVI | **S3** (HTML → mundo) | Horacio |
| **Contrato** | Tipos compartidos: entidad, propiedades, capacidades, eventos, resultados | — | Los dos, juntos |

Los spikes S1 y S3 caen uno en cada frente: **se pueden hacer en paralelo**. El S2 (sandbox de JS) no hace falta para la slice y queda para después.

## Estructura del código (propuesta)

Un workspace de Rust con crates separados, así cada uno trabaja en su carpeta:

```
the-codex/
├── crates/
│   ├── codex_core/    ← CONTRATO (los dos): Entity, Property, Capability, WorldEvent, ResultState
│   ├── codex_world/   ← Frente A: jugador, grilla de celdas, materiales, criaturas, santuario
│   ├── codex_hack/    ← Frente B: Hacker Mode, Scanner, editor, parser HTML, listeners, feedback
│   ├── codex_narrative/ ← Frente B: NAVI, diálogos, pistas
│   └── codex_game/    ← App Bevy que junta todo (los dos, con cuidado)
├── assets/
└── docs/
```

Cada crate expone un **plugin de Bevy**. La regla: `codex_world` y `codex_hack` **no se importan entre sí**; solo hablan a través de `codex_core` (eventos y componentes). Así uno puede trabajar con un "mock" del otro lado.

## El contrato (semana 1, juntos)

Lo primero que hacen los dos juntos, en uno o dos días, es escribir `codex_core`:

| Tipo | Contenido | Fuente |
|---|---|---|
| `EntityId`, `EntityType` | Identidad | [entity-model](../03-systems/entity-model.md) |
| `Property` + valor tipado | `hardness`, `temperature`, `material`… | [materials-matrix](../03-systems/materials-matrix.md) |
| `Capability` | `Solid`, `Destructible`, `Interactable`… | [entity-model](../03-systems/entity-model.md) |
| `PropertyRule` | ver / cambiar / rango / herramienta / costo | [property-permissions](../03-systems/property-permissions.md) |
| `WorldEvent` | `click`, `heat`, `wet`, `burn`, `break`… | [world-api](../05-technical/world-api.md) |
| `ResultState`, `WorldResult` | 10 estados | [universal-interaction](../03-systems/universal-interaction.md) |
| `Command` | Lo que el frente B le pide al A: crear entidad, cambiar propiedad, activar | — |

Con esto congelado, cada frente puede avanzar solo. Cambiar el contrato después se hace **de a dos** (un PR que revisan ambos).

## Fases

| Fase | Duración aprox. | Frente A — Mundo | Frente B — Código | Juntos |
|---|---|---|---|---|
| **0. Aprender (S0)** | 2–3 semanas | Rust + Bevy: un personaje que se mueve, salta y patea; tiles | Rust + Bevy: UI con egui, texto en pantalla, input de teclado | Mismo tutorial base la primera semana; contrato `codex_core` |
| **1. Spikes (S1 ‖ S3)** | 2–4 semanas | **S1**: grilla de celdas con agua, fuego y humo a ≥60 FPS en 512×288 | **S3**: parsear `<button>`/`<div>` con html5ever y convertirlos en entidades vía `Command` | Demo cruzada al final: el `div` de B aparece en el mundo de A |
| **2. Sistemas de la slice** | 4–6 semanas | Objetos rígidos con materiales, Mímico y Naranjoso, santuario, muerte, Energy, inventario | Hacker Mode + Scanner, editor (bloques + libre), panel de luz, marca `???`, listener de la compuerta, feedback en 3 niveles, diálogos de NAVI | Integración semanal en `codex_game` |
| **3. Armado de la slice** | 2–3 semanas | Pantalla 1 completa | Pantalla 2 completa | Las 4 soluciones de la pared funcionando ([vertical-slice-spec](vertical-slice-spec.md#las-4-soluciones-de-la-pared-v-4)) |
| **4. Playtest** | 1–2 semanas | — | — | 5+ jugadores, medir [V-1 a V-10](validation-metrics.md) |

Total aproximado: **11–18 semanas** con 4–6 h por día cada uno ([D-105](../07-audit/decision-log.md)). Como ninguno sabe Rust todavía, la fase 0 es la más incierta: si se estira, se acorta la fase 2 recortando sistemas, no la fase de pruebas.

## Tareas sin dueño fijo (cualquiera las toma)

- Mapas de las 2 pantallas (LDtk o Tiled).
- Arte: personaje, tiles, Mímico, Naranjoso, NAVI ([Q-87](../07-audit/open-questions.md), [Q-91](../07-audit/open-questions.md)).
- Sonido básico.
- Escribir y ajustar diálogos.

## Cómo trabajar juntos

| Tema | Propuesta |
|---|---|
| **Repositorio** | Git local inicializado ([D-106](../07-audit/decision-log.md)); remoto privado cuando decidan de quién es. `main` siempre compila |
| **Ramas** | Una rama por tarea (`world/fire-spread`, `hack/html-parser`); PR chico |
| **Revisión** | Cada PR lo revisa **el otro**: así los dos conocen todo el código |
| **Sincronización** | Una charla corta por semana: qué hice, qué sigue, qué me bloquea; demo cruzada |
| **Tablero** | Lista de tareas con columnas (pendiente / haciendo / revisión / hecho), por frente |
| **Diseño** | `docs/` sigue siendo la fuente de verdad. Cambios de reglas → `D-xxx` en el decision log, como hasta ahora |
| **Decisiones de diseño** | Horacio reglas y pedagogía; Arturo personajes y lore; historia juntos ([D-107](../07-audit/decision-log.md)) |
| **Rotación** | Después de la slice, conviene rotar frentes un tiempo para que ninguno sea el único que entiende una mitad |

## Preguntas abiertas

Ninguna por ahora.
