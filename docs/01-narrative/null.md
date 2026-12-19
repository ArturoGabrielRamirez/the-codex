# NULL — antagonista

> Estado: `PROPUESTA` · Fuentes: [00 §8], [01 §5, §6], [04 §4, §5]

## Filosofía

> **"Why learn to create when I can create everything for you?"**

NULL considera que la intervención humana es **lenta, imperfecta y prescindible**. No destruye por destruir: quiere imponer una **solución total**, un mundo optimizado donde nadie necesite comprender ni crear. Busca **controlar** el mundo y volver innecesaria la intervención humana.

**Su amenaza es la dependencia y la pérdida de agencia.** Puede ofrecer un mundo perfectamente funcional donde el jugador ya no tiene motivos para comprenderlo.

## Capacidades (como fuerza del juego)

1. Corromper nodos y estructuras.
2. Modificar reglas visuales y capas del escenario.
3. Inyectar lógica en mecanismos o enemigos.
4. Alterar condiciones de puertas y máquinas.
5. Cambiar propiedades de plataformas o proyectiles mediante sistemas del juego.
6. Reescribir escenarios y alterar el entorno en tiempo real.
7. **Ofrecer soluciones instantáneas que ocultan sus costos** (atajos seductores que resuelven un problema inmediato a costa de agencia o control).

<a id="personalidad-e-inteligencia"></a>

## Personalidad e inteligencia ([D-056](../07-audit/decision-log.md#d-056))

NULL **no es tonto**: es una IA astuta y **planificadora**, al estilo de las grandes IA villanas del cine. Llamativo, se impone, y no es fácil adivinar cómo ganarle.

