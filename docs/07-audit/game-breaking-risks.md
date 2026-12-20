# Riesgos que rompen el juego

> Cosas que, tal como están descritas, harían "explotar" el juego: exploits, softlocks, estrategias dominantes o colapso de la propuesta pedagógica. Cada riesgo trae una mitigación sugerida (no decidida).

## Riesgos ya identificados en las fuentes

| Fuente | Riesgo | Control propuesto en la fuente |
|---|---|---|
| [00 §16] | Libertad aparente falsa | Aceptar múltiples soluciones |
| [00 §16], [03 §12] | Simulación impredecible / resultados opacos | Reglas consistentes, inspección, historial de eventos, diagnósticos |
| [00 §16] | Barrera de sintaxis temprana | Complejidad por capas |
| [00 §16] | NAVI resuelve todo | Preservar agencia |
| [00 §16], [03 §12] | Ficción que enseña conceptos incorrectos / confusión CSS-física | Subsistemas separados |
| [00 §16], [05 §12] | MVP que simula demasiado / simulación costosa | Sistema pequeño composable; regiones activas |
| [03 §12] | Explosión combinatoria | Pocas propiedades y reglas, pero composables |
| [03 §12] | Exploits que rompen el nivel | **Evaluar el objetivo y preservar consecuencias** en lugar de bloquear |
| [03 §12] | Sobrecarga cognitiva | Herramientas por etapas, vistas simplificadas |
| [05 §12] | Intérprete completo demasiado costoso | Subconjunto ampliable |
| [05 §12] | Libertad total trivializa desafíos | Diseñar objetivos y consecuencias |
| [05 §12] | IA genera soluciones no soportadas | NAVI usa la misma API |

## Riesgos nuevos detectados en la auditoría

<a id="r-01"></a>
### R-01 ✅ Mitigado → [D-012](../07-audit/decision-log.md#d-012) — 🔴 `setProperty` sin restricciones = modo dios

`wall.setProperty("hardness", 0)` es el ejemplo canónico. Si el patrón es general:
- `player.setProperty("gravity", 0)` → vuela, ignora todo el plataformeo.
- `boss.setProperty("health", 0)` → jefes triviales.
- `door.setProperty("state", "open")` → todas las puertas del juego.
- Un loop sobre todas las paredes con `hardness: 0`.

