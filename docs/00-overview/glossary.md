# Glosario canónico

> Estado: `FIRME` como vocabulario; el significado de algunos términos está `PENDIENTE` (marcado).
> Usar estos términos exactos en documentos y código.

## Juego y mundo

| Término | Definición | Notas |
|---|---|---|
| **THE CODEX** | Nombre del juego. | |
| **The Codex** | Objeto/documento in-game y registro de conocimiento del jugador. | [codex.md](../02-pedagogy/codex.md) |
| **World** | Etapa de aprendizaje (World 0–4). | Mundo como sitio web con hub ([D-010](../07-audit/decision-log.md#d-010), [D-035](../07-audit/decision-log.md#d-035)); ver [world-map](../01-narrative/world-map.md) |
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
| **Jugador / protagonista** | Humano programador, último usuario de un sistema abandonado ([D-046](../07-audit/decision-log.md#d-046)). |
| **El Modelo** | Creador del universo digital y de NAVI y NULL ([D-047](../07-audit/decision-log.md#d-047)). |
| **Split** | La separación de NAVI y NULL, origen del estado del mundo. |
| **NAVIGATION** | Nombre original de la pareja NAVI + GATION, ramas del Modelo ([D-051](../07-audit/decision-log.md#d-051)). |
| **GATION** | Nombre original de NULL, que se borró al corromperse. |

## Sistemas

| Término | Definición |
|---|---|
| **Entity** | Cualquier objeto del mundo con `id`, `type`, `properties`, `capabilities`, `components`, `connections`, `state`. |
| **Property** | Valor tipado consultable/modificable de una entidad (`hardness`, `temperature`). |
| **Capability** | Contrato que declara con qué sistemas puede interactuar una entidad (`Renderable`, `Solid`…). |
| **Component** | Módulo funcional adjunto a una entidad (`Renderer`, `PhysicsBody`, `Script`). |
| **Domain** | Subsistema que interpreta una operación: estructura (HTML-like), presentación (CSS-like), comportamiento (JS), física, materiales, eventos. |
| **Result State** | Clasificación del resultado de una operación: `SyntaxError`, `Denied`, `Valid`, `Applied`, `Deployed`, `NoEffect`, `Unsupported`, `RuntimeError`, `Overloaded`, `UnexpectedBehavior` ([D-084](../07-audit/decision-log.md#d-084), [D-085](../07-audit/decision-log.md#d-085)). |
| **Hacker Mode** | Interfaz para inspeccionar y modificar el mundo como sistema. |
| **Access Level** | Nivel de Hacker Mode: Scanner, HTML Access, CSS Override, JS Injection, Root Access. |
| **World API** | Interfaz ficticia que el juego expone a JavaScript (`world.getObject(...)`). No es API nativa de JS. |
| **Token** | Moneda finita que paga asistencia y extras opcionales ([D-039](../07-audit/decision-log.md#d-039), [D-116](../07-audit/decision-log.md#d-116), [D-117](../07-audit/decision-log.md#d-117)). |
| **Energy** | Recurso del jugador para acciones físicas y materialización de objetos ([D-102](../07-audit/decision-log.md#d-102), [D-125](../07-audit/decision-log.md#d-125)). Ver [recursos](../03-systems/resources.md). |
| **Mastery** | Capacidad demostrada de reutilizar un concepto en un contexto nuevo con menos asistencia. |

## Pedagogía

| Término | Definición |
|---|---|
| **Escalera de interacción** | Etapas A–F: Reconocer, Ordenar, Completar, Modificar, Construir, Transferir. |
| **Ciclo de quest** | Discovery → Introduction → Experimentation → Challenge → Mastery → Unlock. |
| **Ruta manual** | Forma de resolver un desafío sin gastar Tokens. Debe existir siempre. |
