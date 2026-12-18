# Roadmap de prototipado

> Alcance `FIRME` (D-078, D-082, D-093, D-128). Secuencia técnica `PROPUESTA`. Sustituye el orden histórico de [05 §13] para esta prueba.

Usar [dos frentes de trabajo](team-plan.md) y los límites de la [especificación](vertical-slice-spec.md). Los identificadores S0–S3 en este plan nombran pruebas técnicas, no las rutas de la pared.

| Paso | Qué construir | Cómo saber si se puede pasar al siguiente |
|---|---|---|
| S0, juntos | Plataforma 2D mínima en Rust con Bevy candidato, entrada, pausa y contrato común. Arte provisional. | Seleccionar un objeto pausa la escena. Cerrar el editor devuelve el control sin ejecutar acciones accidentales. |
| S1, Arturo | Movimiento, objetos rígidos y grilla de agua, fuego y humo. Medir escala y rendimiento (Q-16). | El agua impide que la madera arda; al secarse puede arder. El humo cambia la visibilidad. Registrar FPS y resolución. |
| S3, Horacio, en paralelo a S1 | Scanner (incluye elegir qué objeto inspeccionar y resaltarlo con un contorno: la selección que quedó fuera de S0), HTML mínimo, `button` y `div` con y sin material. Solo la parte HTML de S3. | Crear un botón, observar un `id` incorrecto, corregirlo y accionar el panel del mundo de Arturo. |
| Integración | W0 con Mímico y santuario; W1 con luz, secreto, Naranjoso y pared. | Las cuatro rutas funcionan; reintentar no duplica premios, no borra la N y no exige Tokens. |
| Playtest | Observar al menos cinco partidas sin guiar la ruta. | Revisar [V-1 a V-10](validation-metrics.md) y decidir qué ajustar. |

Avance de S3: la primera pieza, el Scanner ([D-136](../07-audit/decision-log.md#d-136)), y la segunda, el editor de HTML con el `button` ([D-137](../07-audit/decision-log.md#d-137)), están hechas: se puede crear un botón, observar un `id` incorrecto (`NoEffect`), corregirlo y encender el panel de luz. La tercera pieza ([D-138](../07-audit/decision-log.md#d-138)) deja crear varios botones sin reemplazar y suma el `div` sin material (sin cuerpo, apilable). Falta el `div` con material (`data-material`), que depende de los materiales del frente de Arturo.

Hasta esa revisión no se hacen S2 (JS), el resto de S3 (CSS), generación completa, hub ni MVP. Registrar cambios de alcance en el [decision log](../07-audit/decision-log.md).

## Pendientes del panel de luz

`PROPUESTA`. El panel de luz de S0 cubre solo lo que pidió el frente de código (contrato, entidad, `On`/`Off` y velo oscuro). Estas piezas de la [primera creación](vertical-slice-spec.md#la-primera-creación-d-114-d-125) y de la [pista para volver](vertical-slice-spec.md#una-pista-para-volver-d-126) quedan para cuando el plan llegue a la **Integración**:

| Pendiente | Depende de |
|---|---|
| Revelar el panel con el Scanner: hoy se ve desde el inicio. La selección por cercanía ya existe ([D-136](../07-audit/decision-log.md#d-136)); falta que el panel esté oculto hasta ser escaneado | Scanner (S3) |
| Reiniciar la práctica o descansar en el santuario: hoy el estado no vuelve a `Off` | Santuario, muerte y reaparición (S0) |
| Registrar la primera creación en el Codex al encenderse y señalar el regreso al riesgo normal | Codex mínimo |
| Inscripción `SIGN_01` que la luz revela y marca local del secreto ([D-126](../07-audit/decision-log.md)) | Parser y Scanner |
| Zona segura definida, posición final del panel y arte definitivo | Mapa de las dos pantallas; [guía de estilo](../00-overview/art-style-guide.md) |
| Luz real en vez del velo plano, si se quiere | Simulación (S1) |
| Pistas del mundo para el `id` `light-btn`: hoy lo da la fila `escucha:` del panel ([D-139](../07-audit/decision-log.md#d-139)); más adelante pueden venir de NAVI o de inscripciones | Diálogos de NAVI o inscripciones |
| Decidir si `ControlPressed` se procesa con la simulación en pausa: hoy sí | — |


## Pendientes del editor de HTML

`PROPUESTA`. Lo que S3 deja fuera a propósito; se anota aquí para que no se pierda.

| Pendiente | Referencia |
|---|---|
| `div` con material (`data-material`): espera la definición de `Material` de Arturo | [D-138](../07-audit/decision-log.md#d-138) |
| Etiquetas `p` y `span` | [vertical-slice-spec](vertical-slice-spec.md), [editor-grammar](../05-technical/editor-grammar.md) |
| Modo bloques / completar, además de la escritura libre | [editor-grammar](../05-technical/editor-grammar.md) |
| Recoger, desarmar o borrar lo creado | [Q-124](../07-audit/open-questions.md#q-124) |
| Historial de líneas escritas (↑ ya no está libre: ver D-141) | [D-141](../07-audit/decision-log.md#d-141) |
| Energy real (recarga, tope por sala) | [D-137](../07-audit/decision-log.md#d-137) |
| Texto dentro del botón (hoy se ignora) y atributos sin efecto (`class`, `type`, `data-*`, que se admiten) | [D-137](../07-audit/decision-log.md#d-137) |
| Gravedad de los elementos creados | [I-10, I-11](../07-audit/ideas.md) |
| Tope de elementos creados | [Q-123](../07-audit/open-questions.md#q-123) |
| Etiqueta sin cerrar: ¿rechazo o autocierre? | [Q-122](../07-audit/open-questions.md) |
| CSS y JS en el editor | S2 (JS) y fase CSS posterior |
