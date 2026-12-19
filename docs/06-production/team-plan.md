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
- Antes de generar sprites: la **guía de estilo** ([art-style-guide](../00-overview/art-style-guide.md), [D-135](../07-audit/decision-log.md#d-135)) fija paleta, tamaño de sprite, contorno e iluminación a partir de [art-direction](../00-overview/art-direction.md). Sin guía, los sprites generados por IA salen con estilos distintos entre sí.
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

## Secuencia de entregas

Las letras de las entregas indican orden y dependencias, no responsables. Cada rama corta sale de `dev` actualizado y propone un PR hacia `dev` (ver el flujo de ramas de [`CLAUDE.md`](../../CLAUDE.md)). No se usan ramas por persona ni PR encadenados sobre una base no integrada.

| Entrega | Rama | Requisito para empezar | Qué revisar |
|---|---|---|---|
| A · Cierre documental | `docs/cierre-conceptual-the-codex` | Revisar el diff contra `origin/main` y comprobar si existe un PR | Solo documentación. Horacio revisa reglas y aprendizaje; Arturo, personajes y pistas. Ambos revisan la compuerta. |
| B · Pruebas de mesa | `docs/misiones-y-pruebas-de-mesa` | A integrada y verificada en `main` | Primero *Broken Connection* sin recursos, luego *Growing Bridge* con la misma muerte en dos variantes y por último *The Way Home* con las respuestas de NULL. Propuestas fuera de la slice. |
| C · Base común de S0 | `feat/s0-foundation` | A integrada y verificada en `main`, sin esperar B | Una persona prepara el cambio y la otra lo reproduce desde cero. Integrar la base en cuanto ambos la validen, sin esperar el final de S0. |
| D · Movimiento e inspector | Dos ramas desde `main` con C integrada | C reproducible por ambos | Una pantalla jugable con pausa y lectura del mismo objeto. |

A se puede integrar tras la aprobación cruzada sin esperar las misiones. Confirmar que `main` contiene el cierre antes de empezar B y C en paralelo. No reutilizar la rama de A para código; considerar retirarla solo tras comprobar que no quedan cambios exclusivos.

### C · Contrato mínimo y reproducción

Horacio y Arturo acuerdan primero qué datos del objeto de prueba se pueden leer y cómo representar la pausa. La base es el primer paso de S0. Rust está decidido; Bevy sigue en evaluación (D-013).

| Parte del workspace Cargo | Responsabilidad en la base |
|---|---|
| `codex_core` | Identidad estable del objeto, datos mínimos de inspección y estado de pausa compartido. |
| `codex_world` | Plugin mínimo que crea el objeto de prueba en el mundo. |
| `codex_hack` | Plugin mínimo que puede leer ese mismo objeto mediante el contrato, sin copiar sus datos. |
| `codex_game` | Abrir la ventana, montar la escena y registrar ambos plugins. |

Fijar versiones compatibles de Rust y Bevy, incluir `Cargo.lock` e instrucciones de arranque. Verificar que los plugins no dependan uno del otro. Diferir narrativa, simulación de materiales, parser, editor y tipos que la escena aún no usa.

Cada integrante debe poder ejecutar desde una copia limpia, en su propia máquina:

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo test --workspace --locked
cargo run --locked -p codex_game
```

Antes de integrar C, comparar la escena y la identidad del objeto en ambas máquinas. Estos comandos son criterios para la entrega futura, no validaciones del cierre documental.

### D · Dos tareas en paralelo

- **Arturo** · `feat/s0-player-movement`, en `codex_world`: caminar, saltar, detectar el suelo y colisionar con formas simples.
- **Horacio** · `feat/s0-inspector-ui`, en `codex_hack`: abrir y cerrar el panel, capturar el teclado, mostrar el objeto compartido y activar la pausa.

Si hace falta modificar `codex_core` o el montaje en `codex_game`, acordar e integrar primero un cambio común pequeño. Cada uno revisa el PR del otro. Actualizar la segunda rama tras integrar la primera y repetir juntos la prueba en ambas máquinas: saltar, abrir el inspector en el aire, comprobar que el movimiento se detiene y el panel lee el objeto real, pulsar teclas con el foco en el panel y cerrarlo. El salto debe continuar sin arrastrar acciones del panel. Solo entonces se cierra S0 y se separan S1 y S3.

## Fases

Las fases ordenan toda la slice ([D-159](../07-audit/decision-log.md#d-159)). El criterio para pasar de una a la siguiente está en el [roadmap](prototype-roadmap.md).

| Fase | Estado | Duración estimada | Frente A — Mundo | Frente B — Código | Juntos |
|---|---|---|---|---|---|
| **0. Aprender (S0)** | Hecha: probada en las dos máquinas | — | Movimiento y colisiones simples | Inspector, pausa y foco | Integrar C y luego D; probar la pantalla en ambas máquinas |
| **1. Spikes (S1 ‖ S3)** | Abierta: falta el `div` con madera, piedra, metal o vidrio | — | **S1**: grilla de celdas con agua, fuego y humo a ≥60 FPS en 512×288 | **S3**: parsear `<button>`/`<div>` con html5ever y convertirlos en entidades vía `Command` | Demo cruzada al final: el `div` de B aparece en el mundo de A |
| **2. Sistemas de la slice** | En curso | 4–6 semanas | Objetos rígidos con materiales, Mímico y Naranjoso, santuario, muerte, Energy, inventario | Hacker Mode + Scanner, editor (bloques + libre), panel de luz, marca `???`, listener de la compuerta, feedback en 3 niveles, diálogos de NAVI | Integración semanal en `codex_game` |
| **3. Armado de la slice** | Pendiente | 2–3 semanas | Pantalla 1 completa | Pantalla 2 completa | Las 4 soluciones de la pared funcionando ([vertical-slice-spec](vertical-slice-spec.md#las-4-soluciones-de-la-pared-v-4)) |
| **4. Playtest** | Pendiente | 1–2 semanas | — | — | 5+ jugadores, medir [V-1 a V-10](validation-metrics.md) |

Si una fase se estira, se recorta la fase 2 quitando sistemas, no la fase de pruebas.

## Tareas sin dueño fijo (cualquiera las toma)

- Mapas de las 2 pantallas (LDtk o Tiled).
- Arte: personaje, tiles, Mímico, Naranjoso, NAVI ([Q-87](../07-audit/open-questions.md), [Q-91](../07-audit/open-questions.md)).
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
| **Diseño** | `docs/` sigue siendo la fuente de verdad. Cambios de reglas → `D-xxx` en el decision log, como hasta ahora |
| **Decisiones de diseño** | Horacio reglas y pedagogía; Arturo personajes y lore; historia juntos ([D-107](../07-audit/decision-log.md)) |
| **Rotación** | Después de la slice, conviene rotar frentes un tiempo para que ninguno sea el único que entiende una mitad |
