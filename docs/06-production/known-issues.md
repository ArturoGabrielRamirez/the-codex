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
## K-06 · El cuerpo atraviesa la ceniza y la bolsa no la junta del piso

- **Se vio:** el jugador pasa por un montón de ceniza como si no estuviera: no la pisa ni se hunde. Con la bolsa en la mano y `E` apretada no junta nada, aunque [D-182](../07-audit/decision-log.md#d-182) dice que se junta con la bolsa. (2026-12-28, probando el `div` de ceniza)
- **Por qué:** `contact.rs` busca solo `Cell::Sand` como suelo. Como el jugador no se apoya en la ceniza, sus pies quedan en el piso, y la bolsa toma lo que está debajo de los pies ([D-195](../07-audit/decision-log.md#d-195)). Medido en la escena, cayendo sobre un montículo de 8 celdas: con arena queda 19 px arriba y junta 185 gotas; con ceniza, 0 y 0.
- **Cómo seguir:** decidir si la ceniza sostiene, entierra y ahoga como la arena, o si es más blanda. Si es igual, alcanza con que el contacto la cuente junto con la arena. Hace falta antes de que la madera al arder la deje (P0-6 del [plan de criaturas](creatures-plan.md)), porque si no, no se podría juntar.
