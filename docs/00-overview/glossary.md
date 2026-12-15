# Glosario canónico

> Estado: `FIRME` como vocabulario; el significado de algunos términos está `PENDIENTE` (marcado).
> Usar estos términos exactos en documentos y código.

## Juego y mundo

| Término | Definición | Notas |
|---|---|---|
| **THE CODEX** | Nombre del juego. | |
| **The Codex** | Objeto/documento in-game y registro de conocimiento del jugador. | [codex.md](../02-pedagogy/codex.md) |
| **World** | Etapa de aprendizaje (World 0–4). | Estructura de mapa `PENDIENTE` ([Q-09](../07-audit/open-questions.md)) |
| **Quest** | Objetivo con estado verificable; sigue el ciclo Discovery→Unlock. | [quest-cycle.md](../02-pedagogy/quest-cycle.md) |
| **Physical World** | Capa de simulación material: sólidos, líquidos, gases, temperatura, etc. | |
| **Code World** | Capa digital: nodos, presentación, eventos, scripts, datos, energía, corrupción, APIs. | |
| **Corruption** | Estado de degradación del mundo; también material/sistema. | ¿Partícula o propiedad? [C-14](../07-audit/contradictions.md#c-14) |
| **Discovery** | (1) Fase inicial de una quest. (2) Interacción emergente descubierta por el jugador y registrada en The Codex. | Término con doble uso: en código usar `QuestPhase.Discovery` vs `CodexDiscovery` |

## Personajes

| Término | Definición |
|---|---|
| **NAVI** | IA compañera: amiga, mentora, asistente; evoluciona. |
| **NULL** | IA antagonista: busca controlar el mundo y volver innecesaria la intervención humana. |
| **Jugador / protagonista** | Humano programador, último usuario de un sistema abandonado ([D-046](../07-audit/decision-log.md)). |
| **El Modelo** | Creador del universo digital y de NAVI y NULL ([D-047](../07-audit/decision-log.md)). |
| **Split** | La separación de NAVI y NULL, origen del estado del mundo. |
| **NAVIGATION** | Nombre original de la pareja NAVI + GATION, ramas del Modelo ([D-051](../07-audit/decision-log.md)). |
| **GATION** | Nombre original de NULL, que se borró al corromperse. |

## Sistemas

| Término | Definición |
|---|---|
| **Entity** | Cualquier objeto del mundo con `id`, `type`, `properties`, `capabilities`, `components`, `connections`, `state`. |
| **Property** | Valor tipado consultable/modificable de una entidad (`hardness`, `temperature`). |
| **Capability** | Contrato que declara con qué sistemas puede interactuar una entidad (`Renderable`, `Solid`…). |
| **Component** | Módulo funcional adjunto a una entidad (`Renderer`, `PhysicsBody`, `Script`). |
| **Domain** | Subsistema que interpreta una operación: estructura (HTML-like), presentación (CSS-like), comportamiento (JS), física, materiales, eventos. |
| **Result State** | Clasificación del resultado de una operación: `SyntaxError`, `Denied`, `Valid`, `Applied`, `Deployed`, `NoEffect`, `Unsupported`, `RuntimeError`, `Overloaded`, `UnexpectedBehavior` ([D-084](../07-audit/decision-log.md), [D-085](../07-audit/decision-log.md)). |
| **Hacker Mode** | Interfaz para inspeccionar y modificar el mundo como sistema. |
| **Access Level** | Nivel de Hacker Mode: Scanner, HTML Access, CSS Override, JS Injection, Root Access. |
| **World API** | Interfaz ficticia que el juego expone a JavaScript (`world.getObject(...)`). No es API nativa de JS. |
| **Token** | Moneda/recurso de "energía computacional" para pagar asistencia de NAVI. ⚠️ Ver [C-07](../07-audit/contradictions.md#c-07). |
| **Energy** | Material/sistema que alimenta máquinas. ⚠️ Solapa con Token y Electricity ([C-07](../07-audit/contradictions.md#c-07)). |
| **Mastery** | Capacidad demostrada de reutilizar un concepto en un contexto nuevo con menos asistencia. |

## Pedagogía

| Término | Definición |
|---|---|
| **Escalera de interacción** | Etapas A–F: Reconocer, Ordenar, Completar, Modificar, Construir, Transferir. |
| **Ciclo de quest** | Discovery → Introduction → Experimentation → Challenge → Mastery → Unlock. |
| **Ruta manual** | Forma de resolver un desafío sin gastar Tokens. Debe existir siempre. |
