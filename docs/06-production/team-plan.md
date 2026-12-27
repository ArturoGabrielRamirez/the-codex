# Plan de trabajo en equipo

> Estado: `FIRME` el reparto ([D-107](../07-audit/decision-log.md#d-107)), las fases ([D-159](../07-audit/decision-log.md#d-159)) y el flujo de ramas ([D-160](../07-audit/decision-log.md#d-160)); `PROPUESTA` las duraciones y la forma de trabajar · Equipo: **Horacio Gutierrez** y **Arturo Gabriel Ramirez** ([D-105](../07-audit/decision-log.md#d-105))

## El equipo ([D-105](../07-audit/decision-log.md#d-105))

| | Horacio | Arturo |
|---|---|---|
| Experiencia previa en juegos / Rust | Ninguna | Ninguna |
| Fuerte en | Diseño del juego, sus reglas y su pedagogía | Personajes, lore y arte |
| Ritmo ideal | 4–6 h por día | 4–6 h por día |

### Reparto ([D-107](../07-audit/decision-log.md#d-107))

| Persona | Frente | Además |
|---|---|---|
| **Arturo** | **A — Mundo**: jugador, simulación, materiales, **criaturas** (Mímico, Naranjoso…) | **Dueño de personajes, lore y arte**: fichas de personajes, guía de estilo visual, prompts para generar sprites, revisión de diálogos |
| **Horacio** | **B — Código**: Hacker Mode, editor, HTML → mundo, feedback, NAVI como sistema | **Última palabra en reglas de juego y pedagogía** (decision log) |

Por qué así: las criaturas y el mundo son donde más se luce lo visual y el lore (Arturo), y el editor y el feedback son el corazón pedagógico que Horacio viene diseñando. En historia y personajes deciden juntos; si no se ponen de acuerdo, propuesta: Arturo decide personajes y lore, Horacio reglas y pedagogía.

### Arte con IA

- Hasta la fase 3: **placeholders** (rectángulos de colores). No hace falta arte para validar.
- Antes de generar sprites: la **guía de estilo** ([art-style-guide](../00-overview/art-style-guide.md), [D-135](../07-audit/decision-log.md#d-135)) fija paleta, tamaño de sprite, contorno e iluminación a partir de [art-direction](../00-overview/art-direction.md). Sin guía, los sprites generados por IA salen con estilos distintos entre sí.
- Revisar licencias del generador y las reglas de las tiendas: por ejemplo, Steam pide **declarar** el contenido generado con IA.


Objetivo: que los dos avancen **al mismo tiempo** sin pisarse, desde aprender Rust hasta tener la [vertical slice](vertical-slice-spec.md) jugable.

## Idea central: dos frentes y un contrato

El juego se parte naturalmente en dos mitades que se tocan en un solo punto: **el modelo de entidades** ([entity-model](../03-systems/entity-model.md)).

| Frente | Qué es | Spike propio | Responsable ([D-107](../07-audit/decision-log.md#d-107)) |
|---|---|---|---|
| **A — Mundo** | Todo lo que se mueve, cae, arde y muerde: jugador, simulación, materiales, criaturas, santuario | **S1** (simulación) | Arturo |
| **B — Código** | Todo lo que se lee y se escribe: Hacker Mode, Scanner, editor, parser HTML, listeners, feedback, NAVI | **S3** (HTML → mundo) | Horacio |
| **Contrato** | Tipos compartidos: entidad, propiedades, capacidades, eventos, resultados | — | Los dos, juntos |

Los spikes S1 y S3 caen uno en cada frente: **se pueden hacer en paralelo**. El S2 (sandbox de JS) no hace falta para la slice y queda para después.

## Cómo se integra

Cada rama corta sale de `dev` actualizado y propone un PR hacia `dev` (ver el flujo de ramas de [`CLAUDE.md`](../../CLAUDE.md)). No se usan ramas por persona ni PR encadenados sobre una base no integrada.

### El workspace

| Crate | Qué hace | Frente |
|---|---|---|
| `codex_core` | Contrato compartido: identidad estable de los objetos, datos de inspección, pausa y eventos. | Juntos |
| `codex_world` | El mundo: jugador, cuerpos, criaturas, santuario y su vínculo con la simulación. | A |
| `codex_sim` | La grilla de la simulación de materiales, en Rust puro, sin Bevy. | A |
| `codex_hack` | El Hacker Mode: panel, Scanner, editor y Energy. | B |
| `codex_html` | El parser del HTML que escribe el jugador, sobre `html5ever`. | B |
| `codex_book` | El Codex: el menú de lo aprendido. | B |
| `codex_navi` | NAVI: el guion, sus líneas y el globo. Escucha `codex_core::Happened`. | B |
| `codex_game` | Abre la ventana, monta la escena y registra los plugins. | Juntos |

`Cargo.lock` y `rust-toolchain.toml` fijan las versiones. Los plugins de un frente no dependen de los del otro: se hablan a través de `codex_core`. Si hace falta modificar `codex_core` o el montaje en `codex_game`, se acuerda e integra primero un cambio común pequeño.

Antes de abrir un PR, cada uno corre en su máquina:

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo run --locked -p codex_game
```

Las pruebas de mesa del [Archivo de rutas](../04-content/quest-catalog.md#archivo-de-rutas-prueba-en-papel) quedan fuera de la slice.

## Fases

Las fases ordenan toda la slice ([D-159](../07-audit/decision-log.md#d-159)). El criterio para pasar de una a la siguiente está en el [roadmap](prototype-roadmap.md).

| Fase | Estado | Duración estimada | Frente A — Mundo | Frente B — Código | Juntos |
|---|---|---|---|---|---|
| **0. Aprender (S0)** | Hecha: probada en las dos máquinas | — | Movimiento y colisiones simples | Inspector, pausa y foco | Base común, movimiento e inspector; prueba en las dos máquinas |
| **1. Spikes (S1 ‖ S3)** | Hecha salvo repetir la medición de rendimiento en el equipo de Horacio ([plan de S1](s1-simulation-plan.md)). Hecho: Scanner con selección ([D-137](../07-audit/decision-log.md#d-137), [D-144](../07-audit/decision-log.md#d-144)), editor con `button` y `div`, `data-material` de agua, arena, madera y piedra ([D-138](../07-audit/decision-log.md#d-138), [D-139](../07-audit/decision-log.md#d-139), [D-147](../07-audit/decision-log.md#d-147), [D-175](../07-audit/decision-log.md#d-175), [D-183](../07-audit/decision-log.md#d-183)), multi-elemento ([D-145](../07-audit/decision-log.md#d-145)), Codex mínimo ([D-155](../07-audit/decision-log.md#d-155)), cuerpos con física ([D-156](../07-audit/decision-log.md#d-156), [D-157](../07-audit/decision-log.md#d-157)) y demo cruzada. Metal y vidrio quedan después de la slice | — | **S1**: grilla de celdas con agua, fuego y humo a ≥60 FPS a 320×180 ([D-136](../07-audit/decision-log.md#d-136)) | **S3**: parsear `<button>`/`<div>` con html5ever y convertirlos en entidades vía `Command` | Demo cruzada al final: el `div` de B aparece en el mundo de A |
| **2. Sistemas de la slice** | En curso | 4–6 semanas | Objetos rígidos con materiales, romper y unidades sueltas, ceniza, Mímico y Naranjoso, santuario, muerte, Energy, inventario | Hacker Mode + Scanner, editor (bloques + libre), recoger y equipar ([D-181](../07-audit/decision-log.md#d-181)), panel de luz, marca `???`, listener de la compuerta, feedback en 3 niveles, diálogos de NAVI | Integración semanal en `codex_game` |
| **3. Armado de la slice** | Pendiente | 2–3 semanas | Pantalla 1 completa | Pantalla 2 completa | Las 4 soluciones de la pared funcionando ([vertical-slice-spec](vertical-slice-spec.md#las-4-soluciones-de-la-pared-v-4)) |
| **4. Playtest** | Pendiente | 1–2 semanas | — | — | 5+ jugadores, medir [V-1 a V-10](validation-metrics.md) |

Si una fase se estira, se recorta la fase 2 quitando sistemas, no la fase de pruebas.

## Tareas pendientes por responsable

**Arturo** ([D-107](../07-audit/decision-log.md#d-107) — dueño de personajes, lore y arte):
- Arte: personaje, tiles, Mímico, Naranjoso, NAVI, materiales e inventario ([guía de estilo](../00-overview/art-style-guide.md), [D-135](../07-audit/decision-log.md#d-135), [D-181](../07-audit/decision-log.md#d-181)).
- Mapas de las 2 pantallas (LDtk o Tiled).

**A decidir** ([Q-146](../07-audit/open-questions.md#q-146)):
- Sonido básico.
- Escribir y ajustar diálogos.

## Cómo trabajar juntos

| Tema | Propuesta |
|---|---|
| **Repositorio** | `dev` es la base de integración y `main` la estable: `main` se actualiza desde `dev` al cerrar cada fase. Separar cambios documentales y técnicos. |
| **Ramas** | Una rama por tarea (`world/fire-spread`, `hack/html-parser`); PR chico |
| **Revisión** | Cada PR lo revisa **el otro**: así los dos conocen todo el código |
| **Sincronización** | Una charla corta por semana: qué hice, qué sigue, qué me bloquea; demo cruzada |
| **Tablero** | Lista de tareas con columnas (pendiente / haciendo / revisión / hecho), por frente |
| **Diseño** | `docs/` sigue siendo la fuente de verdad. Cambios de reglas → `D-xxx` en el decision log |
| **Decisiones de diseño** | Horacio reglas y pedagogía; Arturo personajes y lore; historia juntos ([D-107](../07-audit/decision-log.md#d-107)) |
| **Rotación** | Después de la slice, conviene rotar frentes un tiempo para que ninguno sea el único que entiende una mitad |
