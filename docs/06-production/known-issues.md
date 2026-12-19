# Problemas conocidos

Lo que se ve fallar jugando y todavía no se arregló. Cada entrada dice qué se vio, quién lo vio, una hipótesis (sin confirmar) y cómo analizarla. Al arreglarse se pasa al CHANGELOG (`Corregido`) y se saca de acá. Nada de esto está decidido: son notas para analizar a su tiempo.

<a id="k-01"></a>
## K-01 · El personaje vibra sobre la arena

- **Se vio:** parado sobre arena, el personaje se mueve rápido hacia arriba y abajo, como si rebotara. (Arturo, 2026-12-19)
- **Hipótesis:** el piso de arena se decide cada cuadro con `contact::sample` (`lift`, `snap_down`) y la arena también se mueve cada paso de simulación (a 64 por segundo, el juego va a otra frecuencia): si el cuerpo se levanta, la medida del cuadro siguiente es distinta y lo baja, y así en vaivén. También puede ser que la gravedad lo hunda una fracción cada cuadro y el levantado lo suba.
- **Medido (2026-12-19):** parado sobre el montículo de la demo, la `y` oscila entre −10 y −8 con un ciclo de 3 cuadros, un cambio en cada cuadro. Confirma que son `lift` y `snap_down` alternándose, no la arena moviéndose.
- **Cómo analizarlo:** registrar la `y` del jugador cuadro por cuadro parado sobre un montículo quieto y ver la amplitud; mirar si el `snap_down` y el `lift` se alternan; probar con una zona de histéresis (no volver a medir hasta que cambie algo de más de una celda). Un test que exija que la `y` quede dentro de un margen durante 200 cuadros debería fallar hoy.
- **Se cruza con:** [I-35](../07-audit/ideas.md#i-35) (el modelo de suelo y enterrado cambia justo esta medición): conviene arreglarlo dentro de B2, no por separado.

<a id="k-02"></a>
## K-02 · La asfixia empieza con el agua al cuello

- **Se vio:** con el agua llegando al cuello, el jugador ya se asfixia; tendría que hacerlo recién cuando cubra la nariz como mínimo, o la cabeza entera. (Arturo, 2026-12-19)
- **Causa probable:** `HEAD_ROWS` (6 filas, 18 px) cuenta desde el borde de arriba del `Collider` (66 px), pero el dibujo del jugador mide 96 px con los pies alineados al `Collider`: la **cabeza dibujada sobresale por arriba de la caja**. El borde de arriba de la caja cae a la altura del cuello o del mentón del dibujo, no de la nariz.
- **Medido en el sprite nuevo (2026-12-19):** el pelo llega a 96 px sobre los pies, la nariz está a 63–72 px, la boca a 60–66 y la caja mide 66 px. Hoy se mide el 50 % de los 18 px de arriba de la caja (el agua a ~57 px, el cuello). Decisión pendiente en [Q-153](../07-audit/open-questions.md#q-153) y [Q-154](../07-audit/open-questions.md#q-154).
- **Cómo arreglarlo:** medir la cobertura en una banda a la **altura de la nariz del dibujo**, que está por encima de la caja (por ejemplo a 76 a 84 px de los pies), no en la caja; o poner en una constante la altura de la boca y que ese valor siga al sprite cuando cambie (el personaje nuevo es modular). Regla propuesta: respira mientras la nariz esté afuera; se asfixia cuando la nariz queda cubierta.
- **Se cruza con:** el sprite nuevo del personaje y la caja de colisión (conviene decidir si la caja se ajusta al dibujo). [D-152](../07-audit/decision-log.md#d-152) define el medidor de aire; no dice dónde está la boca.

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
