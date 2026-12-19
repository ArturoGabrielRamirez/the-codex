# Problemas conocidos

Lo que se ve fallar jugando y todavía no se arregló. Cada entrada dice qué se vio, quién lo vio, una hipótesis (sin confirmar) y cómo analizarla. Al arreglarse se pasa al CHANGELOG (`Corregido`) y se saca de acá. Nada de esto está decidido: son notas para analizar a su tiempo.

<a id="k-01"></a>
## K-01 · El personaje vibra sobre la arena

- **Se vio:** parado sobre arena, el personaje se mueve rápido hacia arriba y abajo, como si rebotara. (Arturo, 2026-12-19)
- **Hipótesis:** el piso de arena se decide cada cuadro con `contact::sample` (`lift`, `snap_down`) y la arena también se mueve cada paso de simulación (a 64 por segundo, el juego va a otra frecuencia): si el cuerpo se levanta, la medida del cuadro siguiente es distinta y lo baja, y así en vaivén. También puede ser que la gravedad lo hunda una fracción cada cuadro y el levantado lo suba.
- **Cómo analizarlo:** registrar la `y` del jugador cuadro por cuadro parado sobre un montículo quieto y ver la amplitud; mirar si el `snap_down` y el `lift` se alternan; probar con una zona de histéresis (no volver a medir hasta que cambie algo de más de una celda). Un test que exija que la `y` quede dentro de un margen durante 200 cuadros debería fallar hoy.
- **Se cruza con:** [I-35](../07-audit/ideas.md#i-35) (el modelo de suelo y enterrado cambia justo esta medición): conviene arreglarlo dentro de B2, no por separado.

<a id="k-02"></a>
## K-02 · La asfixia empieza con el agua al cuello

- **Se vio:** con el agua llegando al cuello, el jugador ya se asfixia; tendría que hacerlo recién cuando cubra la nariz como mínimo, o la cabeza entera. (Arturo, 2026-12-19)
- **Causa probable:** `HEAD_ROWS` (6 filas, 18 px) cuenta desde el borde de arriba del `Collider` (66 px), pero el dibujo del jugador mide 96 px con los pies alineados al `Collider`: la **cabeza dibujada sobresale por arriba de la caja**. El borde de arriba de la caja cae a la altura del cuello o del mentón del dibujo, no de la nariz.
- **Cómo arreglarlo:** medir la cobertura en una banda a la **altura de la nariz del dibujo**, que está por encima de la caja (por ejemplo a 76 a 84 px de los pies), no en la caja; o poner en una constante la altura de la boca y que ese valor siga al sprite cuando cambie (el personaje nuevo es modular). Regla propuesta: respira mientras la nariz esté afuera; se asfixia cuando la nariz queda cubierta.
- **Se cruza con:** el sprite nuevo del personaje y la caja de colisión (conviene decidir si la caja se ajusta al dibujo). [D-152](../07-audit/decision-log.md#d-152) define el medidor de aire; no dice dónde está la boca.

<a id="k-03"></a>
## K-03 · Los FPS caen con mucha arena o agua

- **Se vio:** con arena o agua cubriendo casi la mitad de la pantalla el contador marca 3 FPS (arena) y 6 FPS (agua). (Arturo, 2026-12-19, capturas)
- **Lo que se midió** (`cargo run -p codex_sim --example bench`, grilla 320×180, 21 000 celdas ocupadas): **release 0,20 ms por paso**; **debug 6,16 ms por paso** (con 30 000 celdas y fuego, 8,9 ms). Es unas **30 veces más lento en debug**, y el presupuesto de un paso a 64 por segundo es de 15,6 ms.
- **Hipótesis principal:** las capturas son de una **build de debug**. La simulación corre en `FixedUpdate` a 64 pasos por segundo y, cuando un paso tarda más que su presupuesto, Bevy **recupera los pasos atrasados dentro del mismo cuadro**: cada cuadro hace más pasos, cada paso tarda más, y los FPS se desploman en vez de bajar de a poco (la "espiral de la muerte"). Con poca arena el paso entra en el presupuesto y no se nota; con mucha, se cruza el borde.
- **Dato de Arturo (2026-12-19, más contexto):** pasado un rato, con la arena quieta, el consumo baja y los FPS se estabilizan en **60**. Al agregar arena casi hasta el tope de la sala, baja a **30 y oscila entre 21 y 30**. Eso apunta a que el costo depende de **cuánto se mueve** y de **cuánta masa hay**, y no solo del volumen total: lo quieto se estabiliza, lo que está cayendo o fluyendo no. También es coherente con que la textura solo se vuelve a subir cuando algo cambia (`step_grid` marca la grilla como cambiada solo si se movió algo). Quedan por separar dos costos que el benchmark mide aparte: el **paso** de la simulación y el **paso a píxeles** (`a píxeles`, 3,3 ms por cuadro en debug a 320×180 con la bruma de humo), que se paga cada vez que algo cambia.
- **Lo que no se sabe:** cuántos pasos por cuadro corre realmente en la prueba de Arturo, y cuánto pesan aparte `sync_solids` y el resto de los sistemas en debug. Hay que medirlo.
- **Cómo analizarlo, de menos a más trabajo** (a ver con Arturo y Horacio):
  1. **Confirmar con release:** `cargo run --release -p codex_game` con la misma cantidad de arena y agua. Si anda bien, el problema es solo el perfil de desarrollo.
  2. **Optimizar la build de desarrollo:** `Cargo.toml` no tiene ningún `opt-level` para `dev`. Subir el de `codex_sim` (y el de las dependencias) en `[profile.dev.package.*]` suele dejar la build de desarrollo a velocidad parecida a release sin perder los avisos de depuración.
  3. **Tope de pasos por cuadro:** limitar los pasos atrasados que se recuperan en un cuadro, para que un paso lento baje la velocidad de la simulación en vez de los FPS.
  4. **Simular solo lo que se mueve** (lo que Arturo propone): dividir la grilla en bloques (por ejemplo de 16×16 celdas) y marcar cuáles se movieron en el último paso; un bloque quieto, cuyos vecinos tampoco se movieron, **duerme** y no se recorre hasta que algo lo toque. La arena y el agua en reposo, casi la mitad de la pantalla, dejarían de costar. Es la forma más general y la que escala a grillas más grandes.
  5. **Procesar solo la capa de arriba:** una variante de 4 que mira solo la superficie de cada columna; sirve para arena apilada pero no para el agua, que se mueve en todo su volumen.
- **Qué cuidar con el sueño de bloques:** un bloque dormido tiene que despertar cuando se le agrega material, se le quita el apoyo o lo toca un cuerpo; el fuego y el humo nunca duermen; y los resultados tienen que ser idénticos a simular todo (un test que compare las dos formas cuadro a cuadro).
- **Referencias:** [S1](s1-simulation-plan.md#rendimiento); a 320×180 la aplicación entera corre a ~850 FPS en release. El presupuesto propuesto en [body-material-interaction](../03-systems/body-material-interaction.md): la simulación más los cuerpos, no más del 15 % de un paso.

<a id="k-04"></a>
## K-04 · Los objetos no tienen fricción ni inclinación

- **Se vio:** un botón que cae sobre la arena queda **siempre derecho**, flotando a un píxel, sin acomodarse ni inclinarse. En una pendiente no resbala. (Arturo, 2026-12-19, con B1 ya andando)
- **Por qué:** B1 es solo vertical a propósito (`objects.rs`): sin movimiento lateral, sin rotación y sin fricción. Está en «Lo que falta» de los objetos en [body-material-interaction](../03-systems/body-material-interaction.md#32-objetos-caja-cofre-mímico-botones-y-div-creados).
- **Cómo seguir:** movimiento lateral con fricción contra la arena (resbalar por la pendiente según el ángulo), y quizá rotación o apoyo en dos puntos para que se asiente. Es parte de [I-35](../07-audit/ideas.md#i-35); hay que decidir si los objetos rotan o se deslizan derechos (costo y arte de un sprite rotado).

<a id="k-05"></a>
## K-05 · El agua no se comporta como agua con los cuerpos

- **Se vio:** el agua no hace flotar y no frena la caída como haría el agua real. Y a veces el jugador **no parece caminar por el agua** cuando es poco profunda, ni se frena al caer dentro, igual que los objetos. (Arturo, 2026-12-19)
- **Hipótesis:** (a) en los objetos, la fracción sumergida se mide **junto a los costados** y la caja aparta el agua, así que un cuerpo ancho sobre agua poco profunda o que cae rápido puede leer menos agua de la real, y el arrastre actual (`WATER_DRAG`) es débil; hay que medir cuánto frena en un test con distintas profundidades. (b) En el jugador, `contact.rs` mide el agua en su caja, pero la física de caminar no cambia con el agua poco profunda (ni velocidad, ni arrastre al caer): hoy solo cuenta para flotar o ahogarse. Es lo que pide [I-15](../07-audit/ideas.md#i-15).
- **Cómo analizarlo:** un test por profundidad (charco, rodilla, cintura, cabeza) que registre la `y` y la velocidad de un objeto y del jugador; fijar valores esperados (entrar en el agua frena a una fracción de la velocidad; en charco se camina más lento; flota al estar la mitad sumergido). Va con B3 (medio enterrado) de [I-35](../07-audit/ideas.md#i-35).
