# Changelog

Todos los cambios relevantes de THE CODEX se anotan acá. El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones siguen [SemVer](https://semver.org/lang/es/) con tags `vX.Y.Z`.

Mientras el juego esté en prototipo la versión es `0.x`: `v1.0.0` queda para el lanzamiento oficial. Cómo y cuándo se versiona: ver [Flujo de ramas y versiones](CLAUDE.md#flujo-de-ramas-y-versiones).

## [Sin publicar]

### Corregido
- **El hueso suelto del Esqueleto ya no atraviesa la arena** (K-06): se apoya en la superficie de un montón de arena o ceniza, sube a la superficie si quedó metido y, si se va la arena que lo sostenía, vuelve a caer; también cae rápido sin clavarse.

## [0.34.0] - 2027-01-01

### Añadido
- **Al Esqueleto lanzar le cuesta un hueso** (E-2 del [plan de criaturas](docs/06-production/creatures-plan.md), [D-199](docs/07-audit/decision-log.md#d-199)): se arma con **5 huesos** (provisorio) y cada lanzamiento gasta uno; sin huesos no lanza y, al tirar el último, **se desarma**. Al rearmarse recupera los 5. **El hueso que falla queda suelto en el suelo**: cae y se apoya sobre lo que tenga debajo (piso, pedestal o la cara de arriba de una caja) y, si queda metido en un sólido, sube a apoyarse encima o sale por el costado. El Esqueleto **lo recoge al tocarlo** y, al volver a su puesto, **va a buscar** el que tiró si está a menos de 240 px. Con **2 huesos o menos camina cojeando** (`limping`). Que el hueso suelto vuelva saltando hacia su cuerpo queda para E-4.

### Documentación
- **Los huesos del Esqueleto no son infinitos** ([I-69](docs/07-audit/ideas.md#i-69)): idea de que, al desarmarse, sus huesos vuelvan al montón rodando o saltando (y se esfumen si algo los bloquea), y de que a futuro se puedan agarrar, tirar o moler en polvo de hueso. Anotada sin decidir.
- **El hueso suelto atraviesa la arena** (K-06, arreglado después): problema conocido anotado, con su causa probable y cómo arreglarlo.

## [0.33.0] - 2027-01-01

### Añadido
- **El Esqueleto usa cuatro hojas más** (E-1 del [plan de criaturas](docs/06-production/creatures-plan.md)): se **sobresalta** al verte (`standing_wakeup`) y después te mira quieto, muestra el **golpe recibido** en los primeros 0,3 s del período sin daño (`hurt`), **aterriza** un instante al volver al piso (`landed`) y, quieto en su puesto, se pone **inquieto** cada tanto (`twitching`). Son solo dibujos. Quedan sin conectar `preparing_jump` (no salta) y `limping` (espera a contar huesos, E-2).

### Cambiado
- **El código se escribe en una consola debajo del suelo** ([D-206](docs/07-audit/decision-log.md#d-206)): con el Hacker Mode abierto, abajo quedan la caja de NAVI y la caja `ESCRIBIR`, con la línea coloreada por tramos, la **vista previa** de lo que hará `Ctrl+Enter` y su costo, el resultado con su ícono y las teclas.
- **Los datos del objeto se leen junto a él** ([D-206](docs/07-audit/decision-log.md#d-206)): una tarjeta muestra su HTML con un atributo por renglón, su material y su dureza; `escucha` y `evento` son etiquetas unidas al mecanismo, la línea al control se vuelve menta cuando el mecanismo responde y los demás objetos al alcance muestran su nombre. Desaparece el panel de arriba a la derecha.
- **Todo lo visible está hecho de código** ([D-206](docs/07-audit/decision-log.md#d-206)): al abrir el Hacker Mode los objetos, enemigos y materiales de la pantalla pasan a dibujarse con letras (las de su HTML; los materiales en su color), con un borde que sigue la silueta (menta el elegido), sobre un fondo violeta con lluvia de caracteres.
- **La Energy se lee en el HUD:** número junto a la barra y, con una línea escrita que cuesta, los puntos que se gastarían y `-n al aplicar`. La barra de oxígeno baja para no taparlos.
- El aviso del Codex pasa abajo a la derecha mientras el Hacker Mode está abierto.

### Documentación
- **Relaciones entre criaturas** ([I-68](docs/07-audit/ideas.md#i-68)): idea de que tengan miedo o agresividad entre sí, como en Rain World. Anotada sin decidir.
- **Las primeras etiquetas** ([D-205](docs/07-audit/decision-log.md#d-205), resuelve [Q-210](docs/07-audit/open-questions.md#q-210)): se desbloquean al verlas por primera vez en un objeto ya hecho, antes de la sala que las pide, con una frase de NAVI y un primer código para completar. Destraba el registro de etiquetas (N-4) de Horacio.

## [0.32.1] - 2027-01-01

### Añadido
- **El Naranjoso frena y parpadea** (N-1 del [plan de criaturas](docs/06-production/creatures-plan.md)): al terminar una rodada, sea porque se agotó, chocó con algo o le pegó al jugador, se dibuja un cuarto de segundo de **frenada** (`roll_stop`); y quieto, tranquilo y sin ver a nadie **parpadea** cada tanto (`blink`), cada uno con su propio ritmo. Son solo dibujos: no cambian lo que hace. Eran hojas del pack ya copiadas y sin conectar.

### Documentación
- **El Naranjoso calmado** ([D-203](docs/07-audit/decision-log.md#d-203)): mismo dibujo con el detalle de NULL (ojos negros con pupila de rojo error) y patrulla de arranque. Se anota la **sociedad de Naranjosos y su ciudad** como idea ([I-67](docs/07-audit/ideas.md#i-67)) y dos preguntas ([Q-212](docs/07-audit/open-questions.md#q-212), [Q-213](docs/07-audit/open-questions.md#q-213)). [D-204](docs/07-audit/decision-log.md#d-204) confirma que la marca de NULL la lleva el hostil y desaparece al calmarlo, y anota la opción de que los Naranjosos no mueran sino que vuelvan de la nube.

## [0.32.0] - 2026-12-28

### Añadido
- **La madera que se consume deja ceniza y humo** (A-ASH paso 2, [D-182](docs/07-audit/decision-log.md#d-182), [D-200](docs/07-audit/decision-log.md#d-200)): un objeto de madera que arde hasta agotar su combustible ya no desaparece sin más; en la caja que ocupaba deja **ceniza en la mitad de sus celdas** y **humo en cerca de un cuarto**, y el resto se disuelve. La ceniza cae y se apila (o flota en el agua). Si el agua lo apaga antes, no deja nada. Los porcentajes son constantes provisorias: queda por medir si conviene 50 o 75 % de ceniza. Para esto, `codex_sim` suma `Grid::crumble`.

## [0.31.0] - 2026-12-28

### Añadido
- **El aguante** (A-STAM, [D-200](docs/07-audit/decision-log.md#d-200), [Q-191](docs/07-audit/open-questions.md#q-191)): contrato `Stamina` en `codex_core` (barra de 100) que lleva el jugador. La patada cargada **cuesta 35**; sin aguante **no sale cargada, sale simple, y nunca quita vida**. Se recupera sola tras medio segundo sin gastar, **30 por segundo quieto y 10 caminando**, y se llena al reaparecer. Una **barra fina junto al jugador** aparece solo si falta aguante y convive con la del aire. Los números son provisorios.

## [0.30.0] - 2026-12-28

### Añadido
- **La patada cargada rompe lo frágil y suelta sus unidades** (A-DROP, [D-181](docs/07-audit/decision-log.md#d-181), [D-200](docs/07-audit/decision-log.md#d-200)): un `div` de madera aguanta 2 patadas cargadas y suelta 1 madera; la caja grande de la sala, 3 y 4 madera; un bloque débil se rompe con 3 simples y suelta su material. El daño se acumula, no se repara solo y se ve como un oscurecimiento provisorio. La piedra y el metal no se rompen. Con `F4` aparece un bloque débil de piedra para probarlo. El Mímico todavía no (hoy la patada no lo alcanza, [Q-211](docs/07-audit/open-questions.md#q-211)).

## [0.29.0] - 2026-12-28

### Añadido
- **El `div` de ceniza** ([D-182](docs/07-audit/decision-log.md#d-182), B-ED8): `<div data-material="ash">` derrama hasta 256 gotas de la bolsa por 3 de Energy, como la arena, y la ceniza flota en el agua. La bolsa acepta ceniza. 
- **La ceniza sostiene, entierra y ahoga como la arena** ([D-202](docs/07-audit/decision-log.md#d-202)), y la bolsa la junta del piso con `E`. La bolsa vacía toma el material que más toques. La que flota en el agua no sostiene.
- **Tecla de prueba `Shift+F10`:** guarda en el inventario una bolsa llena de ceniza.

## [0.28.0] - 2026-12-28

### Añadido
- **Feedback del código en tres niveles** ([D-201](docs/07-audit/decision-log.md#d-201)): un ícono por resultado sobre lo creado o el botón pulsado y en el panel del Hacker Mode; una frase de NAVI la primera vez que algo falla y otra al tercer fallo seguido; y cuatro entradas nuevas del Codex (`SyntaxError`, `Denied`, `Unsupported` y `NoEffect`). Falta el sonido.

### Cambiado
- **NAVI también comenta los botones sin efecto fuera de la compuerta.**

### Corregido
- **La lista del Codex mantiene su ancho:** el texto del detalle la angostaba y los títulos se cortaban en varios renglones.

## [0.27.0] - 2026-12-28

### Añadido
- **La celda de ceniza en la simulación** ([D-182](docs/07-audit/decision-log.md#d-182), [D-200](docs/07-audit/decision-log.md#d-200)): granular como la arena, cae por el aire y el humo, se apila en el suelo, **flota en el agua** y no sofoca el fuego. Todavía no se la puede derramar ni la deja la madera al arder (siguen los pasos de A-ASH). Color provisorio, a la espera del arte.

### Cambiado
- **El Naranjoso patea, no muerde, también en el código** ([D-199](docs/07-audit/decision-log.md#d-199)): `NARANJOSO_BITE`, `Mood::Bite` y el resto de sus nombres pasan a `KICK`; el Mímico sigue mordiendo. No cambia ningún comportamiento.

### Documentación
- **Taller de criaturas, respuestas de Arturo** ([D-197](docs/07-audit/decision-log.md#d-197), [D-199](docs/07-audit/decision-log.md#d-199), [D-200](docs/07-audit/decision-log.md#d-200)): rango y papeles, guardianes con pelea de jefe, las fichas de Naranjoso, Esqueleto y Hada, valores provisorios de romper, ceniza y aguante, y el [plan de implementación](docs/06-production/creatures-plan.md). Ideas [I-58](docs/07-audit/ideas.md#i-58) a [I-66](docs/07-audit/ideas.md#i-66) y preguntas [Q-205](docs/07-audit/open-questions.md#q-205) a [Q-209](docs/07-audit/open-questions.md#q-209).
- **Horacio confirma dos puntos de [D-199](docs/07-audit/decision-log.md#d-199)** (etiquetas que se desbloquean y atajo del Esqueleto) y se abre [Q-210](docs/07-audit/open-questions.md#q-210), sobre cómo se consiguen las primeras etiquetas.

## [0.26.0] - 2026-12-27

### Cambiado
- **El panel del Hacker Mode va arriba a la derecha** (antes, centrado en vertical), con el mismo aire arriba que al costado y por encima del globo de NAVI ([D-198](docs/07-audit/decision-log.md#d-198)).
- **El panel del Hacker Mode ocupa menos:** 420 px de ancho (antes 520), letra de 12 a 16 px (antes de 14 a 20) y menos aire entre secciones.

### Añadido
- **NAVI, primer recorte** ([D-198](docs/07-audit/decision-log.md#d-198)): un globo abajo de la pantalla, con un retrato de píxeles que se completa con su nombre, con las líneas de la sala de pruebas (saludo, primer salto, Mímico, santuario, compuerta, botones, Naranjoso e inscripción), el nombre que pasa a `N _ _ _` y comentarios encadenados ante los botones equivocados en la compuerta. El globo no se va solo y muestra la tecla: `Q` avanza y cierra (`Ctrl+Q` en Hacker Mode). La bienvenida y la N frenan la sala hasta cerrarlas. Tecla de prueba `F3`: olvida lo dicho.

### Corregido
- **El test del volcado ya no falla de a ratos:** mide las gotas que salen mientras se mantiene el click, sin restar las que el frasco vuelve a juntar al soltarlo.

### Documentación
- **Diseño y plan de NAVI** ([diseño](docs/superpowers/specs/2026-12-26-navi-dialogue-design.md), [D-198](docs/07-audit/decision-log.md#d-198)).
- **Taller de criaturas** ([creature-workshop](docs/04-content/creature-workshop.md), [Q-199](docs/07-audit/open-questions.md#q-199), [I-57](docs/07-audit/ideas.md#i-57)): 18 fichas con **rango** (común o guardián) y papel (combate, mixto, puzzle de sala o compuerta grande), qué se aprende al **estudiarla** (cuatro capas en el Codex), qué desbloquea para los niveles siguientes y preguntas con opciones para decidir juntos; más quince reglas comunes (qué es cortar el control de NULL, qué hace la patada con una compuerta, pistas, progreso, estudiar, desbloquear, guardianes, bestiario en el Codex, generador y **entrar en una criatura invocada**, [I-58](docs/07-audit/ideas.md#i-58)). [D-197](docs/07-audit/decision-log.md#d-197) registra las respuestas de Arturo a esas reglas (la pelea de jefe tras el puzzle, entrar en la versión chica de una criatura común) y abre [Q-205](docs/07-audit/open-questions.md#q-205) a [Q-208](docs/07-audit/open-questions.md#q-208) e [I-59](docs/07-audit/ideas.md#i-59). [I-60](docs/07-audit/ideas.md#i-60) anota que los objetos se comporten como materiales (rodar, explosiones, caer empujados).

## [0.25.0] - 2026-12-23

### Añadido
- **Volcar con el click izquierdo** ([D-194](docs/07-audit/decision-log.md#d-194), [D-196](docs/07-audit/decision-log.md#d-196)): mantener el click vuelca el frasco o la bolsa de la mano, unas 150 gotas por segundo, hacia donde está el cursor. El recipiente se inclina hacia el suelo y el chorro sale con impulso y curva: cada gota se vuelve material al tocar algo.
- **Juntar granulares con `E`** ([D-195](docs/07-audit/decision-log.md#d-195), [D-196](docs/07-audit/decision-log.md#d-196)): la bolsa junta arena mientras se mantiene `E`, de lo que toca los pies. El frasco sigue juntando agua sola, a media altura.
- **Costos con material en el editor** ([D-181](docs/07-audit/decision-log.md#d-181), [D-183](docs/07-audit/decision-log.md#d-183)): el `div` descuenta la unidad de madera o piedra del inventario, o las gotas del recipiente en la mano, además de la Energy. Sin material, lo rechaza y dice qué le falta. Falta la ceniza.
- **`div` de piedra** ([D-183](docs/07-audit/decision-log.md#d-183)): `data-material="stone"` crea un sólido que se hunde en el agua.
- **Nivel del recipiente en el HUD** ([D-181](docs/07-audit/decision-log.md#d-181), [D-184](docs/07-audit/decision-log.md#d-184)): la Energy se ve como barra debajo de los corazones, con el ícono del recipiente y su nivel al costado.
- **Teclas de prueba** ([D-194](docs/07-audit/decision-log.md#d-194)): `F10` guarda una bolsa vacía en el inventario y `F12` tira una piedra adelante del jugador.

### Cambiado
- El frasco se sostiene a media altura del cuerpo, no a la altura de los pies: junta lo que llega ahí ([D-194](docs/07-audit/decision-log.md#d-194)).
- La herramienta de prueba S1 ya no pinta agua con el botón izquierdo ni arena con el derecho, porque el izquierdo vuelca. Queda el fuego con el botón del medio ([D-196](docs/07-audit/decision-log.md#d-196)).
- **La tecla de prueba de los objetos pasa de `F10` a `F4`** (la caja liviana, el bloque pesado y el brasero de [D-189](docs/07-audit/decision-log.md#d-189)): `F10` queda libre para la bolsa vacía de prueba del volcado, y no hacían las dos cosas con una pulsación.

### Documentación
- **Contrato de la mano** ([D-194](docs/07-audit/decision-log.md#d-194), [hand-contract](docs/05-technical/hand-contract.md)): `SpawnMaterial` lleva tope de gotas, origen y velocidad; `MaterialPoured` responde con las celdas llenadas (`div`) o las gotas lanzadas (volcar); `Container::remove` y `DIV_DROPS = 256`.

## [0.24.0] - 2026-12-21

### Añadido
- **Patada, empujar y agarrar ([D-189](docs/07-audit/decision-log.md#d-189), A-KICK y A-PUSH):** `F` patea; mantener `F` carga una patada que daña y empuja más. La patada desarma al Esqueleto sin lastimarlo y hace daño a Naranjoso: si rueda, le cambia el rumbo y sigue rodando, y un rato después lastima a otro enemigo que se lleve por delante. Los objetos con peso se empujan al caminar contra ellos: lo liviano fácil, lo pesado cuesta, varias cajas suman su peso y algunas no se mueven; una patada manda lejos lo liviano. `E` agarra una caja (una sola, hasta cierto peso), la lleva delante del jugador, que camina más lento, y la suelta. `F10` pone cajas de prueba. Destello y barra de carga provisorios; la patada cargada todavía no gasta aguante ([D-192](docs/07-audit/decision-log.md#d-192)). **Los enemigos ahora se eliminan al quedarse sin vida** (Naranjoso deja su dibujo «Squished» del pack original medio segundo; los demás, el suyo aplastado, provisorio; Naranjoso pateado sale despedido con su dibujo «Smacked»): antes quedaban en pie con 0 de vida, caminando, y la patada dejaba de afectarlos; la sala los trae de vuelta al reiniciarse. **Parado sobre la pila de huesos del Esqueleto**, la pila se queda en la pila: antes el dibujo quedaba clavado en el primer cuadro de la caída hasta salir de encima.
- **Al morir se pierde el contenido de los recipientes** ([D-187](docs/07-audit/decision-log.md#d-187)): el frasco o la bolsa en la mano y los del inventario quedan vacíos, y los que dejaste tirados en el mundo vuelven vacíos al inventario. Los recipientes se conservan; lo agarrado se suelta. Las unidades del inventario no se tocan.
- **Esqueleto en el aire:** muestra el dibujo del salto del pack original cada vez que está en el aire (los saltitos al cavar en la arena, un escalón, una caída), fuera del agua. Se copiaron del pack (CC0) sin conectar las demás hojas que faltaban del Esqueleto, de Naranjoso (`Blink`, `Roll_Stop`), el Hada y el Pingüino ([I-54](docs/07-audit/ideas.md#i-54)).

### Documentación
- **Patada, empujar y agarrar ([D-189](docs/07-audit/decision-log.md#d-189)):** alcance del primer paso (patada contra enemigos y empujar; romper queda para A-DROP). La patada desarma al Esqueleto y **se quita la regla de que no se puede eliminar a Naranjoso a patadas**: patearlo mientras rueda lo daña y lo desvía. Preguntas nuevas Q-187 a Q-190 (¿Energy o aguante?, la cabeza del Esqueleto, pesos, qué pasa con Naranjoso), idea I-51 (física con giro y arrojar), y [arte pendiente](docs/00-overview/art-pending.md) para ir dibujando. **D-190:** la cabeza del Esqueleto rueda y, si no se recoge a tiempo, se pierde en humo violeta. Ideas I-52 (invocar criaturas liberadas como aliadas) e I-53 (dos finales), y una propuesta de historia en el bestiario: las criaturas son datos que vuelven a la nube. **D-191:** esa idea queda como historia firme: el mundo digital es la web caída y las criaturas son datos e IAs cautivas de NULL que se liberan al vencerlas. **D-192:** la patada cargada gasta aguante, no Energy (reemplaza el uso E2 de D-032); aguante en Q-191 y tarea A-STAM.

## [0.23.0] - 2026-12-20

### Corregido
- **Esqueleto, tras probarlo ([D-188](docs/07-audit/decision-log.md#d-188)):** tocarlo ya no lastima (su ataque es el hueso, que ahora también lanza de cerca); el hueso sale de la mano a mitad de la animación y no al final; hecho pila de huesos no se mueve ni escala si lo cubre la arena hasta renacer; el pisotón deja de confundirse con un golpe; y la arena y las paredes frenan el hueso, como la caja del medio, y bajo el agua va lento y decae pesado hacia el piso. **F8** pone cada Esqueleto más lejos que el anterior, para que varios no queden apilados y tiren los huesos en el mismo instante.
- **Naranjoso y el Esqueleto cavan a saltitos** al salir de la arena, un impulso cada medio segundo, en vez de subir parejo y rápido como si se trasladaran.

### Añadido
- **Pestaña *Inventario* del Codex** ([D-184](docs/07-audit/decision-log.md#d-184), [D-185](docs/07-audit/decision-log.md#d-185)): `I` abre el Codex en el inventario y `←`/`→`, `C` o `I` cambian de pestaña. La lista muestra el recipiente en la mano, las unidades y los recipientes guardados; `Enter` equipa o guarda y `G` tira. `codex_core` suma `Hand`, `Container`, `Inventory` y `DropInWorld`, y el jugador siempre trae mano e inventario.
- **Recoger con `G` y juntar desde la mano** ([D-184](docs/07-audit/decision-log.md#d-184), [D-185](docs/07-audit/decision-log.md#d-185)): `G` recoge la unidad suelta más cercana al alcance. El frasco o la bolsa equipados juntan solos unas 150 gotas por segundo de lo que llega a su caja, al costado del jugador y cerca de los pies, y se ven ahí como un rectángulo de color. El agua y la arena juntadas salen de la grilla: no se crean ni se pierden. Como herramientas de prueba, `F7` tira una madera delante del jugador y `F9` guarda un frasco vacío en el inventario.
- **La parte del mundo del contrato de la mano** ([D-185](docs/07-audit/decision-log.md#d-185)): `Grid::take_in` saca celdas de una zona empezando por arriba; el mundo atiende `CollectMaterial` (saca agua para el frasco o arena para la bolsa y responde con `MaterialCollected`) y `DropInWorld` (pone una unidad suelta o un recipiente con cuerpo físico, que cae y flota). Al morir, las unidades tiradas se van con la sala ([D-187](docs/07-audit/decision-log.md#d-187)). Lo tirado desde el inventario ya aparece en el mundo, como un rectángulo de color. `codex_core` suma `LooseUnit`, `CollectMaterial`, `MaterialCollected` y `COLLECT_DROPS_PER_SEC`.
- **Pisar al Esqueleto lo desarma ([D-186](docs/07-audit/decision-log.md#d-186)):** caerle encima lo deshace en una pila de huesos y hace rebotar un poco al jugador, sin lastimarlo. Pisar la pila (o quedarse sobre ella) la mantiene desarmada; si pasan 4 segundos sin pisarla, renace. Chocarlo de costado sigue lastimando. Plan de preguntas del Esqueleto en [Q-183](docs/07-audit/open-questions.md#q-183) a [Q-186](docs/07-audit/open-questions.md#q-186) y la idea [I-50](docs/07-audit/ideas.md#i-50).
- **El Esqueleto, segunda especie ([D-179](docs/07-audit/decision-log.md#d-179), [D-180](docs/07-audit/decision-log.md#d-180)):** camina cojeando hacia donde te vio, avisa y **lanza un hueso en arco** (con aviso, se esquiva moviéndose), daña al tocarte, y al recibir daño **se desarma** en una pila de huesos y se rearma al rato. No salta ni se asfixia: usa la percepción, la locomoción y la física compartidas y omite lo que no tiene. Dibujos de «3 - Skeleton» de *Sprite Pack 6* (GrafxKid, CC0). Todavía no está en la sala: **F8** lo pone delante del jugador para probarlo. Números provisorios.

### Cambiado
- La física de los enemigos deja de ser exclusiva de Naranjoso: la usa cualquier enemigo con cuerpo y perfil (`BodyProfile`).

### Documentación
- **Lo tirado al morir** ([D-187](docs/07-audit/decision-log.md#d-187)): las unidades tiradas se van con la sala; los recipientes tirados vuelven vacíos al inventario, porque son herramientas.
- **Contrato de la mano** ([D-185](docs/07-audit/decision-log.md#d-185), [hand-contract](docs/05-technical/hand-contract.md)): tipos `Hand`, `Container`, `LooseUnit` e `Inventory` y mensajes `CollectMaterial`, `MaterialCollected` y `DropInWorld` en `codex_core`; el mundo saca las gotas de la grilla y el frente de código las suma al recipiente. **Tirar** (inventario) deja algo en el mundo y **soltar** (`E`) suelta lo agarrado. Las firmas de `Inventory` son estables. La parte del mundo la escribe Horacio y la revisa Arturo. Resuelve Q-182.
- **Recoger y equipar** ([D-184](docs/07-audit/decision-log.md#d-184)): `G` recoge las unidades sueltas (en joystick, `X`/▢ cuando lo más cercano es una unidad suelta). El inventario es una pestaña del Codex: `I` abre ahí, `←`/`→` cambian de pestaña, `Enter` equipa y `G` tira. El frasco o la bolsa en la mano juntan solos unas 150 gotas por segundo, y su nivel se ve junto a la Energy. Resuelve Q-179.

## [0.22.0] - 2026-12-20

### Añadido
- **Naranjoso se asfixia ([D-177](docs/07-audit/decision-log.md#d-177), E3 de [D-179](docs/07-audit/decision-log.md#d-179)):** con la cabeza bajo el agua o cubierta de arena se queda sin aire a los 6 segundos y pierde vida de a poco, como el jugador. Flotando con los ojos sobre el agua respira, así que solo le pasa si se sumerge a buscar al jugador o la arena la entierra. El tiempo de aire (6 s) es provisorio.

### Cambiado
- **`BodyProfile` y aire propio por especie (E3):** cuánto flota una especie (`water_lift`) sale de una constante de Naranjoso a un componente, y respira quien tiene su propio `Air`: el que no lo tiene (un esqueleto) no se asfixia. Sin otros cambios visibles.

### Cambiado
- **Ataques de los enemigos como datos (E2 de [D-179](docs/07-audit/decision-log.md#d-179)):** el alcance, el aviso, el enfriamiento, el daño y el empuje de la patada y la rodada de Naranjoso y de la mordida del Mímico salen del código del cerebro a un componente `Attacks` (`attacks.rs`). Una especie sin un ataque lo omite, y uno nuevo (el hueso del Esqueleto, [D-180](docs/07-audit/decision-log.md#d-180)) se agrega sin tocar a las demás. Sin cambios visibles.

### Cambiado
- **Locomoción de los enemigos compartida (E1 de [D-179](docs/07-audit/decision-log.md#d-179)):** el cerebro de Naranjoso ya no toca la velocidad: escribe un `Intent` (caminar hacia un punto, rodar, bajar al fondo) y un sistema compartido lo ejecuta con lo que la especie puede (`Locomotion`): caminar con el factor de la arena y el agua, saltar cuando algo la frena, rendirse tras tres saltos, bucear y salir de la arena. La dirección en que mira pasa a un componente `Facing`. Sin cambios visibles; la rendición tras los saltos la lee el cerebro un cuadro después.

### Cambiado
- **Percepción de los enemigos compartida (E0 de [D-179](docs/07-audit/decision-log.md#d-179)):** la vista (cono, alcance, sólidos y humo) y la cercanía salen de `naranjoso_ai` a `perception.rs`. Un sistema lee `Senses` y escribe `Perceived`, y el cerebro de la especie solo lo lee. Sin cambios visibles: Naranjoso se comporta igual y los tests de visión pasan sin tocarlos.

### Documentación
- **Los materiales como unidad** ([D-181](docs/07-audit/decision-log.md#d-181)): no hay tablón; cada material es su propia unidad, con el mismo nombre que en `data-material`. Los sólidos se cuentan en unidades y los líquidos y granulares en gotas (256 por `div`; un frasco o una bolsa lleno, tres `div`). Lo derramado se vuelve a juntar con el frasco o la bolsa, y lo fabricado se recupera rompiéndolo. Un `div` de madera o de piedra cuesta 3 de Energy y 1 unidad. Recoger y equipar es de Horacio; romper, las unidades sueltas y el inventario, de Arturo. Reemplaza en parte a D-098 y D-175 y resuelve Q-126.
- **La madera que arde deja humo y ceniza** ([D-182](docs/07-audit/decision-log.md#d-182)): la ceniza es granular, se junta con la bolsa y se derrama con `data-material="ash"`.
- **El bloque débil es un objeto, no un material** ([D-183](docs/07-audit/decision-log.md#d-183)): suelta su material; lo irrompible queda como marca para volver; la piedra se usa en la slice.
- Preguntas nuevas [Q-179 a Q-181](docs/07-audit/open-questions.md#plan-de-preguntas-de-los-materiales--2026-12-20) (recoger y equipar, romper, ceniza); idea [I-49](docs/07-audit/ideas.md#i-49), cerrada por D-181. El plan de la slice suma A-DROP, A-ASH, B-REC, B-ED8, ART-MAT y Z2-13.
- Ajustes a lo anterior: el estanque se puede vaciar con el frasco sin encerrar al jugador; la prueba antes del playtest suma recoger, derramar y romper; la bolsa lleva solo granulares por ahora; la spec dice que Naranjoso patea ([D-178](docs/07-audit/decision-log.md#d-178)); A-MAT incluye quitar `Material::Weak`.
- [D-180](docs/07-audit/decision-log.md#d-180): el **Esqueleto lanza un hueso** (ataque a distancia, con aviso). Si también pega de cerca o lanza cosas del entorno queda en [I-48](docs/07-audit/ideas.md#i-48).
- [D-179](docs/07-audit/decision-log.md#d-179): la IA de los enemigos se arma con **capacidades como componentes** y un contrato `Intent` entre el cerebro y la locomoción; el **Esqueleto** (sprite «3 - Skeleton» de *Sprite Pack 6*, CC0) es la segunda especie que prueba el contrato. Q-177 (cerebro propio o librería) sigue abierta.
- **Informe de [Q-168](docs/07-audit/open-questions.md#q-168):** [enemy-ai-architecture](docs/05-technical/enemy-ai-architecture.md) compara cuatro formas de armar la IA de los enemigos (un sistema por especie, capacidades como componentes, datos, librerías de comportamiento de Bevy) y propone **capacidades como componentes con un contrato `Intent`** entre el cerebro de cada especie y la locomoción compartida, **sin librería por ahora**, migrando en seis pasos sin cambiar el comportamiento. Preguntas nuevas [Q-176](docs/07-audit/open-questions.md#q-176) a [Q-178](docs/07-audit/open-questions.md#q-178).

## [0.21.2] - 2026-12-20

### Corregido
- **El cuerpo ya no «salta» cuando cae arena** (jugador y Naranjoso): para saber dónde se apoya, el contacto tomaba el grano de arena más alto que hubiera dentro de la caja del cuerpo, aunque fuera un grano suelto cayendo, así que la cima saltaba a cada grano que pasaba y el sprite temblaba arriba y abajo. Ahora solo cuenta la arena **continua desde la línea de los pies hacia arriba**. Dos tests del contacto lo comprueban (un grano suelto no es suelo; la misma altura conectada, sí).
- **Los «saltitos» al bajar una pendiente de arena, a 60 fps** (visto en un video de Arturo): en cada escalón de la arena el cuerpo se soltaba y caía en el aire unos cuadros, cada vez más rápido, hasta aterrizar, y repetía. Ahora, caminando apoyado en la arena y con la arena hasta cuatro celdas más abajo, **baja pegado a ella** (sigue contado como apoyado) en vez de caer. Un test a 16 y 17 ms mide que no haya cuadros en el aire en la bajada (falla sin el arreglo: 21 cuadros en el aire).
- **Subir una pendiente de arena caminando también es fluido** (en v0.21.1 solo se había suavizado al bajar): la cima sube de a una celda y se la seguía de golpe, con escalones. Ahora se la sigue suavizado mientras camina apoyado (en el aire o ante un escalón grande, de golpe, como antes). `DESCENT_RATE` pasa a 14 y vale para subir y bajar; al bajar el suavizado alcanza hasta dos celdas por cuadro. Un test mide que al subir no haya cuadros frenados.

## [0.21.1] - 2026-12-20

### Corregido
- **Bajar una pendiente de arena caminando ya no es a saltitos**, ni para el jugador ni para Naranjoso (misma física): la cima de la arena baja de a una celda (3 px) y se la seguía de golpe, con cuadros frenados entre escalón y escalón. Ahora se la sigue suavizado (`DESCENT_RATE`), con un retraso de pocos píxeles. Un test mide que no haya cuadros frenados a mitad de la bajada.

## [0.21.0] - 2026-12-20

### Añadido
- **B4, Naranjoso lee el material** ([D-175](docs/07-audit/decision-log.md#d-175), [D-176](docs/07-audit/decision-log.md#d-176), [D-177](docs/07-audit/decision-log.md#d-177)): Naranjoso deja de estar pegada a una altura fija y usa el **mismo paso de física que el jugador** (`step_in_world`, sacado de `physics`): cae, **flota en el agua**, pisa la arena y camina más lento sobre ella, se **frena contra cajas y paredes de arena** más altas que un escalón (la rodada termina), **salta** para salir de la orilla o salvar un escalón y, enterrada, sale cavando. **No choca con el Mímico** (los enemigos no chocan entre sí).
- **El sprite de Naranjoso:** deja de ser un cuadrado naranja con un ojo y usa el dibujo «4 - Orange» de *Sprite Pack 6* de GrafxKid (licencia CC0, con su `LICENSE.txt` en `crates/codex_world/assets/naranjoso/`). Los PNG se pasaron a RGBA (el blanco del original es transparente). Cuadros según lo que hace: idle, caminar, parada al verte, patada al morder (los cuadros avanzan con el aviso), agacharse y rodar, saltar y caer; mira hacia donde va (espejo). La caja de colisión no cambia (48 × 48): el dibujo se apoya en ella y puede sobresalir por arriba.
- **Cuatro detalles de su conducta** ([D-178](docs/07-audit/decision-log.md#d-178)): **patada, no mordida** (lo que muestra el Scanner pasa a `data-behavior="kick"`); si salta tres veces contra el mismo obstáculo sin avanzar **se rinde** y, si volvía a casa, ese pasa a ser su puesto; **nota a menos de 100 px** a quien le salta por encima y queda a su espalda, y se da vuelta; al perderlo **mira para un lado y para el otro** antes de volver. Idea guardada: variaciones de idle, patrullar y decidir sobre la marcha ([I-47](docs/07-audit/ideas.md#i-47)).
- **Nada mejor:** en el agua Naranjoso flota más arriba, con los ojos sobre la superficie (como nadando) y **se sumerge a buscar al jugador** si está más abajo, bajo el agua. Idea guardada en [I-47](docs/07-audit/ideas.md#i-47): si su puesto se inunda, que prefiera cambiarse a uno más cómodo.
- **Idle con vida:** quieta, Naranjoso cambia de lado cada tanto, con tiempos al azar de una semilla fija, en vez de quedarse mirando a un lado.

## [0.20.0] - 2026-12-20

### Corregido
- Corriendo y saltando junto a una caja, a veces el jugador retrocedía y volvía a saltar desde ella, y el salto salía más corto. Al rozar una caja por un costado, ahora se lo aparta de costado en vez de subirlo sobre ella; y una caja que lo toca por debajo, con una sola pizca de solapamiento, ya no lo empuja de lado.
- **El jugador ya no sale disparado al otro extremo del cuarto** (desde la v0.18.0): parado sobre una capa fina de arena, el hundimiento lo metía unos píxeles en el piso y el choque de costado con el piso (de 1200 px) lo mandaba a x = ±618, fuera de la pantalla. Ahora no se hunde más allá de lo que lo sostiene. Un test lo comprueba.
- Un cuerpo que se encima con dos cajas a la vez (por ejemplo, al crear una segunda caja pegado a la primera) ya no cruza de un lado al otro ni queda debajo de ellas: el primer choque ponía la velocidad en cero y el segundo lo sacaba por el lado contrario. Ahora se lo saca por el lado de su centro; y un cuerpo cuyo centro está por encima de una caja la pisa, en vez de quedar debajo.
- El jugador ya no sale empujado hacia un costado al pararse sobre una caja que flota o se mueve un poco (la de madera creada sobre el agua): un roce vertical de menos de 1 px se resuelve subiéndolo, no de costado. Un test lo comprueba.

### Añadido
- El `div` de madera ([D-175](docs/07-audit/decision-log.md#d-175)): `<div data-material="wood">` crea un objeto rígido de madera: sólido (se pisa y se apila), hueco (flota, densidad 0,6), que se moja y arde como la caja de la sala, de color liso hasta tener tile. Cuesta 3 de Energy. Destraba S3-WOOD (la escalera de Horacio).
- `Material` en `codex_core`: la tabla de la matriz con los seis materiales (piedra, madera, metal, vidrio, hielo y bloque débil); por ahora solo la madera tiene comportamiento. Lo que es de madera arde solo, sin que nadie le ponga `Burnable`.

### Cambiado
- Los materiales rígidos que el editor no habilita (piedra, metal, vidrio) siguen rechazados; el mensaje ahora dice «por ahora water, sand o wood».

### Documentación
- [D-177](docs/07-audit/decision-log.md#d-177): Naranjoso flota, nada y salta en el agua; en la arena funciona como el jugador con excepciones por especie, el que respira se asfixia de a poco, y rodando sube si hay rampa o lo para la arena. Ideas nuevas: el fuego que se contagia a casi todo ([I-44](docs/07-audit/ideas.md#i-44)) y el gusano que cava y deja huevos ([I-45](docs/07-audit/ideas.md#i-45)). Idea guardada: la caja que flota cede un poco cuando el jugador cae encima, según la velocidad ([I-46](docs/07-audit/ideas.md#i-46)).
- [D-176](docs/07-audit/decision-log.md#d-176): la madera mojada se oscurece y se seca por temperatura; el `div` de madera es hueco por defecto; Naranjoso tendrá idle con vida (el oído y la patrulla, en su propio plan); rodando sube la arena y sigue de largo contra el Mímico en llamas; un ser orgánico se puede incendiar.
- [D-175](docs/07-audit/decision-log.md#d-175): la madera creable es un objeto rígido que se puede patear o mover, con una tabla única de `Material` (hueca flota, maciza se hunde); el Mímico toma las características de lo que imita; los enemigos usan el mismo contacto con el material con perjuicios e inmunidades por especie; saltar y trepar son capacidades distintas. Ideas nuevas: [I-42](docs/07-audit/ideas.md#i-42) (la madera se patea, se sostiene y se desgrana) e [I-43](docs/07-audit/ideas.md#i-43) (Energy como tokens de NAVI, choca con D-018); [I-41](docs/07-audit/ideas.md#i-41) suma comunidades y debilidades por especie.
- Dos planes de preguntas: la madera creable y el `Material` ([Q-159 a Q-166](docs/07-audit/open-questions.md#plan-de-preguntas-de-la-madera--2026-12-19), desbloquean S3-WOOD) y los enemigos con B4 ([Q-167 a Q-174](docs/07-audit/open-questions.md#plan-de-preguntas-de-los-enemigos-b4--2026-12-19)). Idea nueva: enemigos hechos de capacidades que cada especie combina u omite ([I-41](docs/07-audit/ideas.md#i-41)).

## [0.19.1] - 2026-12-19

### Corregido
- Con poca arena el jugador ya no se entierra de más: la profundidad cuenta solo la arena continua desde los pies hacia arriba, y los granos sueltos que caen sobre el cuerpo sin llegar a rodearlo ya no lo mandan a «enterrado». Un test lo comprueba.
- Parado arriba de una gran pila, un poco de arena que le cae encima ya no lo hunde hasta el fondo: enterrado, la arena lo sostiene (flotación neutra) y se queda donde está hasta que cava. Antes bajaba sin parar, 118 px en la prueba.

## [0.19.0] - 2026-12-19

### Agregado
- La compuerta `GATE_01` ([D-170](docs/07-audit/decision-log.md#d-170)): está en la sala de pruebas, a la derecha, visible desde el inicio y tapando un nicho. Un botón con `id="gate-btn"` la abre aunque la sala esté a oscuras: sube y deja pasar al jugador, al agua y a la arena. Abierta, queda abierta también al morir. Con `gatebtn` el botón aparece pero da `NoEffect`. Arte provisional. Módulo nuevo `gate.rs` en `codex_world`; `GATE_BUTTON_ID` y `GateState` en `codex_core`.
- Las filas `evento:` y `script:` del Hacker Mode ([D-171](docs/07-audit/decision-log.md#d-171)): la compuerta y el panel de luz dicen qué evento dispara su acción (`click → abrir`, `click → encender`) y que tienen un script que todavía no se lee (`???`, atenuado). Componentes `ListenEvent` y `ListenerScript` en `codex_core`.
- El pulso ([D-172](docs/07-audit/decision-log.md#d-172), [D-174](docs/07-audit/decision-log.md#d-174)): al pulsar un botón, un punto menta sale del borde de abajo del botón y recorre el piso, subiendo y bajando por el pedestal, la caja y lo que esté apoyado, hasta la base de lo que lo escucha. Al llegar, el objeto se ilumina con medio contorno que sube desde la base, y si estaba oculto aparece: crear `light-btn` sin escanear y pulsarlo enciende la luz y revela el panel. Si nadie escucha, el punto se apaga junto al botón en el color de fallo.
- El concepto «Mecanismos que esperan» en el grupo MUNDO del Codex ([D-173](docs/07-audit/decision-log.md#d-173)): lo desbloquea el primero que se inspeccione entre el panel de luz y la compuerta.

### Documentación
- [D-174](docs/07-audit/decision-log.md#d-174): el pulso recorre el piso, enciende medio contorno y revela el mecanismo oculto que activa; reemplaza en parte a D-153 (la luz ya no deja el panel oculto si su botón se pulsó) y a D-172.
- Diseño de la compuerta `gate-btn` ([diseño](docs/superpowers/specs/2026-12-19-gate-btn-design.md)): la compuerta es visible, responde siempre y abierta queda abierta ([D-170](docs/07-audit/decision-log.md#d-170)); el listener se muestra con `escucha:`, `evento:` y `script: ???` hasta W3 ([D-171](docs/07-audit/decision-log.md#d-171)); un pulso viaja del botón a lo que lo escucha, también si está oculto ([D-172](docs/07-audit/decision-log.md#d-172)); y el Codex suma el concepto «Mecanismos que esperan» en el grupo MUNDO ([D-173](docs/07-audit/decision-log.md#d-173)). Cada mecanismo con listener tiene su propio sistema hasta que haya tres ([D-169](docs/07-audit/decision-log.md#d-169)).

## [0.18.0] - 2026-12-19

### Añadido
- El jugador enterrado ([D-167](docs/07-audit/decision-log.md#d-167), B3 de [I-35](docs/07-audit/ideas.md#i-35)): si la arena le cae encima se entierra de a poco en vez de salir disparado hacia arriba; enterrado se mueve en un medio espeso y sale cavando (tocar salto es un salto corto, mantenerlo es la brazada); hay salida desde pilas de hasta 40 celdas dentro del aire. Parado sobre arena se hunde hasta 5 px y al caminar se libera; con 2 a 4 celdas encima camina pesado. Caer sobre la arena no entierra. Los números son provisorios.

## [0.17.2] - 2026-12-19

### Corregido
- El personaje ya no vibra parado sobre la arena (K-01): se apoya en la cima exacta de la arena, en vez de subir y bajar de a celda; un test lo comprueba durante 200 cuadros.
- La asfixia ya no empieza con el agua al cuello (K-02): el aire se mide en la banda de la nariz (66 a 72 px sobre los pies), no en las filas de arriba de la caja.

### Cambiado
- La caja del jugador mide 87 px (antes 66), igual que el cuerpo dibujado sin el pelo ([D-168](docs/07-audit/decision-log.md#d-168)).
- `contact::sample` mide la profundidad de la arena (promedio de las columnas del cuerpo) y separa superficie, pesado y enterrado (B2 de [I-35](docs/07-audit/ideas.md#i-35)); todavía no cambia el movimiento.

### Documentación
- El jugador enterrado ([D-167](docs/07-audit/decision-log.md#d-167)): la arena que cae lo cubre de a poco en vez de subirlo, se mueve espeso y sale cavando; el aire se mide en la boca; hay salida garantizada. Resuelve Q-150, Q-151, Q-152, Q-153, Q-155, Q-157 y Q-158; [D-168](docs/07-audit/decision-log.md#d-168) resuelve Q-149 (suelo, pesado y enterrado por profundidad), Q-154 (la caja del jugador mide 87 px y el pelo no cuenta para el daño) y Q-156 (medios mezclados por fracción, aire en la boca). Idea nueva: la barra de aguante ([I-40](docs/07-audit/ideas.md#i-40)).
- Plan de preguntas de B2 ([Q-149 a Q-158](docs/07-audit/open-questions.md#plan-de-preguntas-de-b2--2026-12-19)): dónde termina el suelo y empieza el enterrado, qué pasa cuando cae arena encima, cómo se mueve y se sale cavando, el aire con arena y la altura de la boca, la caja contra el dibujo, la salida garantizada, agua y arena a la vez, el daño de una pila y el Hacker Mode enterrado. Con dos medidas nuevas: K-01 oscila 2 px cada 3 cuadros, y la boca está a 60–66 px, al borde de la caja de 66 px.

## [0.17.1] - 2026-12-19

Rendimiento con mucho material: el juego deja de desplomarse con media sala de arena o agua.

### Corregido
- Los FPS ya no se desploman con mucha arena o agua (K-03, [s1-simulation-plan](docs/06-production/s1-simulation-plan.md#mucho-material)): `codex_sim` se compila optimizada también en `dev` (la simulación era unas 30 veces más lenta sin optimizar), los bloques de la grilla que llevan 20 pasos quietos duermen hasta que algo cambia cerca, y el reloj del juego avanza a lo sumo 0,1 s por cuadro para no recuperar de golpe los pasos atrasados. La montaña de arena a 320×180 pasó de 28 a 194 FPS en `debug`; en `release` un mundo quieto cuesta 0,1 % del presupuesto en vez de 3 a 40 %.

### Agregado
- `CODEX_SCENE=montana|lago|avalancha|inundacion` para medir el juego con mucho material, y escenas nuevas (lago, montaña, avalancha, inundación) en el benchmark de la simulación, que ahora compara recorrer todo contra dormir. `Grid::set_sleeping` y `Grid::awake_chunks`.

## [0.17.0] - 2026-12-19

La inscripción `SIGN_01` aparece con la luz y deja su marca en el Codex: la primera pista de algo que el jugador todavía no sabe leer. Y la documentación queda auditada y en presente.

### Agregado
- La inscripción `SIGN_01` ([D-158](docs/07-audit/decision-log.md#d-158), [D-126](docs/07-audit/decision-log.md#d-126)): aparece sola cuando se enciende la luz, a la derecha del panel de luz. Al inspeccionarla el panel muestra su identidad y la propiedad ilegible como `???`, y se desbloquean en el Codex `finding.sign-01` y `css.unknown-property`. Es la primera pista de algo que el jugador todavía no puede leer: no bloquea nada ni da recursos. Componente nuevo `DiscoversOnInspect` en `codex_core`, que sirve para cualquier secreto futuro. El Scanner ya no elige objetos con `Visibility::Hidden`.

### Documentación
- La documentación va directo a `dev`, sin pull request ([D-166](docs/07-audit/decision-log.md#d-166)): complementa D-160 y se anota en `CLAUDE.md`. Falta que lo confirme Horacio.
- Revisión de la auditoría de Horacio: I-35 vuelve a **parcial** (se había cerrado por error; solo B0 y B1 están hechos) con sus tensiones restituidas, D-165 dice que el `div` sin material no es sólido (en vez de «sin cuerpo»), el doc de cuerpos y materiales documenta que un objeto creado dentro de la arena sale a la superficie, y el skill `doc-audit` suma tres pasos (no cerrar de más, no perder texto al reescribir, las confirmaciones son de quien confirma).
- Auditoría del timeline de la slice: 27 contradicciones nuevas, C-24 a C-50 (en su mayoría documentales: planes y roadmap desactualizados, dos flujos de ramas, dos esquemas de fases, la mordida de Naranjoso, `/scan` y el `div` sin material con costos distintos en la spec, D-156 usada dos veces entre `dev` y `feat/sign-01`, el arte con y sin dueño), y siete preguntas, Q-140 a Q-146. Estado de la auditoría actualizado al 2026-12-19.
- Plan de la vertical slice ([slice-plan](docs/06-production/slice-plan.md), `PROPUESTA`): cada pieza con su fase, estado y responsable, y el desglose de los dos niveles en zonas, fondos, tiles y mapas.
- Fases únicas de la slice ([D-159](docs/07-audit/decision-log.md#d-159)): las fases del team-plan ordenan todo; el roadmap da el criterio de paso y parte la Integración en sistemas (fase 2) y armado (fase 3); la spec ubica cada sistema en su fase. Resuelve C-27 y C-28.
- Flujo de ramas ([D-160](docs/07-audit/decision-log.md#d-160)): toda rama sale de `dev` y vuelve a `dev`, y `main` se actualiza al cerrar cada fase del team-plan. Resuelve C-25 y C-26.
- La mordida de Naranjoso quita medio corazón y en la slice ningún golpe mata desde la vida llena ([D-161](docs/07-audit/decision-log.md#d-161)). Corrige la spec y *The Way Home*. Resuelve Q-143 y C-36.
- La fase 0 figura como probada en las dos máquinas; la medición de rendimiento en el equipo de Horacio queda como pendiente en el plan de S1. Resuelve Q-142 y C-33.
- `CLAUDE.md` describe el proyecto como prototipo con código en Rust y Bevy 0.17.3, y remite al team-plan para la fase en curso. Resuelve C-24.
- La evaluación de motor ([engine-evaluation](docs/05-technical/engine-evaluation.md)) remite al roadmap para el alcance de cada spike en la slice; su tabla queda como criterio para validar el motor. Resuelve C-29.
- Auditoría completa de `docs/` ([contradicciones](docs/07-audit/contradictions.md#auditoría-completa-de-docs--2026-12-19), [preguntas](docs/07-audit/open-questions.md#auditoría-completa-de-docs--2026-12-19)): C-51 a C-54 (preguntas resueltas citadas como abiertas, restos de otros esquemas en las fases, índice de `docs/` desactualizado, ideas ya hechas), C-47 suma los santuarios S1 y S5, y Q-147 (Energy base) y Q-148 (qué documentos pueden guardar historia).
- Las fases tienen un solo esquema: el [team-plan](docs/06-production/team-plan.md) reemplaza la secuencia de entregas A–D por «Cómo se integra» (ramas desde `dev`, los siete crates y los comandos antes de cada PR), la fase 1 pide 320×180 y los encabezados del team-plan y del roadmap marcan como firmes las fases (D-159) y el flujo de ramas (D-160). Resuelve C-52.
- Los documentos citan la decisión de las preguntas ya resueltas (Q-01, Q-02, Q-04, Q-05, Q-06, Q-08, Q-09, Q-11, Q-16, Q-87 y Q-91) y las sacan de sus listas de pendientes; la [leyenda de estados](docs/README.md#leyenda-de-estados) acepta para un `PENDIENTE` una pregunta o un hueco. Resuelve C-51.
- Los documentos hablan en presente y la historia vive en registros ([D-162](docs/07-audit/decision-log.md#d-162)): `CHANGELOG`, decision log, auditoría, known-issues, `docs/superpowers/` y git. Se borran las filas tachadas de endings y resources, y known-issues deja la primera persona y la cita a una versión. Resuelve Q-148.
- Cada plan y diseño de `docs/superpowers/` lleva arriba su estado: ejecutado, lo vigente y lo que lo superó (D-162). Se arreglan tres enlaces rotos de esos archivos. Resuelve C-40.
- La portada y el índice de [docs/](docs/README.md) están en presente: qué está en construcción y dónde se ordena, `superpowers/` en la tabla y el índice, descripciones y estados al día, y la convención de D-162. Resuelve C-53.
- El plan de vida ([health-plan](docs/06-production/health-plan.md)) describe el sistema en presente: reglas, pasos H1 a H5, una sección por parte (vida, muerte, fuego, asfixia, Naranjoso y Mímico, santuario) y lo que falta. Resuelve C-35.
- La simulación de materiales ([s1-simulation-plan](docs/06-production/s1-simulation-plan.md)) describe cómo funciona hoy: la grilla, la resolución y la escala, el rendimiento medido y el jugador frente al material. Lo que falta incluye que la arena que cae no levante al jugador (I-39).
- Cuerpos y materiales ([body-material-interaction](docs/03-systems/body-material-interaction.md)) describe cómo es hoy cada cuerpo frente a cada material, con los objetos creados ya con cuerpo físico (B1), y deja B2 a B5 como propuesta. Q-133 queda resuelta por D-157. Resuelve C-43.
- El roadmap ([prototype-roadmap](docs/06-production/prototype-roadmap.md)) dice solo lo que hay y lo que falta: sin el avance de S3, sin la escala de la ventana (ya hecha) y sin filas tachadas en los pendientes del panel y del editor. Resuelve C-32 y C-34.
- Anclas para las decisiones D-004, D-007, D-009 a D-013, D-035, D-104, D-105, D-107, D-136 y D-148 a D-157, cuyos enlaces no llevaban a ningún lado.
- Las rutas de la pared se llaman R-S1 a R-S4; los spikes quedan S0–S3 y los santuarios se escriben con su número ([D-163](docs/07-audit/decision-log.md#d-163)). La portada de [docs/](docs/README.md#nomenclatura-de-ítems) tiene una tabla con cada prefijo de ítem. Resuelve C-47.
- La Energy base del jugador es 10 ([D-164](docs/07-audit/decision-log.md#d-164)). Resuelve Q-147.
- Un `div` sin material no cuesta Energy, tampoco dentro del andamio ([D-165](docs/07-audit/decision-log.md#d-165)). Resuelve Q-145 y C-48.
- La spec y el bestiario usan `data-type="mimic"` y `data-behavior="bite"`, como el HTML real. Resuelve C-46.
- El arte y los mapas de la slice son de Arturo en el [team-plan](docs/06-production/team-plan.md#tareas-pendientes-por-responsable) ([D-107](docs/07-audit/decision-log.md#d-107)); el sonido y los diálogos siguen sin dueño (Q-146). Resuelve C-50.
- Las ideas ya hechas o decididas (I-18, I-19, I-22 e I-25) figuran como cerradas, e I-35 como parcial (B0 y B1 hechos, B2 a B5 pendientes), en [ideas](docs/07-audit/ideas.md). Resuelve C-54.
- Segundo pase de auditoría: ~1100 links internos con anchors `#d-xxx`/`#q-xxx`/`#i-xx` en 76 archivos; 135 anchors `<a id>` nuevos en decision-log.md; 530+ D-xxx en texto plano convertidos a links; 4 contradicciones documentales cerradas (C-30, C-31, C-39, C-44); arqueología de slice-plan (R-S1–R-S4) limpiada; skill `doc-audit` actualizada con verificación de anchors.
- Las anclas de las preguntas y las ideas van dentro de su fila, así las tablas no muestran filas vacías; el decision log no repite anclas y no quedan enlaces rotos.
- Los últimos textos con fechas o con historia pasan a presente: art-workflow, player, team-plan, la spec y el estado de la auditoría.
- El [plan de la slice](docs/06-production/slice-plan.md) vuelve a salir del timeline: los mapas son de Arturo, Q-145 y Q-147 salen de las preguntas abiertas y las decisiones enlazan a su entrada.
- SIGN_01 figura como hecha en el [plan de la slice](docs/06-production/slice-plan.md) (Z2-2 queda parcial hasta tener posición y arte definitivos), su plan y su diseño llevan la línea de estado de D-162, y queda una sola D-156. Resuelve C-49.
- La skill `doc-audit` vive en `.claude/skills/doc-audit/SKILL.md`, así Claude Code la carga; `.agents/skills/doc-audit/prompt.md` remite a ella para OpenHands.

## [0.16.0] - 2026-12-19

Los objetos creados tienen cuerpo físico: caen, se apoyan y flotan o se hunden. Y quedan anotados los problemas conocidos del primer ciclo de pruebas.

### Agregado
- B1 de I-35, objetos con cuerpo físico ([body-material-interaction](docs/03-systems/body-material-interaction.md), [D-156](docs/07-audit/decision-log.md#d-156), [D-157](docs/07-audit/decision-log.md#d-157)): los botones y los `div` creados caen, se apoyan en el piso, en otro objeto o en la cima de la arena, y en el agua flotan o se hunden según su densidad. El botón es sólido (el jugador choca y puede pararse encima); el `div` hueco no bloquea. La arena ya no entra en la caja de un objeto. `PhysicalBody` en `codex_core`; el editor crea el elemento 6 px más arriba y la física lo asienta. 20 objetos sobre arena cuestan 0,5 ms por cuadro en release.
- Prueba de que el jugador llega al lado derecho de la sala caminando y saltando, y verificación a ojo de Naranjoso, el Mímico y el santuario ([health-plan](docs/06-production/health-plan.md)). Corrige lo dicho antes: el lado derecho sí se alcanzaba.

### Documentación
- Nuevo `known-issues.md` con K-01 (el personaje vibra sobre la arena), K-02 (la asfixia empieza con el agua al cuello) y K-03 (los FPS caen con mucha arena o agua, con las mediciones y las opciones de análisis), K-04 (los objetos no tienen fricción ni inclinación) y K-05 (el agua no frena ni hace flotar como agua real, y el jugador no la siente poco profunda).
- I-38 e I-39 en `ideas.md`: Hacker Mode más fluido (ítems editables, atajos de teclado, historial) y que la arena que cae sobre el jugador no lo dispare hacia arriba sino que lo entierre de a poco, sin decidir.
- I-37, idea sin decidir: enemigos con movimiento y vida propia más pulidos (chocar o no, saltar, trepar materiales, oír ruidos, patrullar, no empezar quietos). Pendiente un plan de preguntas.
- Análisis de I-35, cuerpos y materiales con un solo modelo ([body-material-interaction](docs/03-systems/body-material-interaction.md)): estado actual por cuerpo, modelo propuesto, 25 casos borde, impacto en el código y plan por pasos B0 a B5. Preguntas nuevas Q-136 a Q-139; D-156 resuelve Q-136, Q-137 y Q-138 (objetos con gravedad, soporte, peso y flotabilidad); D-157 resuelve Q-139 (el elemento se crea delante del jugador y la física lo asienta); I-36, idea sin decidir: elegir con el mouse dónde cae lo creado.

## [0.15.0] - 2026-12-18

El Codex mínimo, y con él el primer ciclo de vida del jugador: corazones, muerte y reaparición, fuego, asfixia, enemigos con vida y ataques, y santuarios que curan.

### Agregado
- Curación y santuarios, primera versión ([health-plan](docs/06-production/health-plan.md), [Q-135](docs/07-audit/open-questions.md#q-135)): un santuario en la sala; `E` cerca lo vuelve el santuario activo (ahí se reaparece al morir), devuelve la Energy a su base y cura un corazón, una sola vez hasta que se muera. Mensaje `Rested` en `codex_core`; `codex_hack` lo usa para restaurar la Energy. Números provisorios.
- Ataques de Naranjoso y del Mímico ([health-plan](docs/06-production/health-plan.md)): Naranjoso avisa antes de morder (se agranda y tiembla 0,35 s, y se puede esquivar) y, a media distancia, avisa y rueda: si te toca quita un cuarto y te empuja. El Mímico ya no muerde al tocarlo, sino cuando lo quieren abrir con `E` (3 cuartos), y despierto sigue mordiendo. Mensaje `Knock` para empujar al jugador, que pierde el control 0,3 s. Números provisorios.
- El Codex mínimo ([D-155](docs/07-audit/decision-log.md#d-155)): `C` abre un menú que pausa el mundo, con entradas de tres clases (Habilidad, Concepto y Hallazgo) que se desbloquean al descubrirlas y un aviso «Codex: nueva entrada [C]» de 2 s. Tres habilidades visibles desde el inicio (Hacker Mode, Scanner y Escribir código) y nueve entradas con datos reales de HTML (elemento, atributo, `id`, botón, `div`, `data-*`), dos hallazgos y una de CSS que se ve como `???`. Crate nuevo `codex_book`; mensaje `Discovered` en `codex_core`, que emiten `codex_hack` y `codex_world`. Con el Codex abierto `E` no pulsa botones ni revela objetos.
- Naranjoso y el Mímico con vida propia, primera versión ([health-plan](docs/06-production/health-plan.md), [Q-132](docs/07-audit/open-questions.md#q-132)): Naranjoso está quieta hasta que te ve (cono de visión que tapan los sólidos y el humo), inclina la cabeza, te persigue y muerde medio corazón; si te pierde, va al último punto visto y vuelve. El Mímico es un cofre sólido que muerde 3 cuartos al tocarlo. Ambos tienen `Health`, `Inspectable` y `HtmlSource`, se congelan con el Hacker Mode y vuelven a su lugar al morir. Dibujos y números provisorios.
- Asfixia con medidor de aire ([D-152](docs/07-audit/decision-log.md#d-152)): con la cabeza tapada por agua o arena se agotan 8 s de aire; sin aire pierde un cuarto de corazón por segundo hasta volver a respirar. El medidor aparece bajo los corazones solo cuando falta aire y un filtro azul leve cubre la pantalla. Todavía sin humo ni oxígeno en la simulación.
- H3, el fuego quema al jugador ([health-plan](docs/06-production/health-plan.md), [I-19](docs/07-audit/ideas.md#i-19)): tocar el fuego 0,3 s lo prende (un roce no), arde con un golpe por segundo que empeora de 1 a 3 cuartos mientras siga en el fuego, y al salir sigue ardiendo 3 s. El agua lo apaga y lo deja mojado 4 s (mojado no prende), la arena que lo cubre también lo apaga. Se ve naranja al arder y azulado al mojarse. El fuego respeta el período sin daño (D-148). Todavía sin asfixia, y el jugador en llamas no prende lo que lo rodea.
- H2, muerte y reaparición ([health-plan](docs/06-production/health-plan.md), [D-149](docs/07-audit/decision-log.md#d-149), [D-151](docs/07-audit/decision-log.md#d-151)): al quedarse sin vida el jugador no se controla, la pantalla se funde a negro y la sala se reinicia: el jugador vuelve al inicio con la vida llena, la grilla vuelve a la demo y la caja de madera se rearma. Mensaje `RoomReset` en `codex_core`; `codex_hack` lo usa para borrar los elementos creados y devolver la Energy a su base. El panel de luz conserva su estado (Q-134).

### Documentación
- I-35, idea sin decidir: todo cuerpo fricciona con todo material con un solo modelo (enterrar, cavar, que un botón no se hunda).
- D-154: hay un solo Mímico y toma varias formas (el cofre es una); I-34, idea sin decidir: al ser descubierto o al morder se convierte en algo cercano o en el jugador.

## [0.14.0] - 2026-12-18

S3: el Scanner gana el comando `/scan` y el panel de luz se descubre en dos pasos del jugador: escanearlo y accionarlo con `E`.

### Agregado
- H1, vida y corazones ([health-plan](docs/06-production/health-plan.md)): el jugador tiene 3 corazones guardados en cuartos (`Health`, `Damage`, `Heal`, `Died` y `Grace` en `codex_core`). Cada golpe da 1 s sin daño (el jugador parpadea y el tiempo se pausa con el Hacker Mode) y los corazones se dibujan arriba a la izquierda, llenos por cuartos. `F5` quita medio corazón y `F6` devuelve uno, como herramienta de prueba. Morir solo se anuncia (H2) y aún nada daña al jugador (H3).

### Agregado
- Plan de vida, daño y muerte del jugador (`docs/06-production/health-plan.md`, `PROPUESTA`): tres pasos (corazones, muerte y reaparición, daño del entorno) y cinco preguntas abiertas (Q-127 a Q-131, más Q-132). D-148 (período sin daño ~1 s), D-149 (fundido al morir), D-150 (vida en cuartos mostrada con corazones), D-151 (se mantiene el roguelite y la sala se reinicia) y D-152 (asfixia con medidor de aire). Ideas I-24 a I-32 (empuje según el ataque, Naranjoso que rueda y muerde, curación escasa, vida en cuartos, Mímico que imita a otros, subespecie del Mímico que escapa, enemigos que huyen según su vida, cuerpos que quedan, IA con memoria y especie) y ampliadas I-18 e I-19.
- Comando `/scan` en el Hacker Mode ([D-153](docs/07-audit/decision-log.md#d-153), I-33): una línea que empieza con `/` no es HTML. `/scan` (con `Ctrl+Enter`, gratis) **ubica** lo oculto en el radio del Scanner (280 px): un anillo menta crece y se desvanece, y sobre lo ubicado hace un destello de contorno de 1,5 s que se apaga. Se puede volver a escanear. Un comando desconocido da `Unsupported` («Por ahora: /scan») sin costo. La ayuda del panel suma `[/scan] Escanear`. Vive en `codex_hack` (`scan_command.rs`).
- Revelar con `E` (`reveal.rs`): `E` a 80 px o menos de un objeto ubicado lo **revela** con una materialización digital (el cuerpo parpadea 0,48 s hasta quedar firme y su contorno hace un destello de 0,5 s). Si hay un botón creado al alcance, `E` es del botón. Recién revelado, el Scanner lo marca y el Hacker Mode lo lee.
- Contrato nuevo en `codex_core` (no modifica nada existente): `Unscanned`, objeto oculto que el Scanner no elige hasta revelarlo. Reutilizable para `SIGN_01`.
- I-33 en ideas, Q-133 en preguntas abiertas (un botón creado junto a la arena queda enterrado), Q-134 (si el panel revelado vuelve a ocultarse al morir, que depende del reinicio de la sala de D-151) y una nota en I-22.

### Cambiado
- El panel de luz nace oculto: no se ve ni se puede leer con el Scanner hasta escanearlo con `/scan` y accionarlo con `E`. Crear `light-btn` sin escanear enciende la luz igual, pero el panel sigue oculto.

## [0.13.0] - 2026-12-18

S3: el Scanner y el editor de HTML del Hacker Mode, con botones, `div` y `div` de agua o arena que se derraman en la simulación.

### Agregado
- `div` con material ([D-147](docs/07-audit/decision-log.md#d-147), I-23, Q-126): `<div data-material="water">` o `"sand"` derrama agua o arena en una caja de 48×48 px delante del jugador (solo en celdas libres) y el `div` se disuelve; desde ahí manda la simulación. Cuesta 3 de Energy, provisional; otro material da `Unsupported`. El editor emite `SpawnMaterial` (`codex_core`) y `codex_world` lo atiende (`pour.rs`).
- Scanner de S3, primera pieza ([D-137](docs/07-audit/decision-log.md#d-137)): el Hacker Mode inspecciona el objeto más cercano al jugador dentro de un radio provisional de 280 px, lo resalta con un contorno menta y permite cambiar de objeto con `↓`/`↑` ([D-142](docs/07-audit/decision-log.md#d-142), [D-144](docs/07-audit/decision-log.md#d-144)). Vive en `codex_hack` (`scanner.rs`). Para leer `Player` usa `codex_core`, no `codex_world`.
- Elementos múltiples y `div` sin material, tercera pieza de S3 ([D-139](docs/07-audit/decision-log.md#d-139)): cada `Ctrl+Enter` crea un elemento nuevo, sin reemplazar ni borrar. El `div` es estructura sin cuerpo: se ve, se escanea, se atraviesa y no cuesta Energy. Los elementos creados se apilan sobre sólidos y sobre otros elementos creados, y `E` pulsa un solo botón: el más cercano en horizontal y, en una pila, el más reciente. `codex_html` acepta `div`.
- I-20 en ideas: el mundo entero cambia de estilo al abrir el Hacker Mode.
- I-21 e I-22 en ideas (lo que se crea depende de dónde se crea; los elementos creados caen con gravedad) y Q-122, resuelta en D-143: `<button>` sin cerrar y `<button />` se rechazan con pista.
- Q-124 en preguntas abiertas: recoger o borrar lo creado sin material. Q-125: la tecla `R` del backup choca con escribir en la línea.
- Crate `codex_html` (sin Bevy, sobre `html5ever`): parsea una línea de HTML real y valida el subconjunto de esta pieza, la etiqueta `button` con `id`, `class`, `type` y `data-*`. Lo válido pero no habilitado da `Unsupported`; el HTML roto, `SyntaxError` con mensaje en español ([D-138](docs/07-audit/decision-log.md#d-138)).
- Editor de HTML en el Hacker Mode (`codex_hack`, `editor.rs`), segunda pieza de S3 ([D-138](docs/07-audit/decision-log.md#d-138)): `Ctrl+Enter` aplica la línea a la sala en el orden validar, cobrar, crear. Crea un botón delante del jugador (desde D-139 ya no hay un único botón ni reemplazo gratis); los errores no cobran. Energy provisional: base 10, crear cuesta 1, sin recarga. El panel suma las filas `resultado:` y `energy:`.
- Botón del mundo (`codex_hack`, `button.rs`): con el modo cerrado, `E` a 80 px o menos lo pulsa y emite `ControlPressed`. Si el mundo responde con `ControlHandled` parpadea en menta; si no, el resultado es `NoEffect`, parpadea en el color de fallo y la pista muestra `<id>: NoEffect` dos segundos. Con `light-btn` enciende el panel de luz y revela la sala; con un `id` equivocado no pasa nada más.
- Pruebas de integración en `codex_game` con los plugins reales: `id` equivocado da `NoEffect`, corregirlo crea otro botón (cuesta 1 y el viejo queda) y enciende la luz, y el camino directo.
- El botón del jugador se apoya en lo primero sólido que hay debajo, delante del jugador, al crearlo: ya no queda flotando si se aplica en pleno salto o sobre la caja; queda apoyado y se alcanza bajando hasta él.
- El panel muestra bajo `resultado:` el motivo del último error, en español, con el mensaje del parser; se borra al aplicar con éxito.
- La línea de código se conserva al cerrar el Hacker Mode con `Esc` mientras no haya creado nada; al crear un elemento válido la línea queda libre, y un error la conserva para corregirla. Al cerrar el panel se olvidan el último resultado y su mensaje, así no describen el objeto que se inspeccione después.
- Fila `html:` en el panel del Hacker Mode ([D-140](docs/07-audit/decision-log.md#d-140)): muestra el elemento HTML que forma el objeto marcado. Componente `HtmlSource` en `codex_core`; el editor lo llena con lo escrito y `codex_world` lo da a la caja de madera y al panel de luz (este muestra `???` hasta que el jugador crea el botón `light-btn` que escucha, y entonces se completa: `HtmlReveal`) y la fila `escucha: id "light-btn"` (`Listens`), que da el `id` que espera sin revelar la estructura. `resultado:` suma el costo (`Applied (-1 energy)` o `Applied (sin costo)`).
- El `div` sin material se dibuja solo con un borde menta brillante y translúcido, con el cuerpo casi invisible; el Scanner lo resalta encendiendo el borde, sin su contorno de relleno.
- Un botón sin `id` se ve como `(sin id)` en el panel, en la pista y en el aviso `NoEffect`.
- `Ctrl+NumpadEnter` también aplica el código.

### Cambiado
- Un `id` equivocado ya no se corrige reemplazando el botón gratis: crear otro cuesta 1 de Energy y el equivocado queda en el mundo ([D-139](docs/07-audit/decision-log.md#d-139), que modifica D-138).
- La línea de entrada admite hasta 80 caracteres (antes 40) y el panel del Hacker Mode se ensancha a 440 px; la ayuda suma `[CTRL+ENTER] Aplicar`.
- `Collider` y `Solid` pasan de `codex_world` a `codex_core` (`codex_world` los re-exporta) para que `codex_hack` pueda apoyar el botón sin depender de `codex_world`.
- `Tab` abre el Hacker Mode aunque no haya objeto al alcance, para poder escribir y crear elementos en lugares vacíos ([D-141](docs/07-audit/decision-log.md#d-141), que sustituye esa parte de D-137): los campos del objeto muestran `-` y la pista dice "nada que inspeccionar aquí    [TAB] Escribir".
- La pista y el panel siguen al objeto marcado aunque su `Inspectable` no cambie.
- Cursor en la línea del Hacker Mode ([D-142](docs/07-audit/decision-log.md#d-142), que modifica D-137): `←`/`→`, `Inicio`/`Fin`, `Supr` y `Retroceso` editan en el cursor, y se escribe donde está (`|` en el medio, `_` al final). El objeto marcado se cambia con `↓` (siguiente) y `↑` (anterior), teclas firmes ([D-144](docs/07-audit/decision-log.md#d-144)). Sin tope de elementos creados, por ahora ([D-145](docs/07-audit/decision-log.md#d-145)); Q-125 suma la propuesta `/restore`.
- Panel del Hacker Mode rediseñado en secciones, cada una con su fondo, borde y color: `ELEMENTO` (verde: id, material, dureza, escucha, html), `CÓDIGO` (azul: la línea en el texto más claro, el resultado y el error en rojo suave), `energy` (ámbar) y las ayudas al pie, más chicas y apagadas, con `[↑/↓] Objeto`. Entre secciones hay 14 px de aire, y el panel pasa de 440 a 520 px.
- Lo recién creado con el panel abierto queda seleccionado y primero en la lista, y se puede seguir con `↓`/`↑` desde ahí ([D-146](docs/07-audit/decision-log.md#d-146), que modifica D-137).
- Un `id` largo en las filas `id:` y `escucha:` del panel se parte en varias líneas en vez de salirse.
- Pulsar `E` con éxito borra un `NoEffect` anterior de `resultado:`; antes quedaba desactualizado.
- Contrato de `codex_core` ampliado para el editor de HTML de S3: `Player` se mueve ahí desde `codex_world` (que lo re-exporta), se suma el mensaje `ControlHandled` (el panel de luz lo emite al recibir su id) e `Inspectable.id` pasa a `Cow<'static, str>` para admitir ids creados en tiempo de ejecución. `codex_hack` deja de depender de `codex_world`. `codex_hack` lo usa para el editor y el botón ([D-138](docs/07-audit/decision-log.md#d-138)).
- Tabla de controles de la [especificación](docs/06-production/vertical-slice-spec.md#controles): seleccionar objeto en el Hacker Mode pasa a ser por cercanía automática, con `↓`/`↑` para cambiar ([D-137](docs/07-audit/decision-log.md#d-137), teclas por [D-142](docs/07-audit/decision-log.md#d-142)).

## [0.12.1] - 2026-12-18

Se puede salir del agua: saltar desde el fondo y desde la superficie.

### Corregido
- En el agua poco profunda (el charco de la demo) el jugador no podía salir: la brazada era proporcional a cuánto cuerpo estaba sumergido y con medio cuerpo no vencía a la gravedad. Ahora saltar desde el fondo funciona y la brazada es la misma con poca o mucha agua; así se sale por la orilla.
- Tampoco se podía saltar desde la superficie del agua cuando no hay piso bajo los pies (cuerpo casi seco, agua debajo): ahora hay un salto también ahí. Saltar repetido dentro del agua sirve de brazada.

## [0.12.0] - 2026-12-18

El jugador pisa la arena y flota o se hunde en el agua en vez de apartarlos.

### Agregado
- El jugador pisa la arena en lugar de apartarla: la arena es suelo (sube escalones de hasta 4 celdas, una pared más alta lo frena, camina al 60 % sobre ella) y desde ella se puede saltar. En el agua el empuje lo hace hundirse de a poco, el agua lo frena y mantener salto nada hacia arriba. `contact.rs` mide lo que toca el cuerpo en la grilla; `Grid::count_in` y `Grid::first_row_with` consultan rectángulos.

### Cambiado
- El jugador ya no se marca como sólido en la grilla (no empuja el material) y nace en x = −400, fuera del montículo de arena de la demo.

## [0.11.0] - 2026-12-18

S1 paso 6 y escala de ventana: medición con las reglas completas, resolución 320×180 (D-136) y pantalla completa con `F11`.

### Agregado
- I-19 en ideas: quemarse con el fuego (depende del HP; se diseña junto con I-15 e I-18).
- D-136: la grilla de simulación queda en 320×180 (Q-16, resolución; provisoria hasta medir en el equipo de Horacio).
- Escala de ventana: la ventana se puede redimensionar; la escena se dibuja con el mayor factor entero del lienzo 320×180 (×3 en 960×540, ×6 en 1920×1080), centrada y con barras negras, y la interfaz escala con ella. `F11` alterna pantalla completa sin bordes.
- S1, paso 6: medición de rendimiento con las reglas completas. `cargo run --release -p codex_sim --example bench` mide el costo de cada paso de la simulación sin Bevy; `CODEX_STRESS=1` (junto con `CODEX_BENCH`) mide el juego con lluvia continua de agua y arena. Resultados y propuesta para la Q-16 en `docs/06-production/s1-simulation-plan.md`: a 512×288 la simulación usa menos del 9 % del presupuesto de un paso.

## [0.10.0] - 2026-12-18

S1 paso 5: el humo cambia la visibilidad con una neblina que se oscurece según cuánto humo hay.

### Agregado
- I-18 en ideas: oxígeno y asfixia cuando el humo, la arena, el agua u otro material cubre al jugador.
- S1, paso 5: el humo cambia la visibilidad. La grilla resume el humo en bloques de 6×6 celdas (`Grid::write_haze`) y una neblina oscura, con filtro suave y delante del jugador y la caja, se vuelve más opaca cuanto más humo hay, hasta casi tapar la escena. Detrás del velo del panel de luz.

## [0.9.0] - 2026-12-18

S1 paso 4: fuego, humo y combustión de la caja de madera, con la arena y el agua que la apagan.

### Agregado
- S1, paso 4: fuego y humo en la grilla. La llama sube, dura poco sin combustible, se apaga al tocar agua y se vuelve humo; el humo sube, se desparrama bajo el techo y se disipa; el agua y la arena lo atraviesan al caer.
- Combustión de objetos rígidos (`Burnable`, en `codex_world`): el agua que toca a un objeto lo moja; el fuego lo calienta (primero evapora la humedad); seco y a 300° arde, suelta llamas y se consume hasta desaparecer; el agua lo apaga. La caja `WOOD_BOX_001` es de madera: arde si está seca y no arde si el agua la rodea.
- La arena sofoca el fuego ([materials-matrix]): si cae sobre una llama o la cubre por arriba, la apaga; un objeto en llamas se apaga si la arena cubre al menos un tercio de su contorno (proporción propuesta).
- I-16 en ideas: qué le pasa a un objeto consumido (ceniza, quebrarse, desintegrarse o partirse por píxeles).
- I-17 en ideas: mucho fuego sobre arena hace vidrio.
- Pendiente anotado en el plan de S1: el jugador pisa la arena y flota en el agua en vez de apartar el material (ampliación de I-15).
- Herramienta de prueba: el botón del medio del mouse enciende fuego.

## [0.8.0] - 2026-12-18

S1 paso 3: el piso, el pedestal, la caja y el jugador son sólidos para la grilla de materiales.

### Agregado
- I-14 (terreno hecho de materiales que se ablanda como tierra floja) e I-15 (el jugador interactúa distinto según lo que pisa) en ideas.
- S1, paso 3: el piso, el pedestal, la caja y el jugador son sólidos para la grilla (`Grid::add_solid`): el agua y la arena no los atraviesan, se apoyan y se acumulan contra ellos. Si un cuerpo se mueve hacia el material, lo empuja hacia arriba sin perderlo. Todo cuerpo con `Collider` cuenta, así que lo que cambie el Hacker Mode también empuja el material.

### Cambiado
- El piso y el pedestal ya no son paredes escritas en la grilla: salen de sus `Collider`, igual que la caja y el jugador.

## [0.7.0] - 2026-12-18

S1 paso 2: la arena y el agua caen, se apilan y fluyen con reglas propias, y el jugador queda apoyado en el piso.

### Agregado
- I-13 en ideas: arena mojada que filtra el agua.
- S1, paso 2: reglas de caer y fluir en `codex_sim` (`Grid::step`): la arena cae, se apila y se hunde en el agua; el agua cae, resbala en diagonal y se corre hacia huecos (hasta 64 celdas, pasando por encima de escalones de agua a su altura) hasta aquietarse y quedar pareja; la arena a veces resbala dos celdas, para que el montículo no quede empinado. Reglas deterministas y con tests. Corren en `FixedUpdate`, con pausa. El piso y el pedestal son sólidos invisibles de la grilla; la caja y el jugador, todavía no (paso 3).
- Herramienta de prueba: con el mouse, botón izquierdo vierte agua y derecho arena.
- Paleta de personajes `docs/00-overview/codex-character-palette.gpl` (contorno gris, pieles clara y morocha, pelo, telas, cuero, metal y acentos).

### Corregido
- El sprite del jugador tenía una fila vacía bajo las botas y flotaba 3 px sobre el piso: las piernas se alargan una fila y apoya.

## [0.6.0] - 2026-12-18

Empieza S1: la grilla de celdas con arena y agua de muestra, dibujada en una textura, y la medición de FPS.

### Agregado
- S1, paso 1: crate `codex_sim` con la grilla de celdas (`Grid`, `Cell`: vacío, pared, arena, agua), sin dependencias; vista en `codex_world` (`SimViewPlugin`) que dibuja la grilla en una sola textura sin suavizado, con arena y agua de muestra apoyadas en el piso.
- Medición de rendimiento en `codex_game`: FPS en el título de la ventana, y `CODEX_GRID=ANCHOxALTO` y `CODEX_BENCH=SEGUNDOS` para medir sin límite de FPS. Resultados en `docs/06-production/s1-simulation-plan.md`.
- Piskel anotado como herramienta de pruebas en `docs/06-production/art-workflow.md`.
- Plan de S1 (`docs/06-production/s1-simulation-plan.md`): simulación de agua, fuego y humo en seis pasos, con la medición de FPS y resolución al final.
- Flujo de trabajo del arte (`docs/06-production/art-workflow.md`): herramientas, reparto entre Claude y Arturo, y una mini guía de LibreSprite.

### Corregido
- `FLOOR_TOP` pasa de −93 a −96, que es donde está el borde del piso en `chamber.png` (fila 122 de 180): el jugador y la grilla flotaban 3 px sobre el piso.

## [0.5.0] - 2026-12-18

El jugador de S0 gana su primer sprite, con ciclo de caminar, y se anotan las ideas y los pendientes de arte.

### Agregado
- I-09 en ideas: homenaje a la cultura argentina (leyendas, lenguas, música) cuando sea coherente con el juego.
- I-10 (Felipe, el gato), I-11 (los tres en el juego) e I-12 (curarse con mate) en ideas.
- Pendientes en el roadmap: escala de la ventana en pantalla completa, y arte que falta con el momento de evaluar herramientas de IA para sprites.
- La paleta de la guía de estilo como archivo `docs/00-overview/codex-palette.gpl`, para cargar en LibreSprite o Aseprite.

### Cambiado
- El jugador de S0 pasa de rectángulo a un sprite provisional de 20×32 px: pelo colorado y un morral con el termo asomando, con el sombreado de tres tonos de la caja y la paleta de la guía de estilo. La hoja `codex_world/assets/player.png` trae 5 cuadros: el jugador parado y un ciclo de caminar de 4 cuadros, que se anima a 10 cuadros por segundo mientras avanza por el piso y se detiene con la pausa. Se espeja al caminar hacia la izquierda. La caja de colisión no cambia: el dibujo sobresale por arriba.

## [0.4.0] - 2026-12-18

El panel de luz entra al mundo de S0, con el contrato que desbloquea el trabajo del frente de código, y se suma la guía de estilo de arte.

### Agregado
- Contrato del panel de luz en `codex_core`: `LIGHT_BUTTON_ID` (`"light-btn"`), el mensaje `ControlPressed { id }` que emite el frente de código (S3), el componente `LightPanelState` (`Off`/`On`) y el marcador `Inspected`, que indica qué objeto muestra el panel del Hacker Mode. Todavía nada los usa: el panel llega en el PR siguiente.
- I-06 (apps del Hacker Mode como poderes, con las mejoras como actualizaciones), I-07 (elegir personaje jugable) e I-08 (hackear el juego para cambiar de personaje) en ideas, y la regla en `CLAUDE.md` de anotar ahí las ideas de mecánica que surjan.
- Pendientes del panel de luz en el roadmap de prototipado.
- Panel de luz en el mundo (`codex_world`): entidad `light-panel` en la zona segura, con arte provisional y estado inicial `Off`. La sala empieza oscura; `ControlPressed` con el id `light-btn` enciende el panel, quita el velo oscuro y se queda `On`. Cualquier otro id no hace nada.
- Guía de estilo de arte (`docs/00-overview/art-style-guide.md`) y D-135: estilo, paleta, escala de personajes (~24–32 px sobre un canvas de 320×180) y proceso para los casos sin assets. Resuelve Q-87.
- I-05 en ideas: Hacker Mode como libro de magia, tableta o dispositivo digital.

## [0.3.0] - 2026-12-18

Segunda mitad de la entrega D de S0: el Hacker Mode con panel, línea de entrada y estilo de terminal. Con esto S0 queda armado a la espera de la prueba conjunta.

### Agregado
- Hacker Mode con estado abierto/cerrado (`HackMode`, `codex_hack`): `Tab` abre y `Esc` cierra (con el panel abierto `Tab` es una tecla más); la pausa de `Simulation` se deriva de ese estado. Sin cambios en el contrato de `codex_core`.
- Línea de entrada en el panel del Hacker Mode: con el modo abierto lo que se tipea aparece como `> texto_` (hasta 40 caracteres, `Backspace` borra, se vacía al cerrar). El texto todavía no se ejecuta.
- Fuente JetBrains Mono Regular (SIL OFL 1.1) embebida en `codex_hack`, con su licencia en `crates/codex_hack/assets/fonts/OFL.txt` ([D-133](docs/07-audit/decision-log.md#d-133)).
- Panel del Hacker Mode con `bevy_ui` y estilo de terminal de fósforo verde ([D-133](docs/07-audit/decision-log.md#d-133)) (`codex_hack`): con el modo abierto muestra ID, material y dureza del objeto compartido, que se actualizan en vivo; con el modo cerrado queda una pista inferior. Reemplaza la lectura con `Text2d`. Va a la derecha de la pantalla, con borde menta, título violeta, etiquetas apagadas y valores en columna; la pista queda abajo a la derecha. Activa la feature `bevy_ui_render` de Bevy (dependencias nuevas en `Cargo.lock`).
- Decisión [D-134](docs/07-audit/decision-log.md#d-134) (cierra Q-121): `Tab` abre el Hacker Mode y solo `Esc` lo cierra. La selección de objeto y su contorno pasan del S0 al S3 ([prototype-roadmap](docs/06-production/prototype-roadmap.md)).

## [0.2.0] - 2026-12-18

Primera mitad de la entrega D de S0: el jugador se mueve por la sala.

### Agregado
- `CHANGELOG.md` y la descripción del flujo de ramas y versiones en `CLAUDE.md`.
- Movimiento del jugador en S0 (`codex_world`, entrega D): caminar con A/D o flechas, saltar con Espacio/W/flecha arriba, detección de suelo y colisión con el piso, el pedestal, la caja y las paredes. Es física a mano con cajas rectangulares (AABB), sin motor de física: la elección de motor queda para más adelante. Respeta la pausa de `Simulation` y no arrastra teclas pulsadas durante ella.

## [0.1.0] - 2026-12-17

Primera versión etiquetada. Cierra el concepto del juego y deja funcionando la escena S0.

### Agregado
- Escena S0 con Rust 1.93.1 y Bevy 0.17.3: una caja sobre una plataforma con puntos de luz que ascienden. Con **Tab** se pausa la simulación y se inspecciona la caja (`WOOD_BOX_001`, `Madera`, `Dureza: 25`); con **Tab** otra vez la simulación sigue. Mundo e inspección comparten una sola caja.
- Workspace de Cargo con cuatro crates: `codex_core` (contrato compartido `Inspectable` y `Simulation`), `codex_world`, `codex_hack` y `codex_game`.
- Tres misiones del Archivo de rutas propuestas para pruebas de mesa.
- Cierre conceptual y documental de THE CODEX, con la secuencia acordada para S0 y la primera prueba jugable.
- D-108: la amnesia de NAVI es de identidad, no técnica.
- Referencias de arte anotadas como pendiente para Arturo (Q-87).
- Documentación de diseño inicial en `docs/` y los PDFs originales en `THE_CODEX_Paquete_Documentacion/`.

### Cambiado
- `.gitattributes` marca los PDFs y otros binarios para que git no los altere.

[Sin publicar]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.34.0...dev
[0.34.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.33.0...v0.34.0
[0.33.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.32.1...v0.33.0
[0.32.1]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.32.0...v0.32.1
[0.32.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.31.0...v0.32.0
[0.31.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.30.0...v0.31.0
[0.30.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.29.0...v0.30.0
[0.29.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.28.0...v0.29.0
[0.28.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.27.0...v0.28.0
[0.27.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.26.0...v0.27.0
[0.26.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.24.0...v0.25.0
[0.24.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.23.0...v0.24.0
[0.23.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.21.2...v0.22.0
[0.21.2]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.21.1...v0.21.2
[0.21.1]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.21.0...v0.21.1
[0.21.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.19.1...v0.20.0
[0.19.1]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.19.0...v0.19.1
[0.19.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.17.2...v0.18.0
[0.17.2]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.17.1...v0.17.2
[0.17.1]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.12.1...v0.13.0
[0.12.1]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ArturoGabrielRamirez/the-codex/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ArturoGabrielRamirez/the-codex/releases/tag/v0.1.0
