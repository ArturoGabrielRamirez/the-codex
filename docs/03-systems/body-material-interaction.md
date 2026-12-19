# Cuerpos y materiales: un solo modelo ([I-35](../07-audit/ideas.md))

> **Estado:** análisis con [D-156](../07-audit/decision-log.md#d-156) tomada (cavar mueve granos pero se empieza atravesando; los objetos tienen gravedad, soporte, peso y flotabilidad; el jugador pisa un elemento creado cuando es lógico). Lo demás sigue siendo `PROPUESTA` y nada está programado. Responde a la idea [I-35](../07-audit/ideas.md): que todo cuerpo (jugador, enemigos, botones, objetos) fricione con todo material de la grilla. [Q-139] también está resuelta ([D-157](../07-audit/decision-log.md#d-157))(../07-audit/open-questions.md). Se apoya en el código de `main` al 2026-12-18.

## 1. Qué pasa hoy

Cada cuerpo se resolvió por separado, en distintos momentos, y no comparten reglas.

| Cuerpo | Para la grilla | Arena | Agua | Fuego | Humo |
|---|---|---|---|---|---|
| **Jugador** | no es sólido: no aparta el material | la **arena que toca el cuerpo lo levanta**, como un escalón (hasta 4 celdas se sube caminando); una pared más alta lo frena; con arena bajo los pies se apoya | flota y nada (flotación 0,9, arrastre, brazada); la cabeza bajo el agua gasta aire | lo prende y lo quema ([burning](../../crates/codex_world/src/burning.rs)); la arena que lo cubre lo apaga | solo tapa la vista de Naranjoso |
| **Objetos de la sala** (caja, pedestal, piso, paredes) | **sólidos**: cada tick la grilla los marca como pared y el material que tenían adentro se desplaza | se apila alrededor y encima | igual | la caja de madera arde (`Burnable`) | — |
| **Mímico** | sólido, como la caja | igual que la caja | igual | no arde | — |
| **Naranjoso** | **ni sólido ni lo mueve nada**: tiene su propia caja (`Body`), camina por el material sin apartarlo y sin frenarse | lo atraviesa | lo atraviesa (no flota todavía) | no lo afecta | tapa su vista |
| **Elementos creados** (botón, `div`) | **no tienen `Collider` ni `Solid`**: para la grilla no existen | la arena cae encima y los **tapa a la vista**; no los levanta ni los mueve | idem | no arden | — |
| **Material derramado** (`div` con material) | llena solo celdas libres de su caja | — | — | — | — |

Consecuencias que ya se ven:

1. **Arena creada sobre el jugador:** las celdas de arena aparecen dentro del cuerpo y `contact::sample` mide `lift`, así que el jugador **sube sobre ella**. Es lo que I-35 quiere cambiar.
2. **Botón junto a la arena:** `element_position` calcula el apoyo con los `Collider` y los elementos creados, sin mirar la grilla ([Q-133](../07-audit/open-questions.md#q-133)). Como el botón no es un cuerpo de la grilla, la arena lo cubre y queda "enterrado" a la vista.
3. **Naranjoso** ignora todo material; el agua del estanque de la demo y la arena le dan igual.
4. **La asfixia ya usa el modelo nuevo a medias:** `head_covered` cuenta arena y agua sobre la cabeza, pero la arena de ahí nunca se queda porque el jugador sube sobre ella.

## 2. Qué se pide

- Todos los cuerpos fricionan con todos los materiales; ninguno es un caso aparte.
- Un botón creado **no se hunde**.
- Arena creada **encima** del jugador **no lo eleva**: se comporta como arena y lo **entierra**.
- El jugador sale **cavando** o con **saltos cortos** hasta salir del todo.

## 3. Modelo propuesto

Tres clases de cuerpo, con una regla cada una. Es la propuesta, no lo decidido.

### 3.1 Estáticos (piso, pedestal, paredes)
Sólidos de la grilla, como hoy. Nada cambia.

### 3.2 Objetos (caja, cofre, Mímico, botones y `div` creados)
- **Sólidos de la grilla**: el material no entra y se apila alrededor y encima (hoy lo hacen la caja y el Mímico, no los creados).
- **No se hunden**: no tienen gravedad propia; se quedan donde se colocaron mientras tengan soporte (ver [Q-137](../07-audit/open-questions.md#q-137)).
- **Se colocan mirando la grilla**: la superficie sobre la que se apoya un objeto nuevo es la más alta entre el piso, otros objetos **y el material**. Eso necesita una consulta de altura de superficie por columna: un contrato nuevo en `codex_core` que `codex_world` implementa y `codex_hack` consume ([Q-139](../07-audit/open-questions.md#q-139)).
- Material derramado **dentro** de un objeto no entra: `pour_cells` ya llena solo celdas libres, pero hoy las celdas sólidas cuentan como libres si están vacías, así que hay que excluirlas.

### 3.3 Cuerpos vivos (jugador, enemigos)
Ocupan celdas pero **no las apartan**. Lo que cambia es **cómo se mide el material que los toca**: hoy cualquier arena en el cuerpo lo levanta; en el modelo nuevo se distingue:

| Dónde está la arena | Qué es | Efecto |
|---|---|---|
| **Bajo los pies** y a lo sumo hasta el escalón (4 celdas) | suelo | se camina encima, como hoy |
| **Alrededor del cuerpo, más arriba del escalón** | **enterrado** | no lo eleva; frena, y se sale cavando |
| **Sobre la cabeza** | enterrado con la cabeza tapada | gasta aire ([D-152](../07-audit/decision-log.md#d-152)) |

**Enterrado = medio viscoso.** Mientras la arena cubre el cuerpo por encima del escalón, se mueve como en un líquido espeso (reusa el modelo del agua con otros números): mucho arrastre, sin flotación, caminar casi imposible, y **salir cavando** = mantener salto o dirección da brazadas cortas hacia donde se apunta, que avanzan unas celdas por vez. Sale cuando deja de haber arena por encima del escalón. El número exacto (arrastre, brazada) se afina jugando.

Dos formas de que el cavar sea real ([Q-136](../07-audit/open-questions.md#q-136)):

- **A. Fantasma:** el cuerpo atraviesa los granos sin moverlos (como el agua hoy). Barato y simple; visualmente el jugador queda "dentro" de la arena.
- **B. Granos que se apartan:** cavar intercambia granos entre el cuerpo y su entorno. Más físico y coherente con "la física solo cambia por la simulación" ([D-004](../07-audit/decision-log.md#d-004)), pero cuesta simulación por cada brazada y hay que conservar la cantidad de arena.

**Naranjoso** es un cuerpo vivo con rasgos propios: **flota** en el agua (es su salida de la slice: la corriente se lo lleva y vuelve a su patrulla), la arena lo frena igual que al jugador si lo cubre, y rodar sobre arena suelta le quita velocidad.

## 4. Tabla de decisiones: cuerpo × material

`—` = ya existe como se pide; `NUEVO` = cambia o se agrega.

| Cuerpo \ Material | Arena | Agua | Fuego | Humo |
|---|---|---|---|---|
| **Estático** | — (la apila) | — | no arde | — |
| **Objeto sólido** | — (la apila) | — | arde si es de madera | — |
| **Objeto creado** | **NUEVO:** sólido para la grilla; la arena lo rodea sin taparlo y no lo levanta | NUEVO: igual; la superficie de agua puede sostenerlo o no ([Q-137](../07-audit/open-questions.md#q-137)) | arde según su material | — |
| **Jugador** | **NUEVO:** suelo si está bajo los pies; enterrado si lo cubre (viscoso, cavar, asfixia) | — (flota, nada, aire) | — (prende, quema) | NUEVO: opcional, tapa el aire con el tiempo ([I-18](../07-audit/ideas.md)) |
| **Naranjoso** | NUEVO: lo frena y lo entierra | NUEVO: flota y lo lleva la corriente | NUEVO: se asusta o se quema | — (le tapa la vista) |
| **Mímico** | como objeto sólido | igual | igual | — |

## 5. Casos borde a resolver (lista de pruebas)

1. Se crea arena sobre el jugador **parado** en el piso: lo entierra hasta donde cubra.
2. Se crea arena sobre el jugador **saltando**: cae con el cuerpo, se apila sobre él al aterrizar o lo cubre en el aire.
3. Arena creada **solo a la altura de la cabeza**, con el cuerpo libre debajo (un grano en columna): ¿tapa el aire sin enterrar?
4. Jugador **en el agua** y se crea arena encima: mezcla de medios (agua + arena); ¿cuál manda? Propuesta: el más denso del que cubre más cuerpo.
5. Arena creada sobre el jugador **ya quemándose**: apaga (ya existe, 30 %) y entierra.
6. Jugador enterrado **pulsa `E`** o abre el Hacker Mode: ¿puede? Propuesta: el Hacker Mode siempre (pausa el mundo, [D-151](../07-audit/decision-log.md#d-151)); `E` sí.
7. Jugador enterrado **sin poder salir** (cavar no avanza, aire 0): termina muriendo; hay que **garantizar** que haya salida o que la muerte sea legible ([Q-131](../07-audit/open-questions.md#q-131), [D-152](../07-audit/decision-log.md#d-152)).
8. **Pila que cae de golpe** sobre el jugador desde arriba (más de un escalón): ¿empuja, golpea? Propuesta: no daña, solo entierra.
9. **Pendiente de arena** que el jugador sube hoy: no tiene que volverse "enterrado" (es el escalón de 4 celdas).
10. Jugador **de pie junto a una pared de arena** (más alta que el escalón): lo frena, como hoy; no lo entierra.
11. **Botón creado sobre arena:** se apoya en la superficie del material, no en el piso de abajo.
12. **Arena creada sobre un botón ya existente:** lo rodea y queda debajo de la superficie, pero sigue sólido y visible (no tapado); ¿se puede pulsar desde dentro de la arena?
13. **El soporte desaparece** (la arena de abajo se apaga o la apartan): el objeto creado ¿cae? ([Q-137](../07-audit/open-questions.md#q-137)).
14. **Objeto sobre agua:** ¿se hunde o flota? Propuesta: la madera flota, la piedra se hunde, por `hardness` o material.
15. **Dos objetos creados** apilados sobre arena.
16. **Naranjoso rodando** contra un montículo de arena: ¿lo frena, lo atraviesa, se estrella?
17. **Naranjoso cubierto** de arena o en el agua; el **Mímico** sobre arena o en el estanque.
18. **Materiales en el mismo cuerpo:** pies en arena, cuerpo en agua, cabeza en humo.
19. **Fuego bajo arena**: la arena sofoca las llamas de sus celdas; ¿qué pasa si un objeto arde enterrado?
20. **Reinicio de la sala al morir** ([D-151](../07-audit/decision-log.md#d-151)): todo vuelve, incluso un jugador enterrado (ya se resetea la grilla).
21. **Pausa del Hacker Mode:** nada de esto corre en pausa, y el jugador enterrado no puede cavar mientras edita.
22. **Salto en agua / en arena a la vez** (orilla): que no se rompa lo hecho en v0.12.1.
23. **Rendimiento:** medir el costo de muestrear la grilla por cada cuerpo vivo en cada cuadro, y el de la opción B (granos que se apartan) con la presión de [S1](../06-production/prototype-roadmap.md) (320×180 rinde ~850 FPS en release).
24. **Backup y guardado** ([recovery](recovery.md)): un jugador enterrado al restaurar.
25. **Código del jugador:** ¿puede un `div` con material crear arena sobre sí mismo? Hoy sí; por la Energy tiene costo ([Q-126](../07-audit/open-questions.md)). Revisar que no sea un modo de matarse trivial ni de escapar de un enemigo sin costo.

Se revisó contra [game-breaking-risks](../07-audit/game-breaking-risks.md): los casos 7 y 25 son los de riesgo (quedar atrapado sin salida y abuso de la creación de materiales).

## 6. Qué toca en el código

| Pieza | Cambio |
|---|---|
| `codex_world/contact.rs` | `sample` separa **suelo** (hasta el escalón, bajo los pies) de **enterrado** (arena alrededor, más arriba); hoy `lift` mezcla las dos |
| `codex_world/movement.rs` | un tercer medio, "enterrado", junto a caminar y nadar; cavar |
| `codex_world/sim_view.rs` | los objetos creados pasan a ser cuerpos de la grilla (`sync_solids`); consulta de superficie por columna |
| `codex_world/pour.rs` | no llenar celdas sólidas |
| `codex_world/enemies.rs` | Naranjoso lee el material (flotar, frenarse) en vez de ignorarlo |
| `codex_core` | contrato nuevo: consulta de altura de superficie ([Q-139](../07-audit/open-questions.md#q-139)) y quizá un componente de masa o densidad |
| `codex_hack/editor.rs` (de Horacio) | `element_position` usa esa consulta; los elementos creados reciben `Collider` y `Solid` |
| Tests | hay que reescribir los de arena del jugador (`walks_up_the_sand_slope…`, `a_wall_of_sand_taller…`, los de `contact`) porque cambian de significado |

Hay un efecto de borde: darles `Collider` y `Solid` a los creados cambia lo que hoy comprueba el test `the_player_does_not_stand_on_created_elements`. Si el jugador **sí** debe poder pararse sobre un botón o un `div` es otra decisión ([Q-138](../07-audit/open-questions.md#q-138)).

## 7. Plan por pasos propuesto

Cada paso con su PR, de menor a mayor riesgo, y cada uno medible.

| Paso | Qué | Cómo saber que anda |
|---|---|---|
| **B0** | Decidir Q-136 a Q-139 con Horacio; fijar la tabla de la sección 4 | las cuatro preguntas respondidas y registradas como `D-xxx` |
| **B1** (hecho) | Superficie por columna en `codex_core` + `element_position` la usa; los creados pasan a `Collider` y `Solid` (según Q-138) | un botón creado junto a la arena no queda tapado; un `div` con material no llena un objeto |
| **B2** | `contact::sample` separa suelo de enterrado, **sin** cambiar aún el movimiento | tests nuevos de medición para los casos 1, 3, 9 y 10 |
| **B3** | Medio "enterrado" y cavar (opción A, fantasma) | casos 1, 2, 5, 7 y 22 probados; siempre hay salida |
| **B4** | Naranjoso lee el material: flota, se frena, lo cubre la arena | casos 16 y 17; el estanque lo lleva y vuelve a su lugar |
| **B5** | Si el cavar fantasma no convence, opción B (granos que se apartan), midiendo el rendimiento | caso 23 |

Una prueba **en el juego** de cada paso, con el jugador y la arena a la vista, además de los tests.

## 8. Qué hace falta de ustedes

Ver las preguntas **Q-136 a Q-139** en [open-questions](../07-audit/open-questions.md). Q-136, Q-137 y Q-138 se resolvieron en D-156. Queda Q-139, y la gravedad la cambia: ver la sección 9.

## 9. Después de D-156: cómo se coloca un elemento nuevo ([Q-139](../07-audit/open-questions.md#q-139))

Con gravedad y soporte, el editor no necesita saber dónde está la superficie: puede crear el elemento delante del jugador y la física lo asienta sobre lo que haya debajo. Eso reduce el problema de "contrato de superficie" a "contrato de cuerpo". Opciones:

| Opción | Qué es | A favor | En contra |
|---|---|---|---|
| **A. La física asienta** | `codex_hack` crea el elemento un poco más arriba y con los componentes de cuerpo (`codex_core`); `codex_world` lo hace caer y apoyarse | sin consulta de superficie, un solo modelo, los casos de arena y agua salen solos | se ve caer un instante; si aparece dentro de arena hay que decidir si sale o la desplaza |
| **B. Consulta de superficie** | un contrato en `codex_core` con la altura por columna, que mantiene `codex_world` | exacta, sirve para una vista previa del lugar | duplica lo que ya hace la física y hay que mantenerla sincronizada |
| **C. Pedido y respuesta** | `codex_hack` pregunta con un mensaje y `codex_world` contesta | desacoplado | latencia de un cuadro y más piezas que probar |
| **D. Mouse** | el jugador elige dónde va el elemento | control preciso, sirve para derramar material | es una decisión de interfaz (hoy se crea delante del jugador, D-010 y la spec) y no reemplaza al apoyo físico |
| **E. Vínculo de apoyo** | cada objeto guarda sobre qué descansa y cae si eso desaparece | resuelve el caso 13 y el de arena que se aparta | hay que mantener el vínculo al mover o destruir lo de abajo |

**Decidido ([D-157](../07-audit/decision-log.md#d-157)):** A, y E solo si hace falta. D (mouse) queda como mejora de interfaz para más adelante. Con A, el paso B1 pasa a ser "los objetos creados reciben cuerpo, gravedad y soporte", y B se reduce a la parte del jugador.

## 10. Cómo quedó B1

`codex_world/src/objects.rs`, `codex_core::PhysicalBody` y el editor. Números provisorios.

- **Cuerpo físico:** los elementos creados reciben `Collider` y `PhysicalBody { density }`. El **botón** además es `Solid` (el jugador choca con él y puede pararse encima: pisable, [D-156](../07-audit/decision-log.md#d-156)); el **`div`** hueco no es `Solid` (no bloquea, [D-139](../07-audit/decision-log.md)), pero cae, flota y el material no entra en su caja. Densidades: botón 1,5 (se hunde), `div` 0,5 (flota).
- **Se crean un poco más arriba** (6 px) y la física los asienta ([D-157](../07-audit/decision-log.md#d-157)); no hay contrato de superficie.
- **Soporte, mirado cada cuadro:** un objeto descansa sobre el piso, otro objeto sólido o la cima de la arena; si eso desaparece, cae. No guarda un vínculo (opción E queda sin hacer).
- **Agua:** fuerza hacia arriba = `gravedad × fracción sumergida ÷ densidad`, con arrastre: con densidad menor que 1 flota con esa fracción sumergida y con mayor se hunde. La fracción se mide **afuera**, junto a sus costados, porque la grilla aparta el agua de la caja del objeto.
- **Arena:** el objeto se frena en la cima de la pila en vez de hundirse, y la arena no entra en su caja (`pour_cells` ya no llena celdas sólidas).
- **Costo medido** (`cargo test --release -p codex_world perf_ -- --ignored --nocapture`): 20 objetos cayendo sobre una pila de arena, **0,51 ms por cuadro** con toda la aplicación y la simulación, contra un presupuesto de 15,6 ms. Cumple lo propuesto. Hay que repetirlo en la PC de Horacio.
- **Todavía no:** no los empuja nada de costado ni ruedan; los objetos del mundo (caja, Mímico) siguen quietos; el jugador no sube sobre un botón con escalón; un `div` no apila sobre otro con soporte (no es sólido); y las densidades por material salen de una tabla fija por tipo, no de `hardness` ni del material.

