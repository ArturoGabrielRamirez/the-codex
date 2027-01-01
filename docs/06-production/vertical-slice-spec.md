# Especificación de la vertical slice

> `FIRME` alcance de dos pantallas ([D-082](../07-audit/decision-log.md#d-082), [D-093](../07-audit/decision-log.md#d-093), [D-114](../07-audit/decision-log.md#d-114), [D-119](../07-audit/decision-log.md#d-119), D-123–D-128). `PROPUESTA` tiempos, valores de balance, disposición exacta y líneas de diálogo. Validar con el [protocolo de juego](validation-metrics.md).

Dos pantallas: **el final de World 0** y **la primera sala de World 1**. Objetivo: responder **"¿esto es divertido y se entiende?"** antes de construir mundos completos ([mvp-and-vertical-slice](mvp-and-vertical-slice.md)).

Este documento junta todo lo necesario para construirla: controles, mapa, soluciones, diálogos, y el recorte exacto de los borradores técnicos.

## Qué tiene que probar

| # | Pregunta | Cómo se observa |
|---|---|---|
| V-1 | ¿Moverse, saltar y patear se siente bien? | El jugador explora sin frustrarse en la pantalla 1 |
| V-2 | ¿Se entiende que el mundo tiene **capas ocultas**? | Usa el Scanner por su cuenta antes de que NAVI se lo pida dos veces |
| V-3 | ¿Se entiende qué creó el jugador? | Todos crean y pulsan el botón de luz antes de la pared. Distinguen lo que apareció al escribir de lo que pasó al pulsar. |
| V-4 | ¿Hay **varias soluciones** reales? | De cada 5 jugadores, aparecen al menos 3 rutas distintas para la pared |
| V-5 | ¿El feedback explica **por qué** algo no funcionó? | Con el botón de `id` equivocado, el jugador entiende el error sin ayuda externa |
| V-6 | ¿Distingue **estructura** de **cosa física**? | Entiende por qué un `<div>` suelto no es plataforma y uno de madera sí ([D-100](../07-audit/decision-log.md#d-100)) |
| V-7 | ¿El tono funciona? | NAVI acompaña sin tapar el descubrimiento; Naranjoso sorprende sin resultar injusto. |
| V-8 | ¿Cuándo ocurre la primera intervención? | Registrar Scanner, lectura de HTML y primera creación. Objetivos: antes de 5, antes de 10 y hacia los 10–15 min respectivamente, sin reloj obligatorio. |
| V-9 | ¿El secreto invita a volver? | Quien inspecciona `???` entiende que puede seguir y recuerda dónde quedó la marca. |
| V-10 | ¿Morir inhibe la exploración? | Tras reintentar, comprobar si sigue probando variantes y si entiende qué perdió y qué conservó. |

> La fuente pedía que la slice pruebe "apariencia vs. comportamiento físico" [05 §10]. Sin CSS (llega en World 2) eso no se puede probar acá: V-6 lo reemplaza con "estructura vs. cosa física", la misma lección en versión HTML.

## Controles

Configuración inicial reasignable ([D-128](../07-audit/decision-log.md#d-128), Q-85).

PC primero ([D-014](../07-audit/decision-log.md#d-014)): teclado + mouse y joystick.

| Acción | Teclado + mouse | Joystick |
|---|---|---|
| Moverse | `A` / `D` (o flechas) | Stick izquierdo |
| Saltar | `Espacio` | `A` / ✕ |
| Interactuar / agarrar / soltar / revelar lo ubicado con `/scan` ([D-153](../07-audit/decision-log.md#d-153)) | `E` | `X` / ▢ |
| Patadita (mantener = patada cargada, gasta aguante, [D-192](../07-audit/decision-log.md#d-192)) | `F` | `B` / ◯ |
| Recoger unidades sueltas ([D-184](../07-audit/decision-log.md#d-184)) | `G` | `X` / ▢, si lo más cercano es una unidad suelta |
| Volcar el recipiente de la mano, mientras se mantiene el click; el chorro apunta al cursor ([D-196](../07-audit/decision-log.md#d-196)) | Click izquierdo | Sin asignar; apuntar con el stick ([B-CTRL](slice-plan.md)) |
| Juntar granulares con la bolsa, mientras se mantiene ([D-196](../07-audit/decision-log.md#d-196)) | `E` | Sin asignar ([B-CTRL](slice-plan.md)) |
| **Hacker Mode** (pausa el mundo, [D-007](../07-audit/decision-log.md#d-007)); se abre aunque no haya objeto cerca, para escribir ([D-141](../07-audit/decision-log.md#d-141)) | `Tab` | `Y` / △ |
| Seleccionar objeto en Hacker Mode | Cercanía automática, `↓`/`↑` para cambiar ([D-137](../07-audit/decision-log.md#d-137), teclas por [D-142](../07-audit/decision-log.md#d-142), firmes por [D-144](../07-audit/decision-log.md#d-144)) | Stick + `A` |
| Abrir editor sobre lo seleccionado | `Enter` (el prototipo S3 aplica con `Ctrl+Enter` y crea un elemento nuevo cada vez; [D-138](../07-audit/decision-log.md#d-138), [D-139](../07-audit/decision-log.md#d-139)) | `A` |
| Ejecutar código | `Ctrl + Enter` | Botón en pantalla |
| Salir del editor / del Hacker Mode | `Esc` | `B` |
| Inventario: abre el Codex en la pestaña *Inventario* ([D-184](../07-audit/decision-log.md#d-184)) | `I` | `Select` |
| Cambiar de pestaña en el Codex | `←`/`→`, o `C` e `I` | Sin asignar ([B-CTRL](slice-plan.md)) |
| Equipar o guardar el recipiente elegido en el inventario | `Enter` | Sin asignar ([B-CTRL](slice-plan.md)) |
| Tirar el ítem elegido en el inventario ([D-185](../07-audit/decision-log.md#d-185)) | `G` | Sin asignar ([B-CTRL](slice-plan.md)) |
| Hablar con NAVI: avanzar y cerrar el globo; sin globo, pedir pista | `Q` (`Ctrl+Q` con el Hacker Mode abierto, [D-198](../07-audit/decision-log.md#d-198)) | `LB` |
| Restaurar backup de sala ([D-016](../07-audit/decision-log.md#d-016)) | Mantener `R` 1 segundo (dentro de Hacker Mode; choca con escribir en la línea, ver [Q-125](../07-audit/open-questions.md#q-125)) | Mantener `RB` |
| The Codex | `C` | `Start` → Codex |

Reglas:
- Con el **editor abierto**, todas las teclas escriben: ningún atajo del juego funciona salvo `Esc` y `Ctrl+Enter`.
- Restaurar backup pide **mantener** la tecla, para que no se active por accidente.
- Con joystick, el editor de la slice usa **bloques** (elegir de una lista), no tipeo: alcanza para probar sin teclado virtual.

## Interfaz en pantalla

| Elemento | Dónde | Notas |
|---|---|---|
| Vida | Arriba a la izquierda | Corazones |
| Energy | Debajo de la vida | Barra con marca del **valor base** y su número; con una línea escrita que cuesta, los puntos que se gastarían y `-n al aplicar` ([D-206](../07-audit/decision-log.md#d-206)) |
| NAVI | Abajo, globo breve; con el Hacker Mode abierto, en su caja de la consola ([D-206](../07-audit/decision-log.md#d-206)) | `_ _ _ _` al llegar, `N _ _ _` al reparar el santuario. |
| Resultado de código | Sobre el objeto afectado + línea en consola | 3 niveles: ícono y sonido, frase de NAVI, Codex ([D-084](../07-audit/decision-log.md#d-084)). Íconos: tilde, círculo vacío, `!`, candado y cruz ([D-201](../07-audit/decision-log.md#d-201)); el sonido está pendiente ([Q-146](../07-audit/open-questions.md#q-146)) |
| Recipiente en la mano | Junto a la Energy | Ícono del frasco o la bolsa con su nivel ([D-184](../07-audit/decision-log.md#d-184)) |
| Inventario | Pestaña *Inventario* del Codex (`I`) | Slots por categoría ([D-020](../07-audit/decision-log.md#d-020)); Equipar y Tirar ([D-184](../07-audit/decision-log.md#d-184), [D-185](../07-audit/decision-log.md#d-185)) |

## Pantalla 1 — Final de World 0: "El despertar"

Objetivo orientativo: 5–10 minutos de camino directo al santuario ([D-114](../07-audit/decision-log.md#d-114)).

```
 [inicio]──► zona de salto ──► sala del cofre ──► pasillo oscuro ──► SANTUARIO ──► (a pantalla 2)
   │ pantalla se                 Mímico + cofre       primer objeto        reparar con
   │ enciende, NAVI              real                 que responde         el Scanner
```

| Zona | Qué pasa | Enseña |
|---|---|---|
| **Inicio** | Una pantalla vieja se enciende. Mensaje entrecortado de una IA sin nombre. El programador "entra" | Premisa ([D-046](../07-audit/decision-log.md#d-046)) |
| **Zona de salto** | Plataformas rotas, huecos, un bloque débil de piedra que se rompe con patadas y suelta 1 piedra ([D-183](../07-audit/decision-log.md#d-183)) | V-1: movimiento, salto, patada |
| **Sala del cofre** | Dos cofres iguales. NAVI da el **Scanner**. Uno es un **Mímico**: el Scanner muestra `class="chest"` pero `data-type="mimic"`. El real tiene **3 madera** y un **frasco** vacío ([D-181](../07-audit/decision-log.md#d-181)) | Inspeccionar antes de tocar; capas ocultas (V-2) |
| **Pasillo oscuro** | Un panel apagado: al inspeccionarlo, aparece su HTML (solo lectura) y una luz se enciende al tocarlo | Primer objeto que responde; primer vistazo a la sintaxis |
| **Santuario** | Roto. Para repararlo hay que **inspeccionar 3 cristales** y empujar a su lugar el que tiene `role: "core"` | Mini-desafío de activación ([D-030](../07-audit/decision-log.md#d-030)) usando solo el Scanner |

Los cristales son el **Mastery de W0** ([D-123](../07-audit/decision-log.md#d-123)). Un intento fallido se repite ahí mismo. Al encajar el núcleo se activa el santuario, se guarda, se recarga Energy hasta la base y se entrega la N una sola vez. La IA recuerda que hubo un equilibrio. Se habilita HTML Access para W1. No hay una segunda prueba.

## Pantalla 2 — Primera sala de World 1: "La compuerta"

Objetivo orientativo: 10–20 minutos, incluidos los desvíos. La práctica y la pared son dos momentos de **una misma pantalla**, no dos salas adicionales.

```
SANTUARIO → panel de luz → Naranjoso → estanque → PARED + COMPUERTA → salida
                  └── inscripción ??? (opcional)       └── andamio
```

### La primera creación ([D-114](../07-audit/decision-log.md#d-114), [D-125](../07-audit/decision-log.md#d-125))

1. En la zona segura, el jugador escribe `/scan` en el Hacker Mode y el Scanner ubica un panel oculto, que el jugador revela con `E` al acercarse, y que espera un control con `id="light-btn"` ([D-153](../07-audit/decision-log.md#d-153)). Su comportamiento ya existe ([D-008](../07-audit/decision-log.md#d-008)). NAVI invita a completar un bloque, sin pedir que el jugador entienda JavaScript.
2. Con bloques o teclado, crear `<button id="light-btn">Luz</button>`. La previsualización es gratis. Aplicar cuesta 1 Energy y el botón aparece (`Applied`); la sala **sigue oscura**.
3. Pulsarlo en el mundo activa la luz y revela la habitación. Un pulso recorre el piso desde el botón hasta el panel; si el jugador no lo había escaneado, al llegar el pulso el panel aparece ([D-174](../07-audit/decision-log.md#d-174)). Si el `id` no coincide, el botón existe pero la luz no reacciona (`NoEffect`). Corregir el identificador no vuelve a cobrar. Siempre se puede reiniciar la práctica o descansar en el santuario. No hay daño, límite de tiempo ni costo en Tokens.
4. Al encenderse el panel se registra la primera creación en el Codex. Antes de salir del área segura se señala el regreso al riesgo normal. La práctica completada se conserva al reintentar, sin otra recompensa. El jugador elige cómo cruzar la pared; no se exige otro botón.

### Una pista para volver ([D-126](../07-audit/decision-log.md#d-126))

La luz revela una inscripción lateral `SIGN_01` casi ilegible. El Scanner muestra su identidad y `???` en la propiedad que requiere CSS. Inspeccionarla deja una marca única en el esquema local de la sala y en el Codex. Se conserva tras backup o muerte; no bloquea el paso, otorga recursos ni habilita CSS. La prueba termina sin resolverla. No hace falta un mapa global.

**Objetivo de la pared:** alcanzar la zona de salida después de encender la luz. El motor evalúa la posición, no qué ruta o código usó el jugador ([D-003](../07-audit/decision-log.md#d-003)).

### Elementos

| Elemento | Detalle |
|---|---|
| **Compuerta** | Mecanismo con un listener ya escrito que espera un `<button id="gate-btn">` ([D-008](../07-audit/decision-log.md#d-008)). Visible y responde siempre, haya luz o no; abierta, queda abierta ([D-170](../07-audit/decision-log.md#d-170)). Al inspeccionarla se lee qué espera y qué evento dispara la acción; su script se ve como `???` hasta W3 ([D-171](../07-audit/decision-log.md#d-171)) |
| **Pared** | Al costado de la compuerta: una parte de **piedra** (`hardness` 60), una barrera de **madera mojada** por una gotera, y un **bloque débil** de piedra escondido en la base (`hardness` 5, se ve con el Scanner; suelta 1 piedra, [D-183](../07-audit/decision-log.md#d-183)) |
| **Gotera** | Mantiene mojada la madera: mojada no arde ([materials-matrix](../03-systems/materials-matrix.md)) |
| **Brasero** | Fuente de calor `Movable` (se empuja) |
| **Andamio** | Contenedor junto a la pared: lo que se construye adentro es sólido ([D-100](../07-audit/decision-log.md#d-100)) |
| **Estanque** | Agua profunda (barra de aire). Es una de las tres formas de esquivar a Naranjoso: flota y la corriente se lo lleva. Vaciarlo con el frasco quita esa forma pero no encierra al jugador, y el agua se puede volver a volcar ([D-181](../07-audit/decision-log.md#d-181)) |
| **Reserva de madera** | Un estante junto al andamio ofrece la madera que falta para la escalera, hasta 3. La cantidad se fija al entrar y no se rellena al gastar ([D-181](../07-audit/decision-log.md#d-181)). |
| **Bolsa** | Recipiente para arena y ceniza, uno por vez; por ahora solo granulares ([D-181](../07-audit/decision-log.md#d-181)) |
| **Bayas de datos** | Comida: +1 Energy cada una, 3 en total ([D-025](../07-audit/decision-log.md#d-025)) |
| **Naranjoso** | Tras la zona segura intenta alcanzar una baya. Cuando ve al jugador se detiene, inclina la cabeza y lo persigue. Se puede inspeccionar antes de acercarse. |

### Los materiales ([D-181](../07-audit/decision-log.md#d-181), [D-182](../07-audit/decision-log.md#d-182), [D-183](../07-audit/decision-log.md#d-183))

Cada material es su propia unidad. En la slice se juntan, se derraman, se fabrican y se rompen el agua, la arena, la ceniza, la madera y la piedra, sin un fin fijo: la ruta que sale de usarlos la elige el jugador.

| Material | Se guarda en | Se consigue en la slice | Se fabrica |
|---|---|---|---|
| Madera | Unidades | El cofre de W0 (3), la reserva, el Mímico vencido a patadas, un `div` de madera roto | `div` sólido que flota |
| Piedra | Unidades | Los bloques débiles de piedra | `div` sólido que se hunde; no se recupera en la slice |
| Agua | Frasco (tres `div`) | El estanque, los charcos, la gotera | `div` que se derrama |
| Arena | Bolsa (tres `div`) | Los montones de arena | `div` que se derrama |
| Ceniza | Bolsa (tres `div`) | La madera que arde | `div` que se derrama y flota en el agua |

- El frasco se usa en la mano, a media altura del cuerpo: junta solo lo que llega ahí, unas 150 gotas por segundo (provisorio). La bolsa junta arena o ceniza mientras se mantiene `E`, de lo que toca los pies ([D-195](../07-audit/decision-log.md#d-195), [D-196](../07-audit/decision-log.md#d-196)); vacía, toma lo que más toque ([D-202](../07-audit/decision-log.md#d-202)). El click izquierdo mantenido los vuelca al mismo ritmo, apuntando al cursor: el chorro sale hacia adelante, cae en curva y cada gota se vuelve material al tocar algo ([D-194](../07-audit/decision-log.md#d-194)). Los sólidos caen al suelo como unidades sueltas y se recogen con `G` ([D-184](../07-audit/decision-log.md#d-184)).
- Fabricar cuesta 3 de Energy y una unidad o un tercio del recipiente. Lo derramado se puede volver a juntar; lo fabricado se recupera rompiéndolo (el `div` de madera, con una o dos patadas cargadas, [Q-180](../07-audit/open-questions.md#q-180)).
- Lo que arde se consume en humo y ceniza, nunca suelta madera. Fuego, humo y vapor no se recogen.

### Las 4 soluciones de la pared (V-4)

| # | Ruta | Pasos | Concepto | Costo |
|---|---|---|---|---|
| R-S1 | **HTML: el botón que falta** | Inspeccionar la compuerta, leer su listener, escribir `<button id="gate-btn">Abrir</button>`, apretarlo | `button`, `id` | 1 Energy ([D-102](../07-audit/decision-log.md#d-102)) |
| R-S2 | **Materiales: fuego** | Cortar la gotera (taparla con un `div` de madera o empujar algo encima), esperar que la madera se seque, empujar el brasero hasta la barrera: arde (y el humo tapa la vista de Naranjoso) | Agua apaga / madera arde | 0 |
| R-S3 | **Física: patadas** | Descubrir en la base el bloque débil, romperlo con varias patadas o una cargada y cruzar por un paso bajo junto al agua. La piedra sigue intacta. | Inspección + patada | 0–1 Energy |
| R-S4 | **HTML + material: escalera** | Dentro del andamio, escribir `<div data-material="wood">` varias veces para apilar escalones con la madera disponible (o mezclando con piedra, [D-183](../07-audit/decision-log.md#d-183)) y saltar la pared desde una cornisa elevada | `div`, anidar, material | 3 de Energy y 1 madera o piedra por escalón ([D-181](../07-audit/decision-log.md#d-181)) |

Error didáctico (V-5): si el jugador escribe `<button id="gatebtn">`, el botón **aparece** (`Applied`), pero al apretarlo no pasa nada (`NoEffect`). NAVI lo comenta ([D-198](../07-audit/decision-log.md#d-198)): tres líneas que se encadenan en los tres primeros intentos (*«Me parece que la compuerta está esperando que la llamen… y ese no fue.»*, *«Mmm. Capaz el problema no es el botón, sino cómo se llama.»*, *«Nop, así tampoco. A ver… ¿qué nombre decía que esperaba?»*) y, después, una frase suelta de vez en cuando.

Lección estructural (V-6): un `<div>` escrito **fuera** del andamio aparece como un contorno sin cuerpo: el jugador lo atraviesa. NAVI: *"Eso es estructura. Para pararte arriba necesita estar hecho de algo… o apoyado en algo."*

La ruta del botón evita riesgos; el fuego produce humo útil, pero exige controlar el entorno; el paso bajo requiere movimiento preciso y la escalera llega también a la cornisa. El andamio da solidez, no madera: un `div` sin material no tiene cuerpo y no cuesta Energy ([D-139](../07-audit/decision-log.md#d-139), [D-165](../07-audit/decision-log.md#d-165)); con material, el costo lo fija `MATERIAL_COST`. Aceptar otras combinaciones que alcancen la salida.

### Naranjoso

- Quieta y tierna hasta que **te ve** (cono de visión). Entonces te sigue y patea (medio corazón, [D-178](../07-audit/decision-log.md#d-178), [D-161](../07-audit/decision-log.md#d-161)).
- Cómo evitarla: esconderte detrás de objetos, el **humo** de la ruta R-S2, o atraerla al **estanque**: flota y se la lleva la corriente (vuelve al rato a su patrulla).
- La patada solo la empuja un poco ([D-015](../07-audit/decision-log.md#d-015)).
- Inspeccionarla: `class="friendly"` pero `data-behavior="kick"` ([bestiary](../01-narrative/bestiary.md)).

### Muerte en la slice

- En W0, si se muere antes del santuario se vuelve al inicio. Equivocar el cristal no mata. En W1 se reaparece en el santuario con Energy base. Se pierden consumibles, materiales y componentes; se conservan el Codex, la N, las herramientas (el frasco y la bolsa, sin su contenido), las llaves, los Tokens y los hitos ya confirmados ([D-026](../07-audit/decision-log.md#d-026), [D-110](../07-audit/decision-log.md#d-110)).
- La plantilla de W1 reinicia los objetos locales. Solo varían las posiciones de Naranjoso, bayas y gotera, manteniendo las cuatro rutas. La reserva de madera se calcula al inicio del nuevo intento, sin duplicar el cofre de W0. El [backup](../03-systems/recovery.md) recupera el intento sin recalcular la reserva ni anular transacciones confirmadas.
- El panel se conserva encendido tras completar la práctica; el secreto conserva su marca solo si fue inspeccionado. La muerte no sustituye el ensayo seguro ni exige repetir el tutorial.

## Diálogos de NAVI (borrador)

Tono aprobado ([D-128](../07-audit/decision-log.md#d-128)): curiosa, amistosa, ingeniosa y a veces sarcástica. Señal entrecortada al inicio. No repetir comentarios en cada intento. La amnesia afecta su identidad, no su saber técnico ([D-108](../07-audit/decision-log.md#d-108)).

| Momento | Línea |
|---|---|
| Pantalla se enciende | *"¿H-hola? ¿Hay alguien… del otro lado? No sé bien quién soy. Sé que esto se está rompiendo. Y sé que vos podés arreglarlo."* |
| Primer salto | *"Bien. Tenés piernas. Es un comienzo."* |
| Da el Scanner | *"Probá mirar las cosas… por dentro. Todo acá tiene una forma de estar hecho."* |
| Junto a los cofres | *"Dos cofres iguales. En este mundo, 'igual' casi nunca significa igual."* |
| Si el Mímico muerde | *"Ok. Lección aprendida: mirar antes de tocar. La aprendimos los dos."* |
| Santuario reparado | *«N… Me acuerdo de una N. Y de que antes había un equilibrio. Ahora puedo darte acceso a la estructura.»* |
| Ve la compuerta | *"Alguien escribió lo que esta compuerta necesita. Está ahí, a la vista. ¿Lo leemos?"* |
| Primer botón creado | *«Eso no estaba ahí hasta que vos lo escribiste.»* Dejar que el jugador lo pulse. |
| Ve a Naranjoso | *«Creo que le caíste bien.»* Si patea: *«Retiro lo dicho.»* |
| Pista nivel 1 (gratis) | *"No todo tiene que pasar por la puerta."* |
| Pista nivel 2 (1 Token) | *"La madera arde. Salvo cuando está mojada."* |
| Inspecciona la inscripción | *«Con lo que tenemos hoy no alcanza. Lo marqué para cuando volvamos.»* La marca es automática. |
| Al salir | Dejar unos segundos de silencio y mostrar la interferencia de NULL. |

Ante un código que falla, NAVI habla la primera vez y al tercer fallo seguido de la misma clase ([D-201](../07-audit/decision-log.md#d-201)):

| Resultado | La primera vez | Al trabarse |
|---|---|---|
| `SyntaxError` | «Eso no llegó a ser código. Algo quedó a medio escribir.» | «Miralo de a pares: lo que se abre, se cierra. Las comillas también.» |
| `Denied` | «Está bien escrito. Lo que falta es con qué hacerlo.» | «Las palabras no alcanzan. Fijate qué te queda y qué llevás encima.» |
| `Unsupported` | «Eso puede existir, pero acá todavía no lo entienden.» | «Probá con algo que este lugar ya conozca. El Codex tiene anotado qué se puede.» |
| `NoEffect` | «El botón está. Pero nadie contestó.» | «Los mecanismos contestan a un nombre exacto. Mirá las cosas por dentro.» |

Tokens en la slice (propuesta): el jugador empieza con 3; la pista nivel 1 es gratis y la nivel 2 cuesta 1 ([tokens-and-assistance](../03-systems/tokens-and-assistance.md)).

## Recorte técnico

### Lo que la slice usa de cada borrador

| Borrador | Recorte |
|---|---|
| [editor-grammar](../05-technical/editor-grammar.md) | HTML: `button`, `div`, `p`, `span`; atributos `id`, `class`, `data-material`. Modo bloques + escritura libre. **Sin CSS ni JS** |
| [world-api](../05-technical/world-api.md) | Solo internamente: el listener de la compuerta, la detección de visión de Naranjoso y los resultados de estado. El jugador no escribe JS |
| [materials-matrix](../03-systems/materials-matrix.md) | Piedra, madera, agua, arena, ceniza, fuego, humo; el bloque débil es un objeto de piedra ([D-183](../07-audit/decision-log.md#d-183)) |
| Estados de resultado | `SyntaxError`, `Denied`, `Applied`, `NoEffect`, `Unsupported` |
| Energy | Base 10 ([D-164](../07-audit/decision-log.md#d-164)); botón 1; escaneo de área 1 (E1, E3; la patada cargada ya no gasta Energy sino aguante, [D-192](../07-audit/decision-log.md#d-192); antes E2, [D-032](../07-audit/decision-log.md#d-032)) |

### Sistemas que hay que construir

Cada sistema se construye en una fase del [team-plan](team-plan.md#fases) ([D-159](../07-audit/decision-log.md#d-159)).

| Sistema | Fase |
|---|---|
| Control del jugador (moverse, saltar, patear, empujar, agarrar) | 0 (moverse, saltar) y 2 (patear, empujar, agarrar) |
| Grilla de celdas: agua, fuego, humo | 1 |
| Objetos rígidos con propiedades y capacidades | 2 |
| Hacker Mode + Scanner + pausa | 0 (pausa) y 1 (Scanner) |
| Parser HTML (subconjunto) → objetos del mundo; `div` con/sin material | 1 |
| Panel de luz, listener de compuerta, marca local del secreto y registro mínimo del Codex | 2 |
| Energy, vida, inventario mínimo (madera, piedra, frasco, bolsa) | 2 |
| Recoger, derramar, fabricar y romper con materiales ([D-181](../07-audit/decision-log.md#d-181), [D-182](../07-audit/decision-log.md#d-182)) | 2 |
| Mímico y Naranjoso (cono de visión, seguir, morder el Mímico y patear Naranjoso, flotar) | 2 |
| Santuario, muerte y reaparición, backup de sala | 2 |
| Diálogo de NAVI + pistas | 2 |

**La slice no necesita el sandbox de JavaScript (spike S2).** Es el más riesgoso, y queda para después de validar lo divertido ([engine-evaluation](../05-technical/engine-evaluation.md)).

### Fuera de la slice

CSS, JavaScript del jugador, generación procedural, hub, restauración regional, atajos de campaña, escenas exteriores, aliados, NULL salvo la interferencia final, virus, esqueleto, zombie, Tokens más allá de las pistas, Memory, Fragmentos, letras posteriores a la N e inglés. No se implementa ningún sistema de campaña para simular una de estas funciones ([D-128](../07-audit/decision-log.md#d-128)).

## Arte pendiente

La [guía de estilo](../00-overview/art-style-guide.md) fija el estilo y la escala del arte ([D-135](../07-audit/decision-log.md#d-135)), y la grilla de simulación usa 320×180 ([D-136](../07-audit/decision-log.md#d-136)). Usar formas provisorias hasta que haya sprites. Los controles iniciales y el tono se prueban sin reabrir el alcance ([D-128](../07-audit/decision-log.md#d-128)).
