# Reglas de diseño de niveles

> Estado: `FIRME` ([D-094](../07-audit/decision-log.md#d-094), [D-091](../07-audit/decision-log.md#d-091), [D-093](../07-audit/decision-log.md#d-093)) · Ganchos fijos `FIRME` ([D-095](../07-audit/decision-log.md#d-095))

## Las tres reglas

Todo tramo, sala y plantilla debe cumplir:

| # | Regla | Qué significa |
|---|---|---|
| **N-1** | **Resoluble con lo aprendido** | Siempre hay desafíos que el jugador puede resolver con los conceptos, herramientas y habilidades que ya tiene |
| **N-2** | **Algo para volver** | Hay cosas que **todavía no** se pueden resolver: elementos dormidos, puertas con `???`, cofres sellados. Se resuelven en etapas posteriores ([D-008](../07-audit/decision-log.md#d-008)) |
| **N-3** | **Siempre hay salida** | Ninguna sala deja al jugador encerrado: siempre existe al menos una forma de avanzar o salir con lo que tiene **en ese momento** |

## Cómo se garantizan

| Regla | Garantía técnica |
|---|---|
| N-1 | Cada plantilla declara los **conceptos y habilidades que requiere**; el generador solo la usa si el jugador ya los tiene ([D-091](../07-audit/decision-log.md#d-091)) |
| N-2 | Las plantillas pueden tener **ganchos de retorno**: elementos que requieren conceptos futuros, marcados con `???` al inspeccionarlos ([D-090](../07-audit/decision-log.md#d-090)) |
| N-3 | El validador del generador comprueba que exista **un camino de salida** con el set actual de conceptos y habilidades. Además: backup de sala ([D-016](../07-audit/decision-log.md#d-016)) y objetos `Protected` impiden destruir la salida. Las variantes que elige NULL también pasan este validador ([D-071](../07-audit/decision-log.md#d-071)). Si la salida exige **construir** algo, cuesta como máximo la Energy base, y siempre hay camino de vuelta al último santuario (que recarga hasta la base) o una fuente en la sala ([D-104](../07-audit/decision-log.md#d-104)) |

## Tipos de nivel dentro de un mundo

Mezcla de salas por tramo (propuesta):

| Tipo | Qué tiene | Mide dominio ([D-083](../07-audit/decision-log.md#d-083)) |
|---|---|---|
| Plataformas puras | Movimiento, salto, ritmo | No |
| Plataformas con monstruos | Criaturas del [bestiario](../01-narrative/bestiary.md) | Solo si se resuelve con el concepto |
| Mecanismo | Puertas, compuertas, terminales | Sí, poco |
| Repaso | Predicciones y mecanismos; quizzes solo opcionales ([D-119](../07-audit/decision-log.md#d-119)) | Sí, poco |
| Material | Agua, calor, ácido, fuego | Si interviene código |
| Challenge | Concepto en contexto nuevo | Sí, medio |
| Santuario | Descanso (recarga Energy hasta la base), guardar, caja segura | — |
| Nodo de recarga (ocasional) | Fuente de Energy que se rellena despacio hasta un tope chico ([D-104](../07-audit/decision-log.md#d-104)) | — |
| Mastery | Prueba final del mundo | Sí, mucho |

## Riesgo según la situación ([D-114](../07-audit/decision-log.md#d-114))

Introducir una herramienta en un entorno seguro con reintento libre. Avisar antes de volver al riesgo normal de exploración. Reservar la presión alta para problemas conocidos o zonas corruptas señalizadas. Antes de una prueba, permitir reintentar sin repetir el tramo ([santuarios](../03-systems/runs-and-death.md)).

## Progresión de quests por mundo

- Tras el panel de práctica obligatorio, la pared de la primera sala de World 1 se resuelve con HTML, materiales o física ([D-093](../07-audit/decision-log.md#d-093), [D-125](../07-audit/decision-log.md#d-125)).
- **Unbreakable Floor** (HTML + CSS + JS + materiales) es una quest de **World 3**.

## Choque con la regeneración ([R-49](../07-audit/game-breaking-risks.md#r-49))

Como cada visita **regenera** el mundo ([RP-5](../03-systems/runs-and-death.md#reglas-globales-de-reaparición)), lo que el jugador vio y quiere volver a resolver (N-2) podría **no existir** en la próxima versión del tramo. Decisión ([D-095](../07-audit/decision-log.md#d-095)):

- Los ganchos de retorno importantes (elementos dormidos que dan Fragmentos, puertas del Modelo, secretos) son **nodos fijos** de la plantilla del mundo: aparecen en **todas** las generaciones, en el mismo lugar del sitemap.
- Lo que varía es el camino hasta ellos, no su existencia.
- El mapa marca los ganchos ya vistos (y T7, las pistas de NAVI, marca los no vistos).

La primera marca `???` se registra en W1 ([D-126](../07-audit/decision-log.md#d-126)); no forma parte de la validación de salida. Los atajos requieren ambos extremos descubiertos y las pruebas intermedias superadas ([D-113](../07-audit/decision-log.md#d-113)).
