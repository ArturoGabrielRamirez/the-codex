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

Hasta esa revisión no se hacen S2 (JS), el resto de S3 (CSS), generación completa, hub ni MVP. Registrar cambios de alcance en el [decision log](../07-audit/decision-log.md).
