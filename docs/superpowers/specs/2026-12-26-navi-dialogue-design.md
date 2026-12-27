# NAVI: el globo y sus primeras líneas (diseño)

> Estado: aprobado por Horacio · Frente B, Horacio · Fuentes: [vertical-slice-spec](../../06-production/vertical-slice-spec.md) («Diálogos de NAVI», «Interfaz en pantalla»), [navi](../../01-narrative/navi.md), [D-006](../../07-audit/decision-log.md#d-006), [D-084](../../07-audit/decision-log.md#d-084), [D-108](../../07-audit/decision-log.md#d-108), [D-128](../../07-audit/decision-log.md#d-128), [D-159](../../07-audit/decision-log.md#d-159), [Q-146](../../07-audit/open-questions.md#q-146)

## Intención

NAVI acompaña sin tapar el descubrimiento (V-7). Este primer recorte le da voz: un globo abajo en la pantalla y las líneas que ya tienen un momento que las dispare en la sala de pruebas. Sirve para validar cómo se lee, cuándo interrumpe y si el tono funciona, antes de sumar pistas y Tokens.

## Alcance

Fase 2 ([D-159](../../07-audit/decision-log.md#d-159)): se construye y se prueba solo en la sala de pruebas.

### Entra

- El globo, con el nombre `_ _ _ _` que pasa a `N _ _ _`.
- La señal entrecortada del saludo, escrita en el texto (sin efecto visual).
- Los textos largos cortados en páginas, y una tecla para avanzar y cerrar.
- Un retrato provisional dentro del globo.
- La pausa en la bienvenida y en la N.
- Las líneas de la tabla de abajo, cada una una sola vez.
- Los comentarios ante los intentos fallidos con la compuerta.
- Una tecla de prueba, `F3`, que olvida lo dicho y vuelve el nombre a `_ _ _ _`.

### No entra

Pedir pistas (con `Q`, sin globo abierto), Tokens, frases por cada resultado del editor, ayuda automática tras varios intentos ([Q-205](../../07-audit/open-questions.md#q-205)), las líneas del Scanner, de los cofres y de la salida (no hay escena que las dispare), el dibujo definitivo del retrato, NAVI como personaje en la sala, voz y sonido.

## Las líneas

Los textos son los borradores de la spec, salvo los de los [intentos con la compuerta](#intentos-con-la-compuerta).

| Momento | Cuándo se dispara | Línea |
|---|---|---|
| Saludo | Al arrancar la sala | «¿H-hola? ¿Hay alguien… del otro lado? No sé bien quién soy. Sé que esto se está rompiendo. Y sé que vos podés arreglarlo.» |
| Primer salto | El jugador salta desde el suelo | «Bien. Tenés piernas. Es un comienzo.» |
| Mímico | Primera mordida del Mímico que hace daño | «Ok. Lección aprendida: mirar antes de tocar. La aprendimos los dos.» |
| Santuario | Primer descanso en el santuario | «N… Me acuerdo de una N. Y de que antes había un equilibrio. Ahora puedo darte acceso a la estructura.» |
| Compuerta | Se la marca con el Hacker Mode | «Alguien escribió lo que esta compuerta necesita. Está ahí, a la vista. ¿Lo leemos?» |
| Primer botón | Se crea un `button` | «Eso no estaba ahí hasta que vos lo escribiste.» |
| Botón equivocado | Ver [Intentos con la compuerta](#intentos-con-la-compuerta) | Varias |
| Bloque sin material | Se crea un `div` sin material | «Eso es estructura. Para pararte arriba necesita estar hecho de algo… o apoyado en algo.» |
| Naranjoso te ve | Primera vez que se pone en alerta | «Creo que le caíste bien.» |
| Naranjoso patea | Su primera patada que acierta, después de la anterior | «Retiro lo dicho.» |
| Inscripción | Se marca `SIGN_01` con el Hacker Mode | «Con lo que tenemos hoy no alcanza. Lo marqué para cuando volvamos.» |

El santuario de la sala es provisorio: la línea y la letra se mudan al santuario con cristales cuando exista.

## Intentos con la compuerta

Habla cuando el jugador ya marcó la compuerta, pulsa un botón equivocado y la compuerta sigue cerrada. Los tres primeros intentos tienen una línea fija que continúa la anterior:

| Intento | Línea |
|---|---|
| 1 | «Me parece que la compuerta está esperando que la llamen… y ese no fue.» |
| 2 | «Mmm. Capaz el problema no es el botón, sino cómo se llama.» |
| 3 | «Nop, así tampoco. A ver… ¿qué nombre decía que esperaba?» |

Desde el cuarto, habla una de cada tres veces en promedio, con una de estas, sin repetir la última que salió:

- «La compuerta ni se inmutó.»
- «Sigue sin darse por aludida.»
- «Yo que vos le volvería a preguntar a ella qué espera.»

| Regla | Detalle |
|---|---|
| Qué cuenta | Cada botón equivocado, la primera vez que se pulsa. Volver a pulsarlo no cuenta |
| La luz | Un id que contiene `light` no cuenta: es un intento con el panel de luz |
| Al acertar | Con la compuerta abierta no vuelve a comentar |
| Muerte y `F3` | La muerte conserva lo contado y lo visto; una línea fija que no llegó a verse sale en el intento siguiente. `F3` lo borra todo |

## Comportamiento

| Aspecto | Regla |
|---|---|
| Lugar | Abajo y centrado, por encima de la pista de `Tab` y del aviso del Codex; con el Hacker Mode abierto no se mueve; el panel va arriba a la derecha y, si llegan a cruzarse, queda por encima |
| Páginas | Cada página tiene como mucho dos renglones y corta entre palabras. Abajo muestra la tecla, con `▸` delante si el texto sigue |
| Duración | Se queda hasta que el jugador toca la tecla: no pasa de página ni se cierra solo |
| Tecla | `Q` avanza a la página siguiente y, en la última, cierra. Con el Hacker Mode abierto es `Ctrl+Q`, porque `Q` se escribe en la línea |
| Retrato | A la izquierda del texto, una cara de píxeles incompleta (arte provisional) que gana pedazos con cada letra del nombre. NAVI no aparece en la sala |
| Pausa | Solo la bienvenida y la N frenan la sala: el mundo queda en pausa, se oscurece y solo responde `Q` (y `F3`, `F11`) hasta cerrarlas. En la última página la bienvenida dice `[Q] Comenzar`. Las demás líneas no pausan. Con el Hacker Mode abierto el mundo ya está en pausa: no se bloquea nada y, si el diálogo sigue al cerrarlo, ahí frena. Con el Codex abierto el globo se oculta y no atiende la tecla |
| Comentarios del momento | Salto, Naranjoso, Mímico, primer botón e intentos con la compuerta: solo salen si el globo está libre cuando pasa la cosa. Si no, se descartan sin darse por dichos y vuelven en la próxima ocasión. «Retiro lo dicho» sí puede seguir a «le caíste bien» en pantalla |
| Fila | El saludo, la N del santuario, la invitación a leer la compuerta, la inscripción y la pista del `div` esperan su turno, en orden de llegada |
| Repetición | Cada línea sale una sola vez ([D-128](../../07-audit/decision-log.md#d-128)); las sueltas de la compuerta pueden volver, nunca dos veces seguidas |
| Muerte | Vacía la fila; lo ya dicho y la N se conservan |
| Guardado | No hay: al cerrar el juego se olvida todo |

## Enfoques considerados

| Enfoque | A favor | En contra |
|---|---|---|
| **A. NAVI en una pieza propia** (`codex_navi`), como el Codex | Separada del editor y del mundo; los textos viven en un solo archivo, fácil de revisar para Arturo | Una pieza más en el proyecto |
| B. Dentro del Hacker Mode | Ya sabe qué escribe y marca el jugador | NAVI habla también fuera del Hacker Mode; el editor crece con algo ajeno |
| C. Dentro del Codex | Los dos muestran texto aprendido | El Codex es un menú que pausa; NAVI es una voz que casi nunca pausa |

**Elegido: A.**

## Cómo se entera NAVI

El mundo y el Hacker Mode avisan qué pasó con un mensaje común en `codex_core`; NAVI solo escucha y no depende del mundo (frente A). Del Hacker Mode y del Codex toma la fuente y si están abiertos, como el Codex toma la fuente del Hacker Mode.

| Momento | Quién avisa | ¿Ya existe el aviso? |
|---|---|---|
| Santuario | Mundo | Sí (`Rested`) |
| Compuerta e inscripción marcadas | Hacker Mode | Sí (la marca `Inspected`) |
| Botón sin efecto | Hacker Mode | El resultado existe; falta avisarlo |
| Primer botón y bloque sin material | Hacker Mode | No |
| Primer salto, mordida del Mímico, Naranjoso alerta y patada | Mundo | No |

**Para acordar con Arturo:** sumar el mensaje a `codex_core` y avisar desde el movimiento y los enemigos toca el frente A. Según el [team-plan](../../06-production/team-plan.md), ese cambio común va primero y es chico.

## Cómo se prueba

Recorrido en la sala de pruebas, con `cargo run --locked -p codex_game`:

| Acción | Resultado esperado |
|---|---|
| Arrancar | Saludo entrecortado, con `_ _ _ _`; la sala queda frenada y solo responde `Q` hasta `[Q] Comenzar` |
| Saltar, y volver a saltar | La línea sale solo la primera vez |
| `E` en el santuario | Línea de la N; el nombre pasa a `N _ _ _` |
| Crear un botón | Línea del primer botón |
| Crear un `div` sin material | Línea de estructura |
| Acercarse al Mímico | Línea tras la mordida |
| Dejarse ver y patear por Naranjoso | Las dos líneas, en orden |
| Marcar la compuerta | Invitación a leer |
| Crear y pulsar tres botones equivocados | Las tres líneas, en orden |
| Seguir probando con otros | A veces una línea suelta, a veces nada |
| Marcar la inscripción (antes, encender la luz) | Línea para volver |
| `Q` durante el saludo | Avanza de página y, en la última, cierra |
| `Ctrl+Q` con el Hacker Mode abierto | Cierra el globo sin escribir en la línea |
| `F3` | El recorrido se puede repetir |

**Pruebas automáticas:** cada línea sale una vez; un texto largo se corta entre palabras y no pierde ninguna; la fila respeta el orden; un comentario del momento no queda para después; la muerte vacía la fila y conserva la N; los intentos cuentan una vez por botón, ignoran `light` y paran al abrir la compuerta; las líneas al azar no se repiten seguidas; `F3` olvida todo; el globo no avanza sin la tecla; con el Codex abierto la tecla no hace nada.

**A ojo, jugando:** que se llegue a leer, que no estorbe en una persecución, que no tape el panel y que Naranjoso y la compuerta, que están cerca, no se amontonen.

## Decisiones tomadas al redactar

Aprobadas con el diseño:

1. El saludo sale al arrancar la sala, aunque la escena de la pantalla que se enciende no existe.
2. La tecla es `Q`, la misma que después pide pistas cuando no hay globo abierto; en joystick, `LB`. El mando se conecta con los controles reasignables.
3. Las líneas de la compuerta las reescribió Claude a partir de la intención de Horacio; `gatebtn` de la spec queda cubierto por ellas.
4. Los textos quedan como están; quién los revisa sigue en [Q-146](../../07-audit/open-questions.md#q-146).
