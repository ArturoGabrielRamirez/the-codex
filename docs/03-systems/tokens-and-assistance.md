# Economía de Tokens y asistencia de NAVI

> `FIRME` [D-028](../07-audit/decision-log.md#d-028), [D-036](../07-audit/decision-log.md#d-036), [D-039](../07-audit/decision-log.md#d-039), [D-044](../07-audit/decision-log.md#d-044) con ajustes de [D-111](../07-audit/decision-log.md#d-111), [D-116](../07-audit/decision-log.md#d-116) y [D-117](../07-audit/decision-log.md#d-117). Balance de costos: `PROPUESTA` (G-09).

## Tokens

Moneda o recurso de **energía computacional / capacidad de procesamiento disponible**.

- **Fuentes**: explorar, resolver puzzles y completar quests/objetivos.
- **Sumideros**: solicitar asistencia o ejecutar intervenciones especiales de NAVI.
- **Costo de oportunidad**: gastar Tokens en una ayuda inmediata implica no tenerlos para otra intervención posterior.

## Reglas de economía ([D-039](../07-audit/decision-log.md#d-039))

- **Nunca** se compran con dinero real.
- **Sin tope**: cada quest paga Tokens una sola vez por partida ([D-028](../07-audit/decision-log.md#d-028)), así que el total del juego ya es finito.
- Nunca se fabrican ni se convierten desde otros recursos ([D-018](../07-audit/decision-log.md#d-018)).

## Sumideros (en qué se gastan)

| # | Sumidero | Estado |
|---|---|---|
| T1 | Asistencia de NAVI (tabla de abajo) | Incluido |
| T2 | Entradas extra del Codex (curiosidades, historia de conceptos, ejemplos avanzados) | Incluido |
| T3 | Cosméticos (personaje, The Codex, santuarios, temas de colores del editor) | Incluido |
| T4 | Vía opcional para recuerdos secundarios. Todos se pueden obtener también con progreso y Fragmentos. | Incluido ([D-116](../07-audit/decision-log.md#d-116)) |
| T5 | **Planos de compilación**: recetas nuevas para X1 (Energy + componentes) | Incluido |
| T6 | Ampliaciones opcionales del laboratorio del hub. La práctica básica es gratuita y no exporta recursos. | Incluido ([D-111](../07-audit/decision-log.md#d-111)) |
| T7 | **Pistas de secretos**: NAVI marca en el mapa dónde hay elementos dormidos | Incluido |
| T8 | **Desafíos opcionales difíciles** (variantes "hard" de quests, con recompensas cosméticas o de Codex) | Propuesta |
| T9 | **Sitemap del tramo**: revelar el mapa del tramo actual al entrar | Propuesta |

## Tabla de costos relativos

| Acción | Costo relativo sugerido | Intención |
|---|---|---|
| Pista contextual | Primera gratis por desafío, siguientes de costo bajo | Orientar sin resolver. |
| Repaso y diagnóstico básico | Gratis | Aclarar conceptos conocidos y entender errores. |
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

## Garantías de asistencia ([D-116](../07-audit/decision-log.md#d-116), [D-117](../07-audit/decision-log.md#d-117))

- Las memorias esenciales se obtienen por progreso y Fragmentos, nunca por compra. Los Fragmentos no se consumen. Se puede alcanzar cualquier final con cero Tokens disponibles si se cumplen sus demás requisitos.
- El diagnóstico gratuito explica por qué una operación falló. Una revisión avanzada puede proponer una estrategia y sí tiene costo. En Mastery solo se ofrecen pistas; en contención rigen las [limitaciones narrativas](../01-narrative/navi.md).
- Si NAVI reconoce un error escrito por diseño en su respuesta, la intervención pagada se reembolsa **una sola vez**, por el valor efectivamente cobrado. No cuentan cambios del jugador, resultados indeseados de código válido ni mensajes no solicitados de NULL. El [backup](recovery.md) conserva la transacción.
- La slice prueba solo pistas, no generación paga ni recuerdos comprables. Los costos generales se ajustan tras las pruebas (G-09).
