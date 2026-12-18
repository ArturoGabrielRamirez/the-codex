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

## Pendientes del panel de luz

`PROPUESTA`. El panel de luz de S0 cubre solo lo que pidió el frente de código (contrato, entidad, `On`/`Off` y velo oscuro). Estas piezas de la [primera creación](vertical-slice-spec.md#la-primera-creación-d-114-d-125) y de la [pista para volver](vertical-slice-spec.md#una-pista-para-volver-d-126) quedan para cuando el plan llegue a la **Integración**:

| Pendiente | Depende de |
|---|---|
| Revelar el panel con el Scanner: hoy se ve desde el inicio | Scanner (S3) |
| Reiniciar la práctica o descansar en el santuario: hoy el estado no vuelve a `Off` | Santuario, muerte y reaparición (S0) |
| Registrar la primera creación en el Codex al encenderse y señalar el regreso al riesgo normal | Codex mínimo |
| Inscripción `SIGN_01` que la luz revela y marca local del secreto ([D-126](../07-audit/decision-log.md)) | Parser y Scanner |
| Zona segura definida, posición final del panel y arte definitivo | Mapa de las dos pantallas; [guía de estilo](../00-overview/art-style-guide.md) |
| Luz real en vez del velo plano, si se quiere | Simulación (S1) |
| Decidir si `ControlPressed` se procesa con la simulación en pausa: hoy sí | — |

## Pendiente: escala de la ventana

`PROPUESTA`. Con la ventana maximizada o en pantalla completa, la escena de S0 queda en su tamaño original (960×540) centrada sobre fondo gris, y el panel del Hacker Mode se pega al borde de la ventana en vez de a la sala. No estaba diseñado: la cámara usa 1 unidad por píxel y la ventana se fija en 960×540 (`resizable: false`).

Arreglo previsto, un PARCHE: cámara de escala fija, con factor entero y franjas negras, y que la interfaz siga ese área. Conviene hacerlo **después** de definir la resolución base en S1 ([Q-16](../07-audit/open-questions.md)), para no hacerlo dos veces.

## Pendiente: arte que falta y cuándo evaluar herramientas

`PROPUESTA`. Para la slice hacen falta pocos sprites, y varios tienen base libre. Qué hay y qué falta ([guía de estilo](../00-overview/art-style-guide.md), [D-135](../07-audit/decision-log.md#d-135)):

| Elemento | Estado |
|---|---|
| Jugador | Boceto de 20×32 px con parado y caminar. Faltan saltar, golpe recibido, muerte y descansar; pulirlo a mano |
| Naranjoso | Base CC0 de 32×32 (`Sprite Pack 6`, `4 - Orange`) ya con idle, caminar y golpe. Falta pasarlo a la paleta y dibujar la mordida |
| Mímico | Sin base: diseñarlo |
| NAVI | Sin identidad visual ([art-direction](../00-overview/art-direction.md)) |
| Santuario, panel de luz, estanque, pared con compuerta, andamio e inscripción `SIGN_01` | Provisorios o sin hacer: depende del mapa de las dos pantallas |
| Esqueleto y zombie | Quedan fuera de la slice; el esqueleto tiene base CC0 de 32×32 para después |

**Cuándo decidir sobre herramientas de IA para sprites:** al empezar la Integración, cuando se sepa cuántos sprites faltan de verdad. Hasta entonces no se paga ni se crea ninguna cuenta. Antes de elegir una:
1. Leer la licencia de lo generado y cómo se declara en Steam ([team-plan](team-plan.md#arte-con-ia)).
2. Probar el nivel gratuito, si existe.
3. Elegir una sola y que los dos estén de acuerdo.

Candidatas revisadas, sin probar: Aseprite AI Artist (MIT, requiere Aseprite) y SpriteCook (créditos; términos sin leer). El resto de las que aparecieron no se pudo verificar.