**Mitigación**: matriz de permisos por propiedad (lectura / escritura / rango / nivel de acceso / costo); propiedades **selladas**; escribir requiere que el objeto tenga capacidad `Scriptable` o un puerto expuesto; cada escritura cuesta **Energy** del jugador proporcional al cambio. → [Q-08](open-questions.md#q-08)

<a id="r-02"></a>
### R-02 ✅ Mitigado → [D-086](../07-audit/decision-log.md#d-086) — 🔴 Objetivos de quest escribibles

Si *Intelligent Gate* se evalúa como `gate.open === true` y `open` es escribible, el jugador salta el condicional. **Mitigación**: los objetivos se evalúan sobre **hechos del mundo no escribibles** (el jugador está en la zona X; el objeto Y está en el receptor Z), no sobre flags; o el estado de la puerta es **derivado** (calculado desde sus entradas), nunca asignable.

<a id="r-03"></a>
### R-03 ✅ Mitigado → [D-086](../07-audit/decision-log.md#d-086) — 🔴 El jugador se auto-modifica

Velocidad, salto, gravedad, colisión, salud del propio personaje. **Mitigación**: el jugador es entidad protegida; solo expone propiedades seguras vía upgrades explícitos (o nunca).

<a id="r-04"></a>
### R-04 ✅ Mitigado → [D-012](../07-audit/decision-log.md#d-012) — 🟠 Selección masiva y a distancia

`* { display: none }`, `querySelectorAll("*")`, `world.getObject()` de un objeto en otra sala. Borra o altera el mundo entero. **Mitigación**: alcance = sala actual / radio / línea de visión / objetos escaneados; límite de entidades afectadas por operación; costo por entidad.

<a id="r-05"></a>
### R-05 ✅ Mitigado → [D-088](../07-audit/decision-log.md#d-088) — 🟠 Duplicación de recursos

HTML permite "duplicar estructuras" [00 §6]. Duplicar una celda de energía, un ítem, un contenedor con ácido, o una llave. **Mitigación**: regla de conservación — duplicar estructura **no** duplica materia ni recursos (el clon es "vacío" o "holográfico"), o duplicar cuesta el equivalente.

<a id="r-06"></a>
### R-06 ✅ Mitigado → [D-028](../07-audit/decision-log.md#d-028) (Tokens una sola vez) — 🟠 Token farming

Si hay puzzles/zonas repetibles o recompensas re-obtenibles al hacer backtracking, Tokens infinitos → NAVI ilimitada. Si NAVI resuelve un puzzle que **otorga** Tokens, puede ser ganancia neta. **Mitigación**: recompensas únicas por quest/descubrimiento; la recompensa de una quest resuelta por NAVI se reduce; cap de Tokens.

<a id="r-07"></a>
### R-07 🟡 Parcial → [D-075](../07-audit/decision-log.md#d-075) (el código vive solo en su sala) — 🟠 Automatización persistente (bots)

`setInterval` que funciona para siempre: granjas de recursos, torretas automáticas contra enemigos, "jugar solo". **Mitigación**: scripts ligados a la sala (se detienen al salir), costo continuo de Energy por script activo, máximo de scripts activos.

<a id="r-08"></a>
### R-08 ✅ Mitigado → [D-087](../07-audit/decision-log.md#d-087) — 🟠 Reacciones en cadena sin límite

Fuego, virus, corrupción y ácido se propagan. Un incendio puede quemar el mapa entero; un virus puede infectar todos los scripts del juego (incluidos los críticos). **Mitigación**: decaimiento y combustible finito; barreras incombustibles en bordes de sala; propagación digital solo por conexiones explícitas; tope de celdas activas.

<a id="r-09"></a>
### R-09 ✅ Mitigado → [D-016](../07-audit/decision-log.md#d-016) — 🔴 Softlocks por destrucción o bloqueo

Quemar el único puente, corroer la terminal, inundar la sala, borrar el nodo que abre la salida, dejar el ácido en el lugar equivocado. **Mitigación** (combinables): objetos críticos con flag `Protected`; reset de sala (diegético: "restaurar desde backup"); snapshots al entrar a la sala; siempre una salida indestructible. → [Q-11](open-questions.md#q-11)

<a id="r-10"></a>
### R-10 ✅ Mitigado → [D-017](../07-audit/decision-log.md#d-017), [D-071](../07-audit/decision-log.md#d-071) — 🟠 Estrategia dominante

Si el ácido (o `setProperty`, o NAVI) resuelve todo, el jugador deja de aprender lo nuevo: aprende un truco y lo repite. **Mitigación**: cada mundo tiene obstáculos donde la herramienta del mundo es la **más eficiente** (no la única); materiales escasos/no transportables; materiales inmunes (roca anti-ácido) que obligan a variar; *gates* de conocimiento en Mastery. → [Q-12](open-questions.md#q-12)

<a id="r-11"></a>
### R-11 ✅ Mitigado → [D-006](../07-audit/decision-log.md#d-006), [D-036](../07-audit/decision-log.md#d-036) — 🟠 NAVI como solucionador universal

Ver [C-05](contradictions.md#c-05). Además, si NAVI es un **LLM real**: costo por uso, latencia, dependencia de conexión, alucinaciones fuera de la API, contenido inapropiado, imposible de balancear. **Mitigación**: NAVI autorada (árboles de pistas por quest) con plantillas; si se usa LLM, solo para explicar, nunca para ejecutar. → [Q-03](open-questions.md#q-03)

<a id="r-12"></a>
### R-12 ✅ Mitigado → [D-011](../07-audit/decision-log.md#d-011) — 🟠 CSS como bypass (si C-01 se resuelve permisivamente)

`width: 9999px` en un puente; `display: none` sobre un muro; `position: absolute` para sacar un obstáculo del camino; `transform: scale(0)`. **Mitigación**: solo entidades `LayoutBound` responden en colisión; rangos válidos por propiedad (`min-width`/`max-width` del propio contenedor como límite diegético); muros de materia no son `LayoutBound`.

<a id="r-13"></a>
### R-13 ✅ Mitigado → [D-089](../07-audit/decision-log.md#d-089) — 🟡 Exploits de regiones dormidas

Salir de la sala congela/reinicia una simulación (fuego, inundación) → el jugador lo usa para "resetear" peligros o duplicar reacciones. Ver [C-11](contradictions.md#c-11).

<a id="r-14"></a>
### R-14 🟡 Parcial → [D-085](../07-audit/decision-log.md#d-085) (faltan números del presupuesto) — 🟠 Código que cuelga el juego

`while(true){}`, recursión infinita, crear millones de nodos, timers de 0 ms. **Mitigación**: presupuesto de instrucciones por tick, límite de nodos creados, ejecución en worker con timeout; superar el presupuesto = `RuntimeError` con explicación.

<a id="r-15"></a>
### R-15 ✅ Mitigado → [D-076](../07-audit/decision-log.md#d-076) — 🟡 Root Access: o rompe todo o no sirve

Sin definición, o se vuelve un "desbloquear todo" o un adorno. Ver [G-12](gaps.md#g-12).

<a id="r-16"></a>
### R-16 ✅ Mitigado ([D-084](decision-log.md#d-084), feedback en 3 niveles configurables) — Feedback que revela la solución

"Unsupported: `hardness` solo puede modificarse con World API" le dice al jugador exactamente qué hacer. **Mitigación**: niveles de verbosidad del feedback (el detalle del diagnóstico es en sí una pista que cuesta Tokens o se desbloquea con inspección avanzada).

<a id="r-17"></a>
### R-17 ✅ Mitigado → [D-035](../07-audit/decision-log.md#d-035), [D-095](../07-audit/decision-log.md#d-095) — 🟡 Backtracking que trivializa zonas viejas

Volver a World 1 con JS permite resolver todo trivialmente (eso es deseable: "crecimiento"), pero si hay **recompensas** únicas en esas zonas (Tokens, Codex) se vuelven gratis; y si las zonas viejas tienen secretos que **requieren** herramientas posteriores, hay que diseñarlos explícitamente.

<a id="r-18"></a>
### R-18 ✅ Mitigado → [D-015](../07-audit/decision-log.md#d-015), [D-020](../07-audit/decision-log.md#d-020) — 🟠 Inventario modificable por código

La quest *Inventory* enseña arrays sobre el inventario. Si el array es escribible, `inventory.push("LLAVE_MAESTRA")` fabrica cualquier objeto. **Mitigación**: el inventario se expone como **copia de solo lectura**; agregar/quitar solo ocurre con acciones físicas. Ver [player](../03-systems/player.md#inventario).

<a id="r-19"></a>
### R-19 ✅ Mitigado → [D-023](../07-audit/decision-log.md#d-023), [D-026](../07-audit/decision-log.md#d-026) — 🟡 Morir como reset gratuito

Si morir restaura la sala, morir a propósito equivale a "restaurar backup" sin sus reglas (p. ej. conservando el inventario → duplicación). **Mitigación**: la muerte no altera el estado de la sala ni del inventario; solo reubica al jugador. Ver [recovery](../03-systems/recovery.md).

<a id="r-20"></a>
### R-20 ✅ Mitigado → [D-015](../07-audit/decision-log.md#d-015) — 🟡 Patadita como herramienta universal

Si "varias patadas" rompen algo, un jugador paciente patea todo durante minutos. **Mitigación**: solo objetos con `hardness` por debajo de un umbral muy bajo son pateables; el resto devuelve `NoEffect` desde la primera patada (feedback claro de que no sirve insistir).

<a id="r-21"></a>
### R-21 ✅ Mitigado → [D-088](../07-audit/decision-log.md#d-088) + conversiones con pérdida — 🟠 Conversiones de recursos en bucle

Si Electricity→Energy y Energy→Electricity existen sin pérdidas, un circuito cerrado genera Energy infinita. **Mitigación**: toda conversión **pierde** (p. ej. 2 de Electricity → 1 de Energy) y los cargadores tienen tope por visita. Nunca se fabrican Tokens. Ver [resources](../03-systems/resources.md).

<a id="r-22"></a>
### R-22 ✅ Mitigado → [D-024](../07-audit/decision-log.md#d-024), [D-064](../07-audit/decision-log.md#d-064) — 🟠 Farming de monstruos

Si los monstruitos dan Energy y reaparecen al salir y volver a la sala, el jugador puede generar Energy infinita (y con ella aplastar cualquier puzzle con `world.*`). **Mitigación** (combinables): no reaparecen, o reaparecen sin recompensa, o la recompensa decrece por sala; la Energy tiene máximo. → [Q-34](open-questions.md#q-34)

<a id="r-23"></a>
### R-23 ✅ Resuelto por diseño ([D-023](decision-log.md#d-023)) — Backup que devuelve lo perdido al morir

Restaurar backup devuelve el inventario de entrada a la sala. Si al morir se pierden objetos, morir + restaurar = no perder nada. **Mitigación**: morir actualiza el punto de restauración. Ver [recovery](../03-systems/recovery.md#interacción-con-la-muerte).

<a id="r-24"></a>
### R-24 ✅ Resuelto ([D-025](decision-log.md#d-025)) — Comida como Energy infinita

Si la comida es renovable (árboles que vuelven a dar fruta, una fuente de comida en una sala), equivale a un cargador sin tope. **Mitigación**: comida finita o con reaparición lenta y limitada; espacio de consumibles acotado ([D-020](decision-log.md#d-020)).

<a id="r-25"></a>
### R-25 ✅ Mitigado ([D-026](decision-log.md#d-026): Energy vuelve a valor base) — Morir a propósito para farmear

Morir regenera monstruos y comida del tramo. Si la Energy (o los objetos ganados) **se conservan** al morir, conviene: farmear el tramo → morir cerca del santuario → repetir. **Mitigación**: la Energy vuelve a un valor base al morir, o se pierde lo ganado desde el último santuario. → [Q-35](open-questions.md#q-35)

<a id="r-26"></a>
### R-26 ✅ Mitigado ([D-028](decision-log.md#d-028)) — Recompensas de quest repetibles

Si cada run vuelve a pagar Tokens/Energy por resolver las mismas quests, repetir tramos es farming de Tokens (NAVI ilimitada, [R-06](#r-06)). **Mitigación**: Tokens por quest solo la **primera** vez por partida guardada; en repeticiones, recompensa reducida o solo Energy. → [Q-38](open-questions.md#q-38)

<a id="r-27"></a>
### R-27 ✅ Mitigado → [D-023](../07-audit/decision-log.md#d-023), [D-027](../07-audit/decision-log.md#d-027) — 🔴 Salas generadas irresolubles o triviales

El generador puede combinar una plantilla con parámetros que la vuelven imposible (softlock) o con un material que la resuelve sola. **Mitigación**: cada plantilla declara rangos válidos; validación automática del generador (un "solver" o pruebas por plantilla) antes de entregar la sala; siempre una ruta manual garantizada. → [Q-37](open-questions.md#q-37)

<a id="r-28"></a>
### R-28 ✅ Mitigado → [D-027](../07-audit/decision-log.md#d-027) — 🟡 Repetición que aburre

Repetir tramos ya dominados puede frustrar más que enseñar. **Mitigación**: santuarios suficientes para que un tramo dure pocos minutos; variación real de plantillas; atajos que se desbloquean al dominar un tramo.

<a id="r-29"></a>
### R-29 ✅ Mitigado → [D-091](../07-audit/decision-log.md#d-091) — 🟠 Movilidad comprada con Energy

Un dash o doble salto pagado con Energy permite saltear plataformas y salas pensadas para resolverse con código (*sequence breaking*), y en un juego generado al azar es difícil garantizar que no rompa ninguna sala. **Mitigación**: si se incluye, solo como mejora fija que el generador **conoce** (las plantillas declaran qué distancia es saltable con y sin la habilidad).

<a id="r-30"></a>
### R-30 ✅ Mitigado → [D-127](../07-audit/decision-log.md#d-127) — 🟠 Costo de contenido de la anti-repetición

"No repetir nunca en 6 partidas" multiplica las plantillas y preguntas necesarias por concepto. Es un riesgo de **producción**, no de juego: si no se escribe suficiente contenido, la promesa no se cumple. **Mitigación**: composición de mecánicas y parámetros (multiplican sin escribir más), medir cuánta variedad hace falta en playtests.

<a id="r-31"></a>
### R-31 ✅ Mitigado ([D-033](decision-log.md#d-033)) — Depósito que anula la penalidad de morir

Si el santuario tiene un depósito grande, el jugador guarda todo y morir no cuesta nada. **Mitigación**: depósito chico (pocos slots), o ninguno. → [Q-41](open-questions.md#q-41)

<a id="r-32"></a>
### R-32 ✅ Mitigado ([D-041](decision-log.md#d-041)) — Farmear errores a propósito

Si los virus que nacen de un bug dan Energy, equivocarse a propósito es una fuente infinita de Energy. **Mitigación**: los virus generados por bugs no dan recompensa. → [Q-45](open-questions.md#q-45)

<a id="r-33"></a>
### R-33 ✅ Mitigado ([D-042](decision-log.md#d-042)) — Ofertas de NULL como botón de "saltear"

Si aceptar a NULL es barato y las zonas se recuperan fácil, el jugador acepta siempre y recupera después: NULL se vuelve un "skip" sin costo. **Mitigación**: recuperar una zona tiene que costar más que haberla resuelto, y la corrupción no baja del todo (queda una marca en el final). → [Q-44](open-questions.md#q-44)

<a id="r-34"></a>
### R-34 ✅ Mitigado ([D-043](decision-log.md#d-043)) — Reaparición al volver a mundos viejos

Si el jugador viaja del hub al santuario 1 de World 1 (para despertar elementos dormidos) y muere, ¿reaparece en el último santuario activado (que puede estar en World 3) o en el de World 1? Si es el de World 3, morir en World 1 es un teletransporte gratis. → [Q-43](open-questions.md#q-43)

<a id="r-35"></a>
### R-35 ✅ Mitigado ([D-043](decision-log.md#d-043), RP-9) — Morir para borrar zonas de NULL

Como morir regenera el tramo, una zona tomada por NULL desaparecería al morir: aceptar la oferta de NULL y morir a propósito sería una recuperación gratis. **Mitigación**: la deuda con NULL persiste y se regenera una zona de NULL en el tramo hasta recuperarla.

<a id="r-36"></a>
### R-36 ✅ Mitigado ([D-055](decision-log.md#d-055)) — Pagar a NAVI y recibir sabotaje de NULL

Si NULL puede suplantar una respuesta que el jugador pagó con Tokens, pedir ayuda se vuelve una apuesta y el sistema de asistencia pierde valor. **Mitigación**: NULL solo aparece en mensajes no pedidos. → [Q-51](open-questions.md#q-51)

<a id="r-37"></a>
### R-37 ✅ Mitigado ([D-055](decision-log.md#d-055)) — Suplantación en un Mastery

En el Mastery NAVI solo da pistas; si NULL suplanta esas pistas, una prueba de aprendizaje se decide por detectar un engaño, no por saber el concepto. **Mitigación**: sin suplantaciones dentro de los Mastery.

<a id="r-38"></a>
### R-38 ✅ Mitigado ([D-083](decision-log.md#d-083)) — Final que castiga pedir ayuda

Si "uso de NAVI" baja la calidad del final, el jugador que más necesita ayuda recibe el peor final, y el juego contradice su tema ("usar IA no es malo"). **Mitigación**: el final mide confianza en NULL, no uso de NAVI. Ver [endings](../01-narrative/endings.md#reglas).

<a id="r-39"></a>
### R-39 ✅ Mitigado ([D-070](decision-log.md#d-070)) — NAVI demasiado ausente

Con dos motivos narrativos para que NAVI no ayude (Mastery y niveles de contención), si se usan seguido NAVI parece una excusa y los Tokens pierden sentido. **Mitigación**: niveles de contención contados (p. ej. 1–2 por mundo), anunciados antes de entrar, y nunca combinados con un Mastery. → [Q-50](open-questions.md#q-50)

<a id="r-40"></a>
### R-40 ✅ Mitigado ([D-071](decision-log.md#d-071)) — NULL "inteligente" que se vuelve injusto

Un NULL que aprende de tus rutas y las contrarresta puede dejar salas sin solución, o hacer que el jugador sienta que el juego hace trampa. **Mitigación**: NULL elige entre **variantes de plantillas ya validadas** (todas resolubles, [D-023](decision-log.md#d-023)); nunca sella todas las rutas; el contraataque tiene tope por tramo; nunca actúa en Mastery. Su inteligencia se muestra en la **narrativa y la anticipación**, no en reglas ocultas. → [Q-56](open-questions.md#q-56)

<a id="r-41"></a>
### R-41 ✅ Mitigado → [D-055](../07-audit/decision-log.md#d-055), [D-092](../07-audit/decision-log.md#d-092) — 🟠 Flashes y fotosensibilidad

Los pantallazos de la suplantación ([D-055](decision-log.md#d-055)) pueden afectar a jugadores con epilepsia fotosensible. **Mitigación**: máximo 1–2 flashes, sin parpadeo rápido (menos de 3 por segundo), sin rojo saturado a pantalla completa, contraste moderado, y opción de accesibilidad para desactivarlos (que los reemplaza por otra señal, p. ej. un glitch de audio).

<a id="r-42"></a>
### R-42 ✅ Mitigado ([D-060](decision-log.md#d-060), [D-073](decision-log.md#d-073)) — Terror que choca con el público

El bestiario usa miedos reales (zombies, ahogarse, persecución). Si el público incluye niños, puede ser demasiado; si se suaviza demasiado, pierde impacto. **Mitigación**: decidir el público ([Q-21](open-questions.md#q-21)) antes de fijar la intensidad ([Q-55](open-questions.md#q-55)); tono "inquietante" más que gore; opción de reducir intensidad.

<a id="r-43"></a>
### R-43 ✅ Mitigado → [D-096](../07-audit/decision-log.md#d-096) — 🟡 Corromper The Codex

Si NULL corrompe entradas del Codex, el jugador pierde su herramienta de aprendizaje justo cuando la necesita, y contradice que el conocimiento se conserva siempre ([D-026](decision-log.md#d-026)). **Mitigación**: corrupción solo **visual y temporal** (la entrada se ve rota hasta reparar un nodo cercano), nunca borrado, nunca en Mastery.

<a id="r-44"></a>
### R-44 ✅ Mitigado ([D-064](decision-log.md#d-064)) — Farmear enemigos que se regeneran

El esqueleto y el zombie se rearman: si cada muerte da Energy, el jugador se queda al lado farmeando (mismo problema que [R-23](#r-23)). **Mitigación**: solo la primera muerte da Energy; límite de rearmados.

<a id="r-45"></a>
### R-45 ✅ Mitigado ([D-068](decision-log.md#d-068)) — Infección como espiral de muerte (reducido por [D-065](decision-log.md#d-065))

Si la infección se acumula o es permanente, un jugador débil queda cada vez más débil. [D-065](../07-audit/decision-log.md#d-065) la hace **mortal si no se trata**, pero **morir la quita** y reaparecés limpio en el santuario: nunca es un softlock, en el peor caso es una muerte. Riesgo que queda: una infección rápida sin cura alcanzable se siente injusta. **Mitigación propuesta**: siempre visible, aviso antes de la etapa mortal, y siempre una cura alcanzable antes de que mate (santuario anterior o antídoto en el tramo).

<a id="r-46"></a>
### R-46 ✅ Mitigado ([D-066](decision-log.md#d-066)) — Puzzles de letras en dos idiomas

Hay mecánicas que dependen de palabras: las letras del nombre de NAVI, el Gólem (`"alive"`), los typos de NULL, Naranjoso. En español e inglés ([D-060](decision-log.md#d-060)) pueden dejar de funcionar al traducirse. **Mitigación**: los **nombres propios no se traducen** (NAVI, NULL, GATION, NAVIGATION, Naranjoso); las palabras dentro del **código** quedan en inglés en ambos idiomas (como en la programación real); solo se traduce el diálogo.

<a id="r-47"></a>
### R-47 ✅ Mitigado → [D-072](../07-audit/decision-log.md#d-072) — 🟡 Finales que dependen de la suerte

Si los subfinales son aleatorios, un jugador podría recibir un epílogo que no refleja lo que hizo (o recargar hasta "sacar" uno mejor). **Mitigación**: el azar solo cambia detalles; la categoría y las piezas principales salen de las acciones del jugador ([D-072](decision-log.md#d-072)).

<a id="r-48"></a>
### R-48 ✅ Mitigado ([D-080](decision-log.md#d-080)) — Recetas como solución universal

Si una receta guardada en The Codex funciona en todas las salas sin cambios, el jugador deja de pensar. **Mitigación**: las salas generadas cambian IDs, propiedades y contexto, así que hay que adaptar la receta ([D-075](decision-log.md#d-075)); los Mastery no permiten pegar recetas (propuesta, [Q-64](open-questions.md#q-64)).

<a id="r-49"></a>
### R-49 ✅ Mitigado → [D-095](../07-audit/decision-log.md#d-095) — 🟠 Regeneración que borra lo que querías volver a resolver

Las reglas de niveles piden cosas "para volver más adelante" ([D-094](decision-log.md#d-094)), pero cada visita regenera el mundo ([D-043](decision-log.md#d-043)): el elemento que viste puede no existir en la próxima generación, y el backtracking pierde sentido. **Mitigación propuesta**: los ganchos de retorno importantes son nodos fijos de la plantilla del mundo; varía el camino, no su existencia. → [Q-77](open-questions.md#q-77)

<a id="r-50"></a>
### R-50 ✅ Mitigado ([D-098](decision-log.md#d-098), [D-181](decision-log.md#d-181), con R-52) — `world.spawn` como fábrica de recursos

Si generar material con Energy permite llenar contenedores y guardarlo, o inundar salas a voluntad, `spawn` se vuelve una fábrica o un arma universal. **Mitigación**: conservación ([D-181](decision-log.md#d-181)). Derramar exige tener el material en el frasco o la bolsa: la Energy sola no crea material. Lo derramado se puede volver a juntar, pero solo lo que hay en el mundo, y un recipiente lleva como mucho tres `div`. Lo fabricado se recupera rompiéndolo y devuelve como máximo lo que costó ([D-103](decision-log.md#d-103)). Lo recogido se pierde al morir y no se conserva al restaurar si vuelve a aparecer en su origen ([recovery](../03-systems/recovery.md)). Las cadenas siguen [D-087](decision-log.md#d-087). **Aceptado:** con una fuente que no se agota (una gotera) y muchos viajes se puede ir inundando una sala; es lento y no rompe nada. → [Q-79](open-questions.md#q-79)

<a id="r-51"></a>
### R-51 ✅ Mitigado ([D-099](decision-log.md#d-099), [D-100](decision-log.md#d-100)) — Estructuras HTML como plataformas gratis

Si cada `div` que crea el jugador fuera sólido, con HTML se construiría una escalera a cualquier parte (y se saltearían salas). **Mitigación propuesta**: un elemento creado **hereda** las capacidades de su contenedor (dentro de un "andamio" es plataforma; en el aire no), y hay tope de nodos por sala ([editor-grammar](../05-technical/editor-grammar.md#límites)). → [Q-80](open-questions.md#q-80)

<a id="r-52"></a>
### R-52 ✅ Mitigado ([D-103](decision-log.md#d-103)) — Bucle de fabricar y descomponer

Con fabricación sin límite ([D-098](decision-log.md#d-098)), si descomponer un objeto devuelve **más** de lo que costó fabricarlo (o devuelve Energy/Tokens), aparece un bucle de recursos infinitos que rompe la economía. **Mitigación propuesta** (no bloquea experimentar): **conservación**: descomponer devuelve como máximo los materiales que se usaron (nunca la Energy gastada, nunca Tokens); clonar no copia contenido ([D-088](decision-log.md#d-088)). Así se puede fabricar todo lo que quieras, pero no de la nada. → [Q-83](open-questions.md#q-83)

<a id="r-53"></a>
### R-53 ✅ Mitigado ([D-104](decision-log.md#d-104)) — Encerrado por no poder pagar el botón

Si crear un `button` o un `a` cuesta Energy ([D-102](decision-log.md#d-102)) y la única salida de una sala exige crearlo, un jugador con 0 Energy queda encerrado: rompe la regla N-3 "siempre hay salida" ([D-094](decision-log.md#d-094)).

**Hallazgo al revisarlo**: volver atrás a juntar Energy **no funciona** con las reglas actuales, y el santuario tampoco la recarga:
- Lo de atrás ya está vacío: la comida es finita ([D-025](decision-log.md#d-025)), los monstruos no reaparecen ([D-024](decision-log.md#d-024)) y los que se rearman solo dan Energy la primera vez ([D-064](decision-log.md#d-064)). Eso fue a propósito, para evitar farmear.
- Los santuarios **no recargan Energy** ([D-030](decision-log.md#d-030)): solo morir la devuelve al valor base ([RP-7](../03-systems/runs-and-death.md#reglas-globales-de-reaparición)).
- Resultado: la única salida sería **morir a propósito**. No es un softlock técnico, pero se siente como uno.

**Opciones** → [Q-84](open-questions.md#q-84):
- **A.** El santuario **recarga la Energy hasta el valor base** (descansar). Volver atrás siempre sirve y no permite farmear, porque nunca da más que la base.
- **B.** Algunas salas tienen **nodos de recarga lenta** que se rellenan con el tiempo hasta un tope chico. Es lo de "en algunos niveles se regeneran cosas", sin habilitar farmeo.
- **C.** El validador garantiza que lo obligatorio cueste ≤ Energy base y que siempre haya camino de vuelta al santuario (sin caídas de un solo sentido que lo impidan).
- Recomendación: **A + C**, y B como condimento ocasional.

## Cierre conceptual (mitigaciones de diseño, a validar)

<a id="r-54"></a>
### R-54 ✅ Persistencia y duplicación ([D-110](../07-audit/decision-log.md#d-110), [D-111](../07-audit/decision-log.md#d-111), [D-117](../07-audit/decision-log.md#d-117))
Una restauración local no puede reembolsar una compra ya consumida, reabrir una recompensa ni duplicar componentes gastados en una reparación permanente. Reaplicar los hechos confirmados al restaurar; el laboratorio no exporta objetos. Probar también muerte y regreso desde el hub.

<a id="r-55"></a>
### R-55 ✅ Atajos y aliados que saltan pruebas ([D-112](../07-audit/decision-log.md#d-112), [D-113](../07-audit/decision-log.md#d-113), [D-123](../07-audit/decision-log.md#d-123))
Validar ambos extremos del enlace, santuarios intermedios y pruebas ya superadas. Ningún aliado viaja entre salas ni sustituye al jugador en Mastery. Restaurar y derrotar a la misma criatura no paga dos veces.

<a id="r-56"></a>
### R-56 ✅ Terminar sin crear o perder una ruta al morir ([D-125](../07-audit/decision-log.md#d-125), [D-126](../07-audit/decision-log.md#d-126))
El panel inicial garantiza una creación, sin imponerla como solución de la pared. Reponer la posibilidad de construir tras morir sin duplicar el cofre ni exigir Tokens. El secreto no forma parte de la salida.

## Criterios para revisar las propuestas en papel

Estos controles no cambian las reglas actuales ni dan por validadas las propuestas [Q-118 a Q-120](open-questions.md#propuestas-para-la-revisión-en-papel).

| Riesgo | Qué debe comprobarse antes de aceptar una variante |
|---|---|
| Bucle o salto de progresión (R-01, R-09, R-27, R-49) | Un enlace mal dirigido deja una salida manual. Solo se habilitan destinos previstos, sin saltar santuarios ni Mastery. Al regenerar, el lugar persiste, no necesariamente la ruta. |
| Duplicación al reintentar (R-23, R-25, R-26, R-35, R-44) | Tras morir, restaurar no debe devolver la mochila perdida, duplicar premios ni borrar deuda. Reparar, rearmar o eliminar al mismo individuo no permite cobrar dos veces. |
| Adaptación excesiva (R-40, R-55) | Reintentar no multiplica las observaciones. Una variante posterior deja salida manual, respeta el tope de [D-071](../07-audit/decision-log.md#d-071), no deshace una reparación ni interviene en Mastery. No confundir adaptación con aceptar una oferta. |
