# Simulación y materiales

> Estado: `PROPUESTA` · Fuentes: [00 §10, §14], [03 §1–§4, §11, §12], [05 §9, §12]

## Inspiración

**Noita**: materiales y partículas interactúan mediante **reglas locales composables** (el agua apaga fuego, el fuego calienta y consume materiales, el viento desplaza partículas, la electricidad se propaga por conductores…). La intención **no es copiar Noita**, sino adoptar la idea de un mundo con reglas locales que generan consecuencias.

El mundo no es una colección de objetos con animaciones predefinidas: es un conjunto de **reglas consistentes** que genera consecuencias **comprensibles** y, en ocasiones, **sorprendentes**.

## Enfoque decidido ([D-038](../07-audit/decision-log.md#d-038))

- **Todo es mutable a nivel objeto**: cualquier elemento en pantalla puede cambiar dimensión, forma, posición y propiedades, y es interactivo.
- **Celda a celda solo para lo puntual**: partículas, líquidos, gases, arena, fuego.
- Los objetos sólidos son **entidades rígidas** (no se destruyen píxel a píxel); se rompen por **piezas** o cambian de estado.
- No hace falta un motor aparte: la grilla de celdas es un sistema más dentro de Bevy. El spike **S1** mide cuánto se puede simular ([engine-evaluation](../05-technical/engine-evaluation.md)).

## Capas

| Capa | Contenido |
|---|---|
| **Physical World** | Sólidos, líquidos, gases, temperatura, combustión, electricidad, gravedad, fuerzas, corrosión y destrucción. |
| **Code World** (capa digital) | Nodos, estructuras, propiedades de presentación, eventos, scripts, datos, energía, corrupción, virus y APIs. |
| **Puente entre capas** | Máquinas, sensores y APIs permiten que la lógica digital influya en procesos físicos. |

La separación evita errores conceptuales: **CSS** puede cambiar la presentación de un objeto pero no reducir su dureza; **JavaScript** puede cambiar la dureza si el juego expone una API para ello.

## Materiales iniciales

El conjunto es **pequeño al principio** y crece a partir de reglas reutilizables. Cada material tiene propiedades y respuestas definidas; **no todos interactúan con todos**.

| Material / sistema | Capa (inferida) | Propiedades sugeridas | Interacciones de ejemplo |
|---|---|---|---|
| **Water** | Física | Estado líquido, temperatura, conductividad configurable. | Apaga fuego, se calienta, puede transportar electricidad si las reglas lo permiten. |
| **Fire** | Física | Temperatura, intensidad, propagación, consumo. | Calienta, quema materiales combustibles, genera humo. |
| **Sand** | Física | Granularidad, masa, fricción. | Se acumula, cae, puede mezclarse con agua. |
| **Acid** | Física | Corrosividad, cantidad, concentración. | Corroe ciertos materiales y puede abrir rutas. |
| **Smoke** | Física | Estado gaseoso, densidad, movimiento. | Se dispersa, puede bloquear visión o activar sensores. |
| **Electricity** | Física / puente | Carga, potencia, conductividad. | Se propaga por materiales conductores y activa mecanismos. |
| **Data** | Digital | Integridad, señal, tipo, destino. | Se transmite por conexiones y alimenta sistemas digitales. |
| **Corruption** | Digital | Nivel, propagación, resistencia. | Altera nodos, scripts o comportamientos. |
| **Energy** | Digital / puente | Cantidad, tipo, capacidad. | Alimenta máquinas y mecanismos. |
| **Virus** | Digital | Reglas de propagación, objetivo, mutación. | Contamina datos o scripts según compatibilidad. |

Materiales implícitos mencionados en ejemplos pero no listados: **Stone/Rock** (con `hardness`), **Wood** (combustible), **Wind** (fuerza).

## Interacciones emergentes de ejemplo

| Combinación | Resultado |
|---|---|
| Agua + fuego | El agua apaga o enfría el fuego; el agua aumenta su temperatura. |
| Fuego + madera | La madera arde, se consume y produce humo. |
| Agua + electricidad | La corriente puede propagarse si el modelo de conductividad lo permite. |
| Ácido + roca | La roca puede corroerse si el material es vulnerable. |
| Arena + agua | Sedimentos o cambios de comportamiento granular. |
| Datos + electricidad | La energía puede transmitir o activar señales. |
| Virus + datos | El virus contamina datos y modifica su integridad. |

## Principios de simulación y rendimiento

1. Comenzar con una **cuadrícula de celdas** y un conjunto pequeño de materiales.
2. Simular en detalle **solo regiones activas, visibles o modificadas recientemente**.
3. Usar **estructuras rígidas o reglas simplificadas** para lo que no necesita simulación granular.
4. **Separar estado lógico de estado visual**: el renderizado no es la fuente de verdad de la física.
5. **Reglas locales deterministas** siempre que sea posible.
6. **Registrar causas y eventos relevantes** para que el feedback explique por qué ocurrió algo.
7. El mundo debe reaccionar de forma **consistente y legible** para que el jugador pueda construir hipótesis.

## Reglas anti-exploit de simulación

| Regla | Decisión |
|---|---|
| **Reacciones en cadena** | Se detienen en los bordes de la sala, pierden fuerza con la distancia y tienen tope de entidades afectadas por segundo ([D-087](../07-audit/decision-log.md#d-087)) |
| **Región activa** | Solo se simula la sala actual y los bordes de las vecinas; al salir, la sala se congela tal cual y continúa al volver ([D-089](../07-audit/decision-log.md#d-089)) |

## Alcance MVP

La slice emplea piedra, madera, agua, arena, ceniza, fuego y humo; el bloque débil es un objeto de piedra ([D-181](../07-audit/decision-log.md#d-181)). El ácido queda para W3 con *Unbreakable Floor* ([D-093](../07-audit/decision-log.md#d-093)). El MVP está postergado ([D-128](../07-audit/decision-log.md#d-128)).

## Notas de auditoría / pendientes

- Lo digital (Data, Energy de máquinas, Corruption) vive en el **grafo de conexiones**; los virus son híbridos ([D-037](../07-audit/decision-log.md#d-037), [viruses](viruses.md)).
- Energy vs. Electricity vs. Tokens: definidos en [D-018](../07-audit/decision-log.md#d-018).
- Regiones activas: [D-089](../07-audit/decision-log.md#d-089). Reacciones en cadena: [D-087](../07-audit/decision-log.md#d-087). Softlocks: [D-016](../07-audit/decision-log.md#d-016), [D-094](../07-audit/decision-log.md#d-094).
- Verbos físicos, inventario y daño al jugador: [D-015](../07-audit/decision-log.md#d-015), [D-020](../07-audit/decision-log.md#d-020).
- 🟡 Matriz completa con unidades: borrador en [materials-matrix](materials-matrix.md).
- ⚠️ Tamaño de celda vs. tamaño de sprite/tile — resolución 320×180 fijada por [D-136](../07-audit/decision-log.md#d-136); la proporción celda/sprite queda abierta ([Q-16](../07-audit/open-questions.md#q-16)).
