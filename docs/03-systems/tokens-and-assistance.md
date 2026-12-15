# Economía de Tokens y asistencia de NAVI

> Estado: `PROPUESTA` (balance numérico `PENDIENTE`) · Fuentes: [00 §9], [04 §6, §7, §8], [05 §12]

## Tokens

Moneda o recurso de **energía computacional / capacidad de procesamiento disponible**.

- **Fuentes**: explorar, resolver puzzles y completar quests/objetivos.
- **Sumideros**: solicitar asistencia o ejecutar intervenciones especiales de NAVI.
- **Costo de oportunidad**: gastar Tokens en una ayuda inmediata implica no tenerlos para otra intervención posterior.

## Reglas de economía ([D-039](../07-audit/decision-log.md))

- **Nunca** se compran con dinero real.
- **Sin tope**: cada quest paga Tokens una sola vez por partida ([D-028](../07-audit/decision-log.md)), así que el total del juego ya es finito.
- Nunca se fabrican ni se convierten desde otros recursos ([D-018](../07-audit/decision-log.md)).

## Sumideros (en qué se gastan)

| # | Sumidero | Estado |
|---|---|---|
| T1 | Asistencia de NAVI (tabla de abajo) | ✅ |
| T2 | Entradas extra del Codex (curiosidades, historia de conceptos, ejemplos avanzados) | ✅ |
| T3 | Cosméticos (personaje, The Codex, santuarios, temas de colores del editor) | ✅ |
| T4 | **Restaurar memorias de NAVI**: desbloquea fragmentos de su pasado y del origen NAVI/NULL | ✅ [D-044](../07-audit/decision-log.md) |
| T5 | **Planos de compilación**: recetas nuevas para X1 (Energy + componentes) | ✅ |
| T6 | **Sala laboratorio** en el hub: sandbox libre para experimentar con todo lo aprendido, sin consecuencias | ✅ |
| T7 | **Pistas de secretos**: NAVI marca en el mapa dónde hay elementos dormidos | ✅ |
| T8 | **Desafíos opcionales difíciles** (variantes "hard" de quests, con recompensas cosméticas o de Codex) | Propuesta |
| T9 | **Sitemap del tramo**: revelar el mapa del tramo actual al entrar | Propuesta |

## Tabla de costos relativos

| Acción | Costo relativo sugerido | Intención |
|---|---|---|
| Pista contextual | **Bajo** | Desbloquear el siguiente paso sin quitar la resolución. |
| Explicación de concepto | **Bajo / variable** | Aclarar una idea cuando el jugador la necesita. |
| Revisión de código | **Medio** | Detectar errores y explicar por qué ocurren. |
| Generar fragmento de código | **Medio / alto** | Delegar una parte de la implementación. |
| Construir un elemento completo | **Alto** | Resolver una tarea concreta con ayuda de NAVI. |
| Ejecutar un hack del mundo | **Alto** | Aplicar una intervención potente en el entorno. |

Reglas: pedir una pista cuesta menos que pedir una solución completa; pedir código o construcciones cuesta más.

## Manual vs. asistencia

**Cada desafío conserva una vía manual** sin Tokens. La ayuda debe **ahorrar esfuerzo, no sustituir automáticamente el aprendizaje requerido para avanzar**, y **no debe regalar conocimientos críticos** que el jugador necesita demostrar para progresar.

Niveles de asistencia (escalera de delegación):

| Nivel | Qué hace NAVI |
|---|---|
| **Pista** | Orienta hacia una propiedad o concepto. |
| **Sugerencia** | Propone una estrategia sin ejecutarla. |
| **Generación** | Produce código que el jugador puede inspeccionar. |
| **Ejecución** | Aplica el cambio **con autorización del jugador**. |
| **Validación** | El jugador comprueba el efecto y decide si lo conserva. |

## UX de la asistencia

**Nunca** un botón de "resolver todo" sin contexto.

**Antes de ejecutar**, NAVI muestra:
- qué va a modificar;
- qué objeto afectará;
- qué costo tendrá;
- qué consecuencias conoce.

**Después de ejecutar**, NAVI muestra un resumen de lo que cambió.

El jugador puede:
- abrir el código generado;
- pedir una explicación;
- editarlo;
- deshacerlo **si el mundo lo permite**;
- comparar antes/después;
- aceptarlo o rechazarlo.

## Restricción técnica

NAVI opera **dentro de la misma API** que el jugador y recibe **feedback real del motor**; una IA podría generar soluciones que el runtime no soporta [05 §12].

## Notas de auditoría / pendientes

- 🔴 **Números**: no hay valores, ni ingresos esperados por zona, ni cap — [G-09](../07-audit/gaps.md#g-09)
- 🔴 **Token farming**: si algún puzzle/zona es repetible, o si los Tokens se ganan resolviendo puzzles que NAVI resolvió con Tokens, hay bucles — [R-06](../07-audit/game-breaking-risks.md#r-06)
- ✅ En Mastery NAVI solo da pistas ([D-036](../07-audit/decision-log.md)).
- ⚠️ NAVI se equivoca **después de cobrar** — ¿reembolso? — [C-06](../07-audit/contradictions.md#c-06)
- ⚠️ ¿Tokens con dinero real? (sería incompatible con el diseño pedagógico) — [Q-17](../07-audit/open-questions.md)
- ✅ Taxonomía resuelta ([D-018](../07-audit/decision-log.md), [resources](resources.md)): Tokens solo pagan a NAVI y **nunca** se fabrican ni se convierten.
- ⚠️ "Deshacer si el mundo lo permite" no está definido — [C-12](../07-audit/contradictions.md#c-12)
- ⚠️ Si nunca hace falta gastar (ruta manual siempre existe) y no hay otro uso, los Tokens se acumulan sin sentido para jugadores hábiles. ¿Hay otros sumideros (cosméticos, Codex, mejoras)? — [Q-17](../07-audit/open-questions.md)
