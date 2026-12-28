# Roadmap de prototipado

> Alcance `FIRME` ([D-078](../07-audit/decision-log.md#d-078), [D-082](../07-audit/decision-log.md#d-082), [D-093](../07-audit/decision-log.md#d-093), [D-128](../07-audit/decision-log.md#d-128)) y fases `FIRME` ([D-159](../07-audit/decision-log.md#d-159)); criterios de paso `PROPUESTA` · Fuente: [05 §13].

Usar [dos frentes de trabajo](team-plan.md) y los límites de la [especificación](vertical-slice-spec.md). Los identificadores S0–S3 en este plan nombran pruebas técnicas, no las rutas de la pared.

Las fases son las del [team-plan](team-plan.md#fases) ([D-159](../07-audit/decision-log.md#d-159)); esta tabla da el criterio para pasar de una a la siguiente.

| Paso | Fase | Qué construir | Cómo saber si se puede pasar al siguiente |
|---|---|---|---|
| S0, juntos | 0 | Plataforma 2D mínima en Rust con Bevy candidato, entrada, pausa y contrato común. Arte provisional. | Seleccionar un objeto pausa la escena. Cerrar el editor devuelve el control sin ejecutar acciones accidentales. |
| S1, Arturo | 1 | Movimiento y grilla de agua, fuego y humo. Medir escala y rendimiento ([D-136](../07-audit/decision-log.md#d-136)). | El agua impide que la madera arda; al secarse puede arder. El humo cambia la visibilidad. Registrar FPS y resolución. |
| S3, Horacio, en paralelo a S1 | 1 | Scanner (incluye elegir qué objeto inspeccionar y resaltarlo con un contorno), HTML mínimo, `button` y `div` con y sin material. Solo la parte HTML de S3. | Crear un botón, observar un `id` incorrecto, corregirlo y accionar el panel del mundo de Arturo. |
| Integración: sistemas | 2 | Los sistemas de la [spec](vertical-slice-spec.md#sistemas-que-hay-que-construir): objetos rígidos con materiales, Mímico, Naranjoso, santuario, muerte, Energy, inventario; luz, secreto, listener de la compuerta, feedback y NAVI. | Todos los sistemas de la spec existen y se integran en `codex_game`; cada uno se prueba solo en la sala de pruebas. |
| Integración: armado | 3 | W0 con Mímico y santuario; W1 con luz, secreto, Naranjoso y pared. | Las cuatro rutas funcionan; reintentar no duplica premios, no borra la N y no exige Tokens. |
| Playtest | 4 | Observar al menos cinco partidas sin guiar la ruta. | Revisar [V-1 a V-10](validation-metrics.md) y decidir qué ajustar. |

Hasta la revisión del playtest no se hacen S2 (JS), el resto de S3 (CSS), generación completa, hub ni MVP. Registrar cambios de alcance en el [decision log](../07-audit/decision-log.md).

## Pendientes del panel de luz

`PROPUESTA`. El panel de luz tiene contrato, entidad, `On`/`Off` y velo oscuro; se revela con el Scanner ([D-153](../07-audit/decision-log.md#d-153)) o con el pulso de su botón ([D-174](../07-audit/decision-log.md#d-174)) y su encendido se registra en el Codex ([D-155](../07-audit/decision-log.md#d-155)). Faltan estas piezas de la [primera creación](vertical-slice-spec.md#la-primera-creación-d-114-d-125) y de la [pista para volver](vertical-slice-spec.md#una-pista-para-volver-d-126), que son de la **fase 2**:

| Pendiente | Depende de |
|---|---|
| Al reiniciar la práctica o descansar en el santuario, decidir si el panel vuelve a `Off` y a ocultarse: hoy conserva su estado y sigue revelado | [Q-134](../07-audit/open-questions.md#q-134), con Arturo |
| Señalar el regreso al riesgo normal después de la primera creación | Feedback y NAVI |
| Posición, material y arte definitivos de la inscripción `SIGN_01` ([D-158](../07-audit/decision-log.md#d-158)) | Mapa de las dos pantallas; [guía de estilo](../00-overview/art-style-guide.md) |
| Zona segura definida, posición final del panel y arte definitivo | Mapa de las dos pantallas; [guía de estilo](../00-overview/art-style-guide.md) |
| Luz real en vez del velo plano, si se quiere | Simulación (S1) |
| Pistas del mundo para el `id` `light-btn`: hoy lo da la fila `escucha:` del panel ([D-140](../07-audit/decision-log.md#d-140)); más adelante pueden venir de NAVI o de inscripciones | Diálogos de NAVI o inscripciones |
| Decidir si `ControlPressed` se procesa con la simulación en pausa: hoy sí | — |

## Pendiente: arte que falta y cuándo evaluar herramientas

`PROPUESTA`. Para la slice hacen falta pocos sprites, y varios tienen base libre. Qué hay y qué falta ([guía de estilo](../00-overview/art-style-guide.md), [D-135](../07-audit/decision-log.md#d-135)):

| Elemento | Estado |
|---|---|
| Jugador | Boceto de 20×32 px con parado y caminar. Faltan saltar, golpe recibido, muerte y descansar; pulirlo a mano |
| Naranjoso | Base CC0 de 32×32 (`Sprite Pack 6`, `4 - Orange`) ya con idle, caminar y golpe. Falta pasarlo a la paleta; su ataque es la patada ([D-178](../07-audit/decision-log.md#d-178)) |
| Mímico | Sin base: diseñarlo |
| NAVI | Retrato provisorio de 8×8 en el globo ([art-pending](../00-overview/art-pending.md)); falta la identidad visual definitiva ([art-direction](../00-overview/art-direction.md)) |
| Santuario, panel de luz, estanque, pared con compuerta, andamio e inscripción `SIGN_01` | Provisorios o sin hacer: depende del mapa de las dos pantallas |
| Esqueleto y zombie | Quedan fuera de la slice; el esqueleto tiene base CC0 de 32×32 para después |

**Cuándo decidir sobre herramientas de IA para sprites:** al empezar la fase 3, cuando se sepa cuántos sprites faltan de verdad. Hasta entonces no se paga ni se crea ninguna cuenta. Antes de elegir una:
1. Leer la licencia de lo generado y cómo se declara en Steam ([team-plan](team-plan.md#arte-con-ia)).
2. Probar el nivel gratuito, si existe.
3. Elegir una sola y que los dos estén de acuerdo.

Candidatas revisadas, sin probar: Aseprite AI Artist (MIT, requiere Aseprite) y SpriteCook (créditos; términos sin leer). El resto de las que aparecieron no se pudo verificar.


## Pendientes del editor de HTML

`PROPUESTA`. Lo que el editor todavía no tiene.

| Pendiente | Referencia |
|---|---|
| `div` con `data-material` de piedra y de ceniza, que entran en la slice ([D-182](../07-audit/decision-log.md#d-182), [D-183](../07-audit/decision-log.md#d-183)); metal y vidrio, después (la **madera** ya se crea, [D-175](../07-audit/decision-log.md#d-175); agua y arena ya se derraman, [D-147](../07-audit/decision-log.md#d-147)) | [D-139](../07-audit/decision-log.md#d-139) |
| Etiquetas `p` y `span` | [vertical-slice-spec](vertical-slice-spec.md), [editor-grammar](../05-technical/editor-grammar.md) |
| Modo bloques / completar, además de la escritura libre | [editor-grammar](../05-technical/editor-grammar.md) |
| Recoger, desarmar o borrar lo creado (se decide con Arturo) | [Q-124](../07-audit/open-questions.md#q-124) |
| Historial de líneas escritas (↑ y ↓ eligen objeto, [D-142](../07-audit/decision-log.md#d-142)) | [D-142](../07-audit/decision-log.md#d-142) |
| Energy: tope por sala y recarga fuera del santuario (comida, bayas) | [D-138](../07-audit/decision-log.md#d-138) |
| Texto dentro del botón (hoy se ignora) y atributos sin efecto (`class`, `type`, `data-*`, que se admiten) | [D-138](../07-audit/decision-log.md#d-138) |
| Tope de elementos creados (por ahora sin tope) | [D-145](../07-audit/decision-log.md#d-145) |
| CSS y JS en el editor | S2 (JS) y fase CSS posterior |
