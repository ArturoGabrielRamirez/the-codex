# Plan de vida, daño y muerte del jugador

> Estado: `PROPUESTA` (sin decidir). Lo que ya es firme sale de [player](../03-systems/player.md), [runs-and-death](../03-systems/runs-and-death.md), la [especificación de la slice](vertical-slice-spec.md) y la [matriz de materiales](../03-systems/materials-matrix.md); lo nuevo está marcado como `PROPUESTA` o como pregunta.

Después de S1 (materiales y colisión del jugador) lo que más destraba es que el jugador tenga **vida**: de ahí salen Naranjoso (muerde, 1 corazón), el fuego que quema ([I-19](../07-audit/ideas.md)), la asfixia ([I-18](../07-audit/ideas.md)) y la reaparición.

## Lo que ya está definido

| Regla | Fuente |
|---|---|
| El jugador tiene vida y puede morir | [player](../03-systems/player.md) |
| La vida está **sellada**: no se modifica por código | [player](../03-systems/player.md), [property-permissions](../03-systems/property-permissions.md) |
| La vida se muestra como **corazones**, arriba a la izquierda | [especificación de la slice](vertical-slice-spec.md#interfaz-en-pantalla) |
| Se parte con **3 corazones** | quests de mesa ([growing-bridge](../04-content/quests/growing-bridge.md), [the-way-home](../04-content/quests/the-way-home.md)) |
| Naranjoso muerde: **1 corazón** | [especificación de la slice](vertical-slice-spec.md) |
| El fuego hace "daño por segundo mientras toca" | [matriz de materiales](../03-systems/materials-matrix.md) |
| En W0, si se muere antes del santuario, se vuelve **al inicio**; en W1 se reaparece en el santuario | [especificación de la slice](vertical-slice-spec.md#muerte-en-la-slice) |
| La muerte no exige repetir el tutorial ni borra lo confirmado | [especificación de la slice](vertical-slice-spec.md#muerte-en-la-slice) |

Fuera de este plan, aunque ya definido: la Energy y su valor base, los santuarios y la regeneración del tramo, la pérdida de consumibles (no hay inventario todavía).

## Alcance de la primera versión

`PROPUESTA`. Tres pasos chicos, cada uno con su PR:

| Paso | Qué construir | Cómo saber que anda |
|---|---|---|
| **H1 · Vida y corazones** (hecho) | Componente `Health` (3 corazones máximos) en el jugador, evento de daño y curación, corazones arriba a la izquierda. Una tecla de prueba que hace daño. | Perder un corazón se ve en pantalla y la vida no baja de 0 ni pasa del máximo. |
| **H2 · Muerte y reaparición** (hecho) | Al llegar a 0: se reinicia al punto inicial con la vida llena y la escena como al empezar. Breve pausa o fundido para que se entienda. | Morir no deja el juego en un estado raro (ni material suelto ni el jugador atrapado). |
| **H3 · Daño del entorno** (hecho para el fuego; la asfixia queda aparte) | El fuego quema al jugador: daño mientras toca una llama y un breve período sin recibir más daño después de un golpe. Naranjoso queda para cuando exista. | Pararse en el fuego quita corazones a un ritmo legible; el agua apaga. |

## Cómo quedó H1

- **Contrato en `codex_core`** (`health.rs`): `Health { quarters, max }` en cuartos de corazón ([D-150](../07-audit/decision-log.md#d-150)), los mensajes `Damage`, `Heal` y `Died`, y `Grace` (tiempo sin daño, [D-148](../07-audit/decision-log.md#d-148)). Así el Scanner puede leer la vida sin depender de `codex_world`.
- **Aplicación y corazones en `codex_world`** (`health.rs`): aplica el daño salvo a quien está en su período sin daño (1 s; dos golpes en el mismo cuadro cuentan como uno), el período se pausa con el Hacker Mode abierto, el jugador parpadea mientras dura, y los corazones se dibujan arriba a la izquierda (11×10 px nativos, ×3): uno por corazón máximo, llenos por cuartos de izquierda a derecha.
- **Herramienta de prueba:** `F5` quita medio corazón al jugador y `F6` le devuelve uno.
- **Todavía no:** morir no hace nada más que anunciar `Died` (H2), y nada daña al jugador salvo la tecla (H3). La vida no es editable por código del jugador: solo la cambian los mensajes del mundo.
- **Verificado:** tests de la lógica (`codex_core`) y del mundo (daño, período sin daño, pausa, parpadeo, curación con tope, muerte anunciada una vez, corazones por cuartos); y en el juego, con `F5` tres veces quedaron un corazón entero, medio y uno vacío, y con `F6`, dos y medio.

## Cómo quedó H2

- **Al llegar a 0** el jugador queda sin control (no camina ni salta, solo cae), la pantalla se funde a negro en 0,7 s ([D-149](../07-audit/decision-log.md#d-149)) y, ya en negro, se reinicia la sala ([D-151](../07-audit/decision-log.md#d-151)): el jugador vuelve a `PLAYER_START` con la vida llena y sin período de gracia, la grilla de materiales vuelve a la demo (sin el agua, el fuego ni el humo que hubiera) y la caja de madera se vuelve a armar (si se había quemado, vuelve). Después la pantalla se aclara en 0,5 s.
- **Contrato para el frente de código:** `codex_core::RoomReset` se emite una vez en el momento del reinicio. `codex_hack` lo lee (`clear_on_room_reset`, en `editor.rs`) para borrar los elementos que el jugador creó y devolver la Energy a su base.
- **Lo que no se toca:** el panel de luz queda como estaba (si estaba revelado o encendido, sigue así). Si debería volver a ocultarse es la [Q-134](../07-audit/open-questions.md); hasta decidirlo, conserva su estado, que es lo que pide la especificación de la slice ("el panel se conserva encendido tras completar la práctica").
- **Todavía no:** el santuario y el último punto de reaparición (hoy se vuelve siempre al inicio, como en W0 antes del santuario); la animación de muerte (llega con el arte); y nada daña al jugador salvo la tecla `F5` (H3).
- **Verificado:** tests del flujo (fundido, bloqueo de teclado, vuelta al inicio con vida llena, sala reconstruida con una sola caja marcada, mensaje `RoomReset` una sola vez) y, en el juego, seis `F5` seguidos: la pantalla se funde, el jugador reaparece en el inicio con los tres corazones llenos.

## Cómo quedó H3 (solo fuego)

Hecho primero solo con el fuego, para controlarlo con precisión ([I-19](../07-audit/ideas.md)). Todos los números están en constantes de `burning.rs` y son provisorios.

| Regla | Valor |
|---|---|
| Para contar como "estar en el fuego" | al menos 2 celdas de fuego tocando el cuerpo (a una celda de distancia) |
| Un roce no prende | hay que estar en el fuego 0,3 s seguidos; si se sale, ese calor se enfría el doble de rápido |
| Daño mientras arde | 1 golpe por segundo, que espera a que termine el período sin daño ([D-148](../07-audit/decision-log.md#d-148)) |
| Empeora si sigue en el fuego | 1, 2 y hasta 3 cuartos por golpe: sube un nivel cada 1,5 s dentro del fuego |
| Al salir | sigue ardiendo 3 s (con el nivel que tenía) y se apaga solo |
| El agua lo apaga | cuerpo con un 25 % o más sumergido; queda mojado 4 s |
| Mojado no prende | igual que la caja de madera; el fuego lo seca 3 veces más rápido, así que si sigue en el fuego termina prendiéndose |
| La arena lo apaga | arena que cubre el 30 % o más del cuerpo (enterrado), no la que pisa |
| Se ve | naranja vacilante mientras arde, azulado mientras está mojado |

- **Pausa y reinicio:** no corre con el Hacker Mode abierto, y al morir se limpian el fuego, el calor y la humedad.
- **Todavía no:** el jugador en llamas no prende fuego a lo que lo rodea (se evitó para no complicar el control), aceite y madera no empeoran el estado, el humo no lo afecta y la asfixia ([D-152](../07-audit/decision-log.md#d-152)) queda para el paso siguiente.
- **Verificado:** 10 tests nuevos de `burning.rs` (roce, prender, empeorar, seguir ardiendo y apagarse, agua, mojado, secado por fuego, arena, pausa, color) y 2 de la consulta de contacto; y en el juego, con fuego derramado sobre el jugador (botón del medio): se pone naranja, pierde vida a cada segundo, sigue ardiendo al salir y después se apaga.

## Cómo quedó la asfixia ([D-152](../07-audit/decision-log.md#d-152))

Módulo `asphyxia.rs`. Números provisorios, en constantes.

| Regla | Valor |
|---|---|
| Qué tapa el aire | agua o arena sobre la **cabeza** (las 6 filas de arriba del cuerpo), al menos la mitad cubierta; con el agua al pecho se respira |
| Aire | 8 s con la cabeza tapada; se llena 4 veces más rápido al respirar |
| Sin aire | 1 cuarto de corazón por segundo, esperando al período sin daño (D-148) |
| Medidor | aparece bajo los corazones solo cuando falta aire, se pone rojo bajo el 25 % y se esconde al llenarse |
| Filtro | azul que cubre la pantalla, más fuerte cuanto menos aire (hasta 30 % de opacidad) |

- **Pausa y reinicio:** no corre con el Hacker Mode abierto; al morir el aire vuelve a lleno.
- **Todavía no:** el humo no cuenta y no hay oxígeno en la simulación ([I-18](../07-audit/ideas.md)): hoy "falta aire" es solo cabeza tapada por agua o arena. Un jugador que flota sube a la superficie solo, así que hundirse a propósito exige nadar hacia abajo (la natación vertical todavía no existe).
- **Verificado:** 7 tests de `asphyxia.rs` y 1 de contacto; y en el juego, con agua sobre el jugador: aparece el medidor, el filtro azul y pierde corazones.

## Cómo quedó H4 (Naranjoso y Mímico, primera versión)

Módulo `enemies.rs`. Dibujos provisorios (cuadrados de color) y números provisorios, todo `PROPUESTA`.

| Qué | Regla |
|---|---|
| Vista de Naranjoso | cono de 40° de media apertura y 300 px de alcance; no atraviesa sólidos ni 3 o más celdas de humo ([D-011](../07-audit/decision-log.md): la vista lee presentación) |
| Al verte | se detiene 0,6 s con la cabeza inclinada y después te persigue (130 px/s) |
| Si te pierde | va hasta donde te vio, espera 3 s y vuelve a su lugar (60 px/s); si un obstáculo le corta el paso, también te pierde |
| Mordida de Naranjoso | (ver los ataques, más abajo) **medio corazón (2 cuartos)** al alcanzarte persiguiendo, una cada 1,5 s; el período sin daño (D-148) la frena. Sin retroceso todavía ([I-24](../07-audit/ideas.md)) |
| Mímico | cofre sólido que muerde al tocarlo: **3 cuartos**, más que Naranjoso porque no se ve venir, sin matar de golpe desde vida llena ([Q-132](../07-audit/open-questions.md), sigue abierta: esto es la propuesta aplicada). Queda rojizo al morder |
| Vida propia | Naranjoso 2 corazones y el Mímico 3 (`Health`); todavía nada les hace daño |
| Inspección | ambos tienen `Inspectable` y `HtmlSource`: Naranjoso dice `class="friendly"` con `data-behavior="bite"`; el Mímico dice `class="chest"` con `data-type="mimic"` |

- **Reinicio y pausa:** al morir los dos vuelven a su lugar (se rearman con la sala); con el Hacker Mode abierto se congelan.
- **Naranjoso no es un `Collider`:** la simulación toma todo `Collider` por pared y desplazaría el agua y la arena. Tiene su propia caja (`Body`) y camina por el material sin apartarlo.
- **Ubicación de prueba:** Naranjoso a la derecha, sobre el estanque de la demo (x = 300), y el Mímico antes del estanque (x = 160). El jugador llega a ese lado caminando y saltando (sube el pedestal, salta sobre la caja y baja del otro lado): lo comprueba una prueba de `codex_game`. Se había dicho antes que no llegaba; era un error, nadie lo había probado.
- **Todavía no:** que floten en el agua ni los lleve la corriente, trepar o saltar obstáculos, patrullar o investigar ruidos ([I-32](../07-audit/ideas.md)), rodar ([I-25](../07-audit/ideas.md)), la patada y el empuje, y que lo mate o ahuyente algo. Los textos de la slice que dicen "1 corazón" siguen sin cambiar hasta que se confirme el medio corazón.
- **Verificado:** 12 tests de `enemies.rs` (cono, alcance, sólido, humo, quedarse quieta, alerta, perseguir y morder, no repetir la mordida, rendirse y volver, Mímico, pausa, reinicio); la suite completa pasa. A ojo solo vi el dibujo de Naranjoso y la mordida del Mímico en una prueba anterior, con el Mímico en otro lugar.

## Cómo quedaron los ataques (H4, segunda parte)

`PROPUESTA`, números provisorios en constantes de `enemies.rs` y `movement.rs`. Cambia lo de la primera parte: el Mímico ya no muerde al tocarlo y Naranjoso ya no muerde de golpe.

| Ataque | Cómo es |
|---|---|
| **Mordida de Naranjoso** | al alcanzarte persiguiendo se agranda y tiembla 0,35 s (el aviso) y recién ahí muerde medio corazón; si en ese tiempo te corriste, muerde al aire. Una mordida cada 1,5 s. No empuja ([I-25](../07-audit/ideas.md)) |
| **Rodada de Naranjoso** | si te ve a media distancia (110 a 280 px) se encoge y vibra 0,6 s (el aviso), después rueda hasta 1 s a 340 px/s hacia donde estabas. Si te toca: **un cuarto de corazón y un empujón** hacia adelante y arriba. Si choca con algo o no te toca, termina; no vuelve a rodar hasta pasados 3 s |
| **Mordida del Mímico** | es un cofre: tocarlo no hace nada. Cuando lo quieren **abrir** (`E` a menos de 24 px) muerde 3 cuartos ([Q-132](../07-audit/open-questions.md), sigue abierta) y queda despierto: desde ahí muerde a quien se quede pegado, cada 1,5 s |
| **Empujón** | mensaje `Knock { target, impulse }` en `codex_world`: le da al jugador esa velocidad y le quita el control (caminar y saltar) 0,3 s mientras se va frenando; sirve para cualquier golpe que empuje ([I-24](../07-audit/ideas.md): más adelante según la fuerza del golpe) |

- **Todavía no:** la patada y el empuje del jugador a los enemigos, que se esquive rodando por encima o que se estrelle la rodada de Naranjoso contra una pared y quede aturdido, y que rodar dependa de la vida o la especie ([I-30](../07-audit/ideas.md)).
- **Verificado:** 12 tests nuevos (aviso de la mordida y esquive, aviso de la rodada y empujón, el empujón quita el control y se acaba, Mímico dormido que no muerde al tocarlo, que muerde al abrirlo y no desde lejos, y despierto que sigue mordiendo); la suite completa pasa. Como el jugador todavía no llega al lado derecho de la sala, no pude verlos animados en el juego: los avisos (agrandarse, encogerse y girar al rodar) están probados por la lógica, no a ojo.

## Cómo quedó H5 (curación y santuarios, primera versión)

Módulo `sanctuary.rs`. `PROPUESTA`; lo que falta decidir está en [Q-135](../07-audit/open-questions.md#q-135).

| Qué | Regla |
|---|---|
| Dónde | un santuario en la sala, a la izquierda del inicio (x = −450), dibujo provisorio: un pilar menta que brilla |
| Cómo se usa | `E` a menos de 40 px. Más corto que pulsar un botón (80 px) para que quien pulsa `E` por un botón creado junto al inicio no descanse sin querer |
| Qué hace | lo vuelve el **santuario activo** (ahí se reaparece al morir, [runs-and-death](../03-systems/runs-and-death.md)) y la **Energy vuelve a su base** ([resources](../03-systems/resources.md), mensaje `Rested`) |
| Cuánto cura | **un corazón (4 cuartos)**, sin pasar el máximo |
| Escasez | cura **una sola vez**: queda apagado (gris) hasta que se muera y la sala se rehaga. Descansar con la vida llena activa el santuario pero no gasta la cura |
| Al morir | el jugador reaparece 50 px a la derecha del santuario activo (si no hay ninguno, en el inicio, que coincide hoy) y el santuario vuelve a curar |

- **Contrato:** `codex_core::Rested` se emite al descansar. `codex_hack` lo lee (`restore_energy_on_rest`, en `editor.rs`) para devolver la Energy a su base, igual que con `RoomReset`: es el segundo cambio chico que hago del lado de Horacio.
- **Todavía no:** curación fuera de los santuarios (alimento, antídotos), corazones máximos ganables ([I-26](../07-audit/ideas.md)), el santuario como paso obligatorio que se repara ([D-123](../07-audit/decision-log.md)), la caja segura, varios santuarios por mundo y la animación de descansar. Tampoco hay un cartel de "E: descansar" (necesita la fuente de texto del juego).
- **Verificado:** 10 tests nuevos de `sanctuary.rs` (cura un corazón y activa; cura una vez; con vida llena no gasta; tope; lejos y sin `E` no pasa; `E` en el punto de inicio no descansa por accidente; anuncia el descanso; muerto no descansa; reaparece en el santuario activo y se renueva; sin santuario vuelve al inicio) y 1 de `codex_hack` (Energy a su base); la suite completa pasa. **No lo vi en el juego**: la ventana no tomó el foco para la prueba de teclado.

## Verificación a ojo de H4 y H5

Con el juego corriendo, cruzando la sala saltando (capturas en secuencia): **se ve** el santuario menta a la izquierda, el Mímico (bloque marrón) y Naranjoso (cuadrado naranja) a la derecha; Naranjoso responde al jugador: se inclina, rueda y queda frenado contra el Mímico, y el panel del Scanner muestra `NARANJOSO_01`. **No se vio** una mordida ni la rodada que da en el jugador (el jugador cruzó por arriba y por detrás de Naranjoso, que mira a la izquierda), ni el santuario curando (no se pulsó `E` ahí). Esas siguen cubiertas solo por tests.

## Decisiones propuestas

`PROPUESTA`, para revisar antes de programar:

- **Corazón entero o medio corazón.** El fuego hace daño continuo y el corazón es una unidad grande. Se propone guardar la vida en **medios corazones** (6 en total al empezar) y mostrar corazones enteros: así un golpe de Naranjoso son 2 y el fuego puede sacar de a 1.
- **Ritmo del fuego.** Medio corazón cada ~0,7 s tocando una llama, con un **período de gracia** de ~1 s tras cualquier golpe (parpadeo del sprite). Los números se ajustan jugando.
- **Los golpes empujan.** Un golpe da un pequeño empujón, igual que la patada ([D-015](../07-audit/decision-log.md)); en H1–H3 solo el fuego, sin empujón.
- **La vida es un componente propio.** Vive en `codex_world` (o en `codex_core` si Horacio lo necesita para el Scanner) y **no** se expone como propiedad editable. Si el Scanner la muestra, es de solo lectura.

## Lo conversado el 2026-12-18

Respuestas de Arturo y lo que se propone con ellas (`PROPUESTA`; lo decidido tiene su `D-xxx`).

**Decidido**
- Período sin daño tras un golpe: ~1 s, también para el fuego ([D-148](../07-audit/decision-log.md#d-148)).
- Vida en cuartos mostrada con corazones ([D-150](../07-audit/decision-log.md#d-150)); se mantiene el roguelite y la sala se reinicia al morir ([D-151](../07-audit/decision-log.md#d-151)); asfixia con medidor de aire que aparece solo cuando falta ([D-152](../07-audit/decision-log.md#d-152)).
- La muerte se muestra con un fundido breve ([D-149](../07-audit/decision-log.md#d-149)).

**Unidad de vida (Q-127, [I-27](../07-audit/ideas.md)).** Se guardaría en **cuartos de corazón** (3 corazones = 12 cuartos) y se dibujaría con corazones: el fuego y la asfixia sacan de a un cuarto, un golpe normal de a medio o uno, una explosión un tercio de la vida inicial (4 cuartos). Los corazones se leen rápido y encajan con "subir medio corazón" y los corazones que solo curan; una barra con porcentaje escala mejor si más adelante hay mucha diferencia entre enemigos. Con cuartos se puede cambiar la vista a barra sin tocar las reglas. A confirmar.

**Regla de diseño propuesta:** en la slice **nada mata de un golpe desde la vida llena**. El peligro es acumular golpes con poca vida, no un golpe suelto. Por eso la mordida de Naranjoso no debería ser un corazón entero si se puede quedar acorralado: se propone **medio corazón (2 cuartos)**, con un breve retroceso tras morder y el período sin daño de [D-148](../07-audit/decision-log.md#d-148). Esto cambia lo que dicen la [especificación](vertical-slice-spec.md) y [the-way-home](../04-content/quests/the-way-home.md) ("1 corazón", "quedan 2 corazones"); si se acepta, se registra como decisión y se actualizan esos textos.

**Naranjoso ([I-25](../07-audit/ideas.md)).** Dos ataques: la **mordida** (no empuja) y **rodar** (empuja y molesta). Se propone: si te alcanza, muerde; si te esquivás o estás lejos, rueda para alcanzarte y, si te toca, empuja y quita medio cuarto o un cuarto. Rodar necesita un aviso visual antes de arrancar. La patada le hace poco daño pero no lo mata en la slice ([D-132](../07-audit/decision-log.md)). El enemigo necesita su propia vida.

**Mímico.** La pregunta sobre su daño quedó sin responder ([Q-132](../07-audit/open-questions.md#q-132)); la respuesta sobre "un corazón entero" era sobre Naranjoso. Hoy el Mímico es solo un cofre que muerde; Arturo propone que imite también a otros según el contexto ([I-28](../07-audit/ideas.md)); queda decidido que es **un solo Mímico con varias formas** ([D-154](../07-audit/decision-log.md#d-154)), con variantes que dan premio y quizá más fuertes. Se propone más que Naranjoso (porque no se ve venir y castiga no inspeccionar), sin matar de golpe.

**Empuje ([I-24](../07-audit/ideas.md)).** Cada fuente de daño lleva su empuje: mordida y manotazo, ninguno; golpe o escopetazo, poco; explosión, mucho.

**Muerte y reinicio de la sala (Q-130).** Lo que se tiene definido es un roguelite: al morir se vuelve al último santuario, se conserva lo aprendido y lo confirmado, y el tramo se regenera ([runs-and-death](../03-systems/runs-and-death.md)). Eso ya responde "una sola vida con logros guardados". Para que no se sienta injusto en un juego que enseña a programar, la protección está en tres cosas: el **colchón de vida** (3 corazones, nada mata de golpe, período sin daño), el **Hacker Mode que pausa el mundo** (inspeccionar es seguro) y el **santuario**. Se propone mantener eso y reiniciar la sala al morir; la penalidad la pone la regeneración del tramo, no morir rápido.

**Asfixia ([I-18](../07-audit/ideas.md), Q-131).** Si se queda sin corazones, muere. Un **medidor de aire aparece solo cuando falta oxígeno**; se vacía bajo el agua o bajo materiales que tapan la cabeza y se llena al volver al aire. Con el medidor vacío hace daño en cuartos, como el fuego, y un filtro de color leve sobre la pantalla avisa. El filtro puede reutilizar la neblina del humo. Hasta tener oxígeno en la simulación, "falta aire" se mediría con las celdas de la cabeza.

**Curación ([I-26](../07-audit/ideas.md)).** Pocas formas y descubribles: el santuario cura una cantidad razonable, no todo; objetos que se encuentran, combinan o cocinan; corazones que suben el máximo (quests, cofres, escondidos) y otros que solo curan. La slice solo necesita el santuario. Hay que revisar que no se vuelva una espiral de vida baja sin cura ni castigue a quien inspecciona mucho.

**Fuego sobre el jugador ([I-19](../07-audit/ideas.md)).** Estado "en llamas" que **empeora** si seguís en el fuego y, al salir, dura un rato salvo que lo apagues con agua o arena; aceite o madera lo empeoran. Un jugador mojado no prende, igual que la caja de madera: refuerza la lección de S1. Se puede reutilizar `Burnable`.

**Vida máxima ([I-26](../07-audit/ideas.md)).** Se parte con 3 corazones; los aumentos se ganan (quests, cofres, escondidos).

## Lo que se queda afuera (por ahora)

Caídas con daño (no están en la slice), ácido y electricidad, ahogo y asfixia ([I-18](../07-audit/ideas.md)), curación (comida, bayas), Energy, santuarios, pérdida de objetos, jefes. Cada uno entra cuando exista lo que lo necesita.

## Preguntas abiertas

| Pregunta | Texto | Propuesta |
|---|---|---|
| [Q-127](../07-audit/open-questions.md#q-127) | ¿Medios corazones o corazones enteros? | Medios por dentro, enteros a la vista |
| [Q-128](../07-audit/open-questions.md#q-128) | ¿Cuánto dura la invulnerabilidad tras un golpe? ¿Aplica al fuego? | ~1 s; el fuego también respeta el período de gracia |
| [Q-129](../07-audit/open-questions.md#q-129) | ¿Se muestra la muerte (animación, fundido) o es un corte? | Fundido breve; la animación de muerte llega con el arte |
| [Q-130](../07-audit/open-questions.md#q-130) | ¿Los materiales de la sala (arena, agua) se reinician al morir? | Sí, la sala vuelve a su estado inicial como en la plantilla de W0 |
| [Q-131](../07-audit/open-questions.md#q-131) | Si el jugador queda atrapado (rodeado de arena) sin poder moverse, ¿muere? | No en H1–H3; revisar con la barra de aire |

## Revisión contra los riesgos

A revisar contra [game-breaking-risks](../07-audit/game-breaking-risks.md) antes de decidir: morir en bucle (reaparecer dentro del fuego o encerrado), perder progreso confirmado al reiniciar la sala, y que el daño de un material no se entienda (necesita feedback, [D-087](../07-audit/decision-log.md)).