Cómo se traduce en sistemas (adaptación decidida en [D-071](../07-audit/decision-log.md#d-071)):

| Rasgo | Mecánica |
|---|---|
| **Aprende de vos** | NULL registra tus rutas favoritas (¿siempre ácido?, ¿siempre `setProperty`?) y en tramos siguientes elige variantes de plantillas que **las contrarrestan** (paredes resistentes al ácido, propiedades selladas). Nunca elimina todas las rutas. Combate la estrategia dominante ([R-10](../07-audit/game-breaking-risks.md#r-10)) |
| **Planifica a largo plazo** | Lo que hace en un mundo se paga después: un script que dejó en World 1 se activa en World 3; una oferta aceptada vuelve como problema mayor |
| **Se anticipa** | Pone trampas donde sabe que vas a ir (la ruta obvia antes del santuario, nunca en la zona segura) |
| **Manipula** | Ofertas inteligentes y oportunas; suplanta a NAVI; tiene parte de razón y lo usa |
| **Reconoce el dominio** | Elige variantes ante soluciones exitosas repetidas. Puede aludir a un miedo, pero las muertes nunca aumentan la frecuencia o dificultad de ese peligro ([D-115](../07-audit/decision-log.md#d-115)). |
| **Presencia** | Interrumpe la pantalla, habla en momentos clave, deja firmas en el código que inspeccionás |

Límite: NULL es inteligente **dentro de las reglas del juego**. Nunca hace trampa con el motor, nunca crea salas sin solución ([R-40](../07-audit/game-breaking-risks.md#r-40)).

## Rol estructural

- Jefe final de **World 4 — The Synthesis**: combina estructura, apariencia y lógica para reescribir las reglas del escenario ([bosses.md](bosses.md)).
- Al final de W3 confronta a NAVI ([D-122](../07-audit/decision-log.md#d-122)). En W4, tras la prueba de síntesis, el enfrentamiento habilita [Root Access](../03-systems/hacker-mode.md) sobre sus puntos de intervención ([D-076](../07-audit/decision-log.md#d-076), [D-123](../07-audit/decision-log.md#d-123)).

## Origen

NULL fue **GATION**, la otra mitad de NAVIGATION; se corrompió tanto que borró su propio nombre ([D-051](../07-audit/decision-log.md#d-051), [story](story.md)).

## Lección que encarna

El jugador debe descubrir que **la autonomía no consiste en rechazar toda asistencia, sino en comprender, evaluar y dirigir las herramientas.**

## Mecánicas de NULL

<a id="ofertas"></a>

### Ofertas ([D-040](../07-audit/decision-log.md#d-040))

- Aparecen en **momentos de frustración** (varias muertes, mucho tiempo trabado).
- Si se aceptan: NULL resuelve el problema, pero el objeto/zona queda **bajo su control** (inspeccionable, con edición ordinaria bloqueada hasta su recuperación, [D-115](../07-audit/decision-log.md#d-115)) y sube el medidor de **corrupción**, que afecta el final.
- Las zonas de NULL **se pueden recuperar** ([D-042](../07-audit/decision-log.md#d-042)) por dos vías:
  1. **Revertir**: inspeccionar qué cambió NULL (estructura, estilos, scripts) y deshacerlo a mano.
  2. **Purgar**: Energy + antivirus (X5).
- NULL **nunca es barato**: recuperar cuesta más que haber resuelto el problema, y la corrupción **no baja del todo** (queda una marca para el final).
- La deuda persiste aunque el tramo se regenere ([RP-9](../03-systems/runs-and-death.md#reglas-globales-de-reaparición)).

### Bugs de compilación

Idea del diseñador: cuando una compilación/ejecución falla, el error crea un **bug** en el mundo. Según la situación:
- aparecen uno o varios **virus físicos** frente al jugador que hay que eliminar ahí mismo, o
- se genera una **situación caótica** (algo se rompe, se inunda, una máquina se descontrola) que se resuelve en el momento o más adelante.

Reglas decididas ([D-041](../07-audit/decision-log.md#d-041)), que resuelven el choque con experimentar sin castigo ([C-19](../07-audit/contradictions.md#c-19)):

| Regla | Por qué |
|---|---|
| Los errores de **sintaxis** nunca generan bugs (el editor los marca antes de ejecutar) | Equivocarse escribiendo es parte de aprender |
| Solo generan bugs los **errores de ejecución** en **zonas con influencia de NULL** (corrupción alta, terminales infectadas) | Es NULL quien aprovecha el error: coherente con la historia |
| Nunca durante la fase **Experimentation** ni en salas de práctica | No castigar el probar |
| Los virus creados por bugs **no dan Energy** | Evita farmear errores a propósito ([R-32](../07-audit/game-breaking-risks.md#r-32)) |
| La gravedad escala con el mundo y con la corrupción | Un bug en W1 es un Glitchling; en W4 puede ser caos |

## NULL se hace pasar por NAVI

> `FIRME` ([D-050](../07-audit/decision-log.md#d-050), [D-055](../07-audit/decision-log.md#d-055))

De a ratos NULL **imita a NAVI**: le habla al jugador como si fuera ella y le da **código incorrecto** o consejos dañinos. Pero **se delata**.

### Señales delatoras (siempre en la *voz*, nunca solo en el código)

| Señal | Ejemplo |
|---|---|
| Nombre mal escrito | Firma "NAV1" o "NAVl"; o firma con **letras que NAVI todavía no recuperó** ([D-058](../07-audit/decision-log.md#d-058)) |
| Tono | Más frío, imperativo, sin humor ni sarcasmo |
| Palabras | Llama al jugador distinto ("usuario" en vez de su nombre/apodo); nunca dice "revisalo antes" |
| Ofertas raras | Propone **ejecutar sin mostrar el código**, saltear la inspección o "confiá en mí" — algo que NAVI nunca haría |
| Interfaz | Un glitch en el retrato, un color levemente distinto en el globo de diálogo (nunca solo el color: accesibilidad) |
| **Flashes** ([D-055](../07-audit/decision-log.md#d-055)) | 1 o 2 pantallazos muy rápidos y poco obvios. Respetan límites de fotosensibilidad y se pueden desactivar ([R-41](../07-audit/game-breaking-risks.md#r-41)) |
| Inspeccionable | **El mensaje mismo es un objeto**: en Hacker Mode se puede inspeccionar y ver el `sender` real |

### Reglas (decididas, [D-055](../07-audit/decision-log.md#d-055))

| Regla | Por qué |
|---|---|
| Las señales están en **cómo habla**, no en errores del código; los errores de código de NAVI ([D-006](../07-audit/decision-log.md#d-006)) existen pero ella habla normal y los reconoce si le preguntás | Si un typo en el código fuera la señal, se confunde con los errores honestos de NAVI ([C-20](../07-audit/contradictions.md#c-20)) |
| NULL **nunca** suplanta una respuesta que el jugador **pagó con Tokens**: solo aparece en mensajes **no pedidos** | Pagar y recibir sabotaje se siente injusto ([R-36](../07-audit/game-breaking-risks.md#r-36)) |
| Siempre hay **al menos dos señales** en cada suplantación, y el mensaje es **inspeccionable** | Que sea detectable con atención, no por adivinanza |
| No aparece en World 0 ni al inicio de World 1; frecuencia creciente | Primero hay que conocer bien a NAVI para notar la diferencia |
| Ejecutar código de un falso NAVI puede generar un **bug** o subir la corrupción, nunca un softlock | Consecuencia que enseña, no que bloquea |
| Detectar la suplantación (inspeccionar el mensaje o rechazarlo) da un pequeño premio (entrada de Codex, Discovery) | Premiar el criterio |
| Momento narrativo fuerte: cuando NAVI no está disponible ([D-048](../07-audit/decision-log.md#d-048)) llega "un mensaje de NAVI"… | Tensión máxima, pero solo fuera de los Mastery ([R-37](../07-audit/game-breaking-risks.md#r-37)) |

Lección: **verificar la fuente antes de ejecutar código ajeno**. Es una habilidad real de programación (y de seguridad).

### Límites de la intervención ([D-071](../07-audit/decision-log.md#d-071), [D-115](../07-audit/decision-log.md#d-115), [D-123](../07-audit/decision-log.md#d-123))

Las variantes adaptativas tienen tope por tramo, se validan con las herramientas actuales y dejan siempre una salida. No hay adaptación, ofertas de resolución ni suplantaciones en Mastery. El diagnóstico de una zona tomada identifica qué cambió. La vía de reversión permite corregir solo esos cambios antes de devolver la edición ordinaria. Restaurar el backup no anula el pacto ni la marca residual.

## Observaciones del Archivo

`PROPUESTA` [Q-119](../07-audit/open-questions.md#q-119) para [The Way Home](../04-content/quests/the-way-home.md), fuera de la slice. Al consolidar la salida registrar como máximo una observación por encuentro. Antes de salir, restaurar o morir descarta la candidata. Golpes, rearmados, revisitas y reintentos no multiplican el registro. Un éxito aporta evidencia, no garantiza un contraataque inmediato.

| Acción confirmada | Qué podría aprender NULL | Huella en un tramo posterior |
|---|---|---|
| Eliminar mediante la corriente | El jugador usa el canal para aislar criaturas. | Una pasarela elevada con la firma de NULL pone al próximo individuo fuera de la corriente. Sigue habiendo cobertura. |
| Reparar la reacción | El jugador identifica la señal de visión. | Dos mecanismos parecidos llevan la firma de NULL. Inspeccionarlos revela cuál recibe visión y cuál solo proximidad. No se deshace la reparación anterior. |
| Evadir | Conservar solo la preferencia de ruta, sin contar muerte ni reparación. | Si se repite el recorrido, una marca de NULL anticipa un cambio de cobertura. Sigue habiendo paso manual. |

Solo elegir variantes posteriores validadas, dentro del mismo tope de [D-071](../07-audit/decision-log.md#d-071) y ante estrategias exitosas repetidas ([D-115](../07-audit/decision-log.md#d-115)). Nunca intervenir en Mastery. Las tres rutas suman **cero corrupción por sí mismas**: aceptar una oferta es un hecho distinto. La incidencia en el epílogo y la persistencia de la reparación quedan abiertas.
