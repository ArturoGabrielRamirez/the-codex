# MVP y vertical slice

> Estado: `PROPUESTA` · Fuentes: [00 §14], [05 §9, §10]

> ⚠️ Las fuentes contienen **dos definiciones distintas de MVP**. Se transcriben ambas y se propone separarlas en "Vertical Slice" y "MVP" — [C-08](../07-audit/contradictions.md#c-08), [Q-25](../07-audit/open-questions.md).

## Qué es cada cosa

- **Vertical slice** ("rebanada vertical"): un **pedazo muy chico del juego, pero terminado de punta a punta**, con la calidad final: una sola sala con movimiento, inspección, código, materiales, NAVI y feedback, todo funcionando junto. Sirve para responder **"¿esto es divertido y se entiende?"** antes de invertir meses. Se llama "vertical" porque corta todas las capas del juego (arte, sistemas, historia, sonido) en un trozo angosto.
- **MVP**: una versión mínima **más larga** (p. ej. World 0 y World 1 completos) para probar la **progresión** del aprendizaje. **Postergado** ([D-078](../07-audit/decision-log.md)).

## Principio común

El primer prototipo debe probar **la promesa central, no la amplitud de contenido**. Es más valioso **una sola zona pequeña** donde una misma situación admita **varias soluciones consistentes** que cinco mundos con interacciones rígidas. No simular cada píxel desde el comienzo: cuadrícula acotada, pocos materiales, reglas locales y simulación concentrada en zonas activas o modificadas.

## Definición A — Documento Maestro [00 §14]

- Un área pequeña del mundo HTML **o** una zona híbrida de tutorial.
- Movimiento y salto básicos.
- Conjunto reducido de objetos con IDs y propiedades inspeccionables.
- Editor de código guiado e intérprete limitado.
- **Cinco** conocimientos iniciales desbloqueables.
- **Entre ocho y doce** quests cortas.
- Pequeño conjunto de materiales e interacciones.
- The Codex como registro consultable.
- Una quest final de síntesis que combine los conceptos introducidos.

## Definición B — Arquitectura y MVP [05 §9]

- Movimiento y salto en una zona 2D.
- Un puñado de entidades con IDs y propiedades visibles.
- Scanner / Hacker Mode básico.
- Subconjunto de **HTML** para crear y agrupar nodos.
- Subconjunto de **CSS** para cambiar presentación y layout.
- Subconjunto de **JavaScript** para eventos y una World API.
- **Tres a cinco** materiales con reglas simples.
- **Una** quest abierta con al menos tres soluciones.
- **Una** entrada del Codex que documente el conocimiento y un descubrimiento.
- NAVI como sistema de pistas y revisión (inicialmente muy acotada).

## Vertical slice sugerida [05 §10]

Una cámara/sector con:
- una **ruta bloqueada por una pared**;
- una **terminal**;
- **agua**;
- una **fuente de calor**;
- una **máquina simple**.

El jugador puede inspeccionar la pared, encontrar distintas propiedades y elegir: alterar una regla física mediante el entorno, usar una API de JavaScript, construir un camino alternativo o pedir ayuda a NAVI. Ver [Unbreakable Floor](../04-content/quests/unbreakable-floor.md).

**Debe validar**: si el jugador distingue cambiar la apariencia vs. el comportamiento físico, y si el feedback explica por qué una operación válida no produjo el resultado esperado.

## Decisión ([D-081](../07-audit/decision-log.md))

Especificación completa: [vertical-slice-spec](vertical-slice-spec.md).


Primer prototipo: **vertical slice de 1 o 2 pantallas del inicio del juego**. El MVP queda postergado ([D-078](../07-audit/decision-log.md)).

Como en World 0 el jugador todavía no programa ([C-21](../07-audit/contradictions.md#c-21)), las 2 pantallas son ([D-082](../07-audit/decision-log.md)):

| Pantalla | Contenido | Qué prueba |
|---|---|---|
| **1 — Final de World 0** | El despertar: movimiento, salto, empujar/patear, NAVI sin nombre (`_ _ _ _`) habla por primera vez, un **Mímico** que enseña a inspeccionar, primer santuario | Que moverse y explorar se sienta bien; el tono; la primera inspección |
| **2 — Primera sala de World 1** | NAVI desbloquea el editor: una puerta rota que se arregla con HTML, **Naranjoso** persiguiéndote, agua y una pared con varias soluciones | La promesa: código ↔ mundo, varias soluciones, feedback legible |

## Propuesta de reconciliación (histórica)

| Hito | Basado en | Objetivo |
|---|---|---|
| **Vertical Slice** | Definición B + [05 §10] | Probar la promesa: 1 sala, ≥3 soluciones, feedback legible. Contenido no pedagógicamente ordenado. |
| **MVP** | Definición A | Probar la progresión: World 0 + inicio de World 1 (o zona híbrida), 8–12 quests, 5 conocimientos, síntesis final. |
