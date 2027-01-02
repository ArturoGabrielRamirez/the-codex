# Problemas conocidos

Lo que se ve fallar jugando y todavía no se arregló. Cada entrada dice qué se vio, quién lo vio, una hipótesis (sin confirmar) y cómo analizarla. Al arreglarse se pasa al CHANGELOG (`Corregido`) y se saca de acá. Nada de esto está decidido: son notas para analizar a su tiempo.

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

<a id="k-06"></a>
## K-06 · El hueso suelto del Esqueleto atraviesa la arena

- **Se vio:** un hueso del Esqueleto que queda suelto sobre o dentro de la arena **cae a través de ella** hasta el piso, igual que hacía con la caja grande antes de corregirla. (Arturo, 2027-01-01, probando E-2)
- **Hipótesis (sin confirmar):** `rest_bones` ([skeleton.rs](../../crates/codex_world/src/skeleton.rs)) decide dónde apoyarse mirando solo las entidades con `Solid` y **no lee la grilla de materiales** (`SimGrid`). La arena no es un `Solid`, así que para el hueso no hay nada debajo. La caja se arregló con el apoyo sobre sólidos, pero lo mismo hay que hacer con la arena.
- **Cómo seguir:** que el hueso suelto se apoye en la celda de arena más alta que tenga debajo (y en la ceniza, que también frena los huesos en vuelo), y que si queda metido en un montón **suba hasta la superficie** en vez de atravesarlo. Un test por caso: cae sobre un montón bajo, queda metido en un montón alto, y el montón se desmorona debajo. Hay que decidir qué pasa si la arena **se mueve** (un derrumbe): si el hueso se hunde o lo arrastra. Es de la familia de [K-04](#k-04) (los objetos y la arena).
