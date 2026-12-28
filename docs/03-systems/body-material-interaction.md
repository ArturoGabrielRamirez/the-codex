# Cuerpos y materiales: un solo modelo ([I-35](../07-audit/ideas.md#i-35))

> **Estado:** [D-156](../07-audit/decision-log.md#d-156) y [D-157](../07-audit/decision-log.md#d-157) son firmes; los pasos B0 a B3 están hechos, B4 está parcial y B5 es `PROPUESTA`. Responde a la idea [I-35](../07-audit/ideas.md#i-35): que todo cuerpo (jugador, enemigos, botones, objetos) interactúe con todo material de la grilla. Los números son provisorios y viven en constantes del código.

> Donde este documento dice **arena**, vale también la **ceniza apoyada** ([D-202](../07-audit/decision-log.md#d-202)), salvo para apagar el fuego.

## 1. Cómo es hoy

| Cuerpo | Para la grilla | Arena | Agua | Fuego | Humo |
|---|---|---|---|---|---|
| **Jugador** | no es sólido: no aparta el material | la **arena que toca el cuerpo lo levanta**, como un escalón (hasta 4 celdas se sube caminando); una pared más alta lo frena; con arena bajo los pies se apoya | flota y nada (flotación 0,9, arrastre, brazada); la cabeza bajo el agua gasta aire | lo prende y lo quema ([burning](../../crates/codex_world/src/burning.rs)); la arena que lo cubre lo apaga | solo tapa la vista de Naranjoso |
| **Objetos de la sala** (caja, pedestal, piso, paredes) | **sólidos**: cada tick la grilla los marca como pared y el material que tenían adentro se desplaza | se apila alrededor y encima | igual | la caja de madera arde (`Burnable`) | — |
| **Mímico** | sólido, como la caja | igual que la caja | igual | no arde | — |
| **Naranjoso** | **ni sólido ni lo mueve nada**: tiene su propia caja (`Body`), camina por el material sin apartarlo y sin frenarse | lo atraviesa | lo atraviesa (no flota) | no lo afecta | tapa su vista |
| **Botón creado** | sólido, con cuerpo físico (densidad 1,5) | cae y se frena en la cima de la pila; la arena no entra en su caja | se hunde | no arde | — |
| **`div` creado** | no es sólido ([D-139](../07-audit/decision-log.md#d-139)), con cuerpo físico (densidad 0,5) | cae y se frena en la cima de la pila; la arena no entra en su caja | flota | no arde | — |
| **Material derramado** (`div` con material) | llena solo celdas vacías y no sólidas de su caja | — | — | — | — |

Consecuencias:

1. **Arena sobre el jugador:** las celdas de arena que aparecen dentro del cuerpo hacen que `contact::sample` mida `lift`, así que el jugador **sube sobre ella** ([I-39](../07-audit/ideas.md#i-39)). Es lo que I-35 quiere cambiar.
2. **Naranjoso** ignora todo material: el agua del estanque y la arena le dan igual.
3. **La asfixia usa el modelo nuevo a medias:** `head_covered` cuenta arena y agua sobre la cabeza, pero la arena de ahí nunca se queda, porque el jugador sube sobre ella.

## 2. Qué se pide

- Todos los cuerpos interactúan con todos los materiales; ninguno es un caso aparte.
- Un botón creado **no se hunde** en la arena.
- Arena creada **encima** del jugador **no lo eleva**: se comporta como arena y lo **entierra**.
- El jugador sale **cavando** o con **saltos cortos** hasta salir del todo.

## 3. Modelo

Tres clases de cuerpo, con una regla cada una.

### 3.1 Estáticos (piso, pedestal, paredes)
Sólidos de la grilla. El material no entra y se apila alrededor y encima.

### 3.2 Objetos (caja, cofre, Mímico, botones y `div` creados)

Los objetos creados tienen cuerpo físico ([D-156](../07-audit/decision-log.md#d-156)): gravedad, soporte, peso y flotabilidad. Código: `codex_world/src/objects.rs`, `codex_core::PhysicalBody` y el editor.

- **Cuerpo:** los elementos creados reciben `Collider` y `PhysicalBody { density }`. El **botón** además es `Solid`: el jugador choca con él y puede pararse encima. El **`div`** hueco no es `Solid` (no bloquea, [D-139](../07-audit/decision-log.md#d-139)), pero cae, flota y el material no entra en su caja. Densidades: botón 1,5 (se hunde), `div` 0,5 (flota).
- **Colocación:** el editor crea el elemento delante del jugador, 6 px más arriba, y la física lo asienta sobre lo que haya debajo ([D-157](../07-audit/decision-log.md#d-157)). No hay contrato de superficie.
- **Nacer dentro de la arena:** si un objeto se crea con la caja dentro de la arena (por ejemplo delante de quien está parado en una pendiente), sube hasta quedar sobre la superficie antes de que la simulación le abra un hueco (`emerge` en `objects.rs`, con prueba en pendiente). Sin esto quedaba enterrado a medias.
- **Soporte, mirado cada cuadro:** un objeto descansa sobre el piso, otro objeto sólido o la cima de la arena; si eso desaparece, cae.
- **Agua:** fuerza hacia arriba = `gravedad × fracción sumergida ÷ densidad`, con arrastre. Con densidad menor que 1 flota con esa fracción sumergida y con mayor se hunde. La fracción se mide **afuera**, junto a sus costados, porque la grilla aparta el agua de la caja del objeto.
- **Arena:** el objeto se frena en la cima de la pila en vez de hundirse, y la arena no entra en su caja (`pour_cells` no llena celdas sólidas).
- **Costo:** 20 objetos cayendo sobre una pila de arena cuestan **0,51 ms por cuadro** con toda la aplicación y la simulación, contra un presupuesto de 15,6 ms (`cargo test --release -p codex_world perf_ -- --ignored --nocapture`). Falta repetirlo en el equipo de Horacio.

**Lo que falta:**
- Que algo los empuje de costado, que rueden, se deslicen o se inclinen ([K-04](../06-production/known-issues.md#k-04)).
- Cuerpo físico para los objetos de la sala (caja, Mímico), que hoy están quietos.
- Que el jugador suba a un botón como a un escalón.
- Que un `div` se apile sobre otro con soporte (no es sólido).
- Densidades por material o por `hardness`, en vez de una tabla fija por tipo.
- Un vínculo de apoyo (cada objeto guarda sobre qué descansa), solo si el soporte mirado cada cuadro no alcanza.
- Elegir con el mouse dónde va el elemento, como mejora de interfaz ([I-36](../07-audit/ideas.md#i-36)).

### 3.3 Cuerpos vivos (jugador, enemigos)

`PROPUESTA`. Ocupan celdas pero **no las apartan**. Lo que cambia es **cómo se mide el material que los toca**: hoy cualquier arena en el cuerpo lo levanta; en el modelo nuevo se distingue:

| Dónde está la arena | Qué es | Efecto |
|---|---|---|
| **Bajo los pies** y a lo sumo hasta el escalón (4 celdas) | suelo | se camina encima, como hoy |
| **Alrededor del cuerpo, más arriba del escalón** | **enterrado** | no lo eleva; frena, y se sale cavando |
| **Sobre la cabeza** | enterrado con la cabeza tapada | gasta aire ([D-152](../07-audit/decision-log.md#d-152)) |

**Decidido en [D-167](../07-audit/decision-log.md#d-167):** la arena que cae atraviesa el cuerpo y se acumula; parado sobre arena el jugador se hunde de a poco hasta los pies y al caminar se siente pesado y se libera; la boca (`MOUTH_HEIGHT`) define el aire; cavar siempre avanza. Y en [D-168](../07-audit/decision-log.md#d-168): suelo hasta 2 celdas de profundidad, pesado de 2 a 4 y enterrado de más de 4 (promedio de las columnas del cuerpo); la caja del jugador mide 87 px y el pelo no cuenta para el daño; los medios se mezclan por fracción del cuerpo y el aire solo en la boca.

**Enterrado = medio viscoso.** Mientras la arena cubre el cuerpo por encima del escalón, se mueve como en un líquido espeso (reusa el modelo del agua con otros números): mucho arrastre, sin flotación, caminar casi imposible, y **salir cavando** = mantener salto o dirección da brazadas cortas hacia donde se apunta, que avanzan unas celdas por vez. Sale cuando deja de haber arena por encima del escalón. El número exacto (arrastre, brazada) se afina jugando.

**Cómo se cava** ([D-156](../07-audit/decision-log.md#d-156)): se empieza con el cuerpo que **atraviesa** los granos sin moverlos, como hoy el agua: es barato, y el jugador queda "dentro" de la arena. Después los **granos se apartan**: cavar intercambia granos entre el cuerpo y su entorno, más fiel a [D-004](../07-audit/decision-log.md#d-004), conservando la cantidad de arena y midiendo lo que cuesta.

**Naranjoso** es un cuerpo vivo con rasgos propios: **flota** en el agua (es su salida de la slice: la corriente se lo lleva y vuelve a su patrulla), la arena lo frena igual que al jugador si lo cubre, y rodar sobre arena suelta le quita velocidad.

## 4. Tabla de decisiones: cuerpo × material

`—` = existe como se pide; `NUEVO` = falta.

| Cuerpo \ Material | Arena | Agua | Fuego | Humo |
|---|---|---|---|---|
| **Estático** | — (la apila) | — | no arde | — |
| **Objeto sólido** | — (la apila) | — | arde si es de madera | — |
| **Objeto creado** | — (cae, se frena en la cima, la arena no entra) | — (flota o se hunde según su densidad) | arde según su material | — |
| **Jugador** | **NUEVO:** suelo si está bajo los pies; enterrado si lo cubre (viscoso, cavar, asfixia) | — (flota, nada, aire) | — (prende, quema) | NUEVO: opcional, tapa el aire con el tiempo ([I-18](../07-audit/ideas.md#i-18)) |
| **Naranjoso** | NUEVO: lo frena y lo entierra | NUEVO: flota y lo lleva la corriente | NUEVO: se asusta o se quema | — (le tapa la vista) |
| **Mímico** | como objeto sólido | igual | igual | — |

## 5. Casos borde a resolver (lista de pruebas)

1. Se crea arena sobre el jugador **parado** en el piso: lo entierra hasta donde cubra.
2. Se crea arena sobre el jugador **saltando**: cae con el cuerpo, se apila sobre él al aterrizar o lo cubre en el aire.
3. Arena creada **solo a la altura de la cabeza**, con el cuerpo libre debajo (un grano en columna): ¿tapa el aire sin enterrar?
4. Jugador **en el agua** y se crea arena encima: mezcla de medios (agua + arena); ¿cuál manda? Propuesta: el más denso del que cubre más cuerpo.
5. Arena creada sobre el jugador **ya quemándose**: apaga (30 %) y entierra.
6. Jugador enterrado **pulsa `E`** o abre el Hacker Mode: ¿puede? Propuesta: el Hacker Mode siempre (pausa el mundo, [D-151](../07-audit/decision-log.md#d-151)); `E` sí.
7. Jugador enterrado **sin poder salir** (cavar no avanza, aire 0): termina muriendo; hay que **garantizar** que haya salida o que la muerte sea legible ([D-152](../07-audit/decision-log.md#d-152)).
8. **Pila que cae de golpe** sobre el jugador desde arriba (más de un escalón): ¿empuja, golpea? Propuesta: no daña, solo entierra.
9. **Pendiente de arena** que el jugador sube: no tiene que volverse "enterrado" (es el escalón de 4 celdas).
10. Jugador **de pie junto a una pared de arena** (más alta que el escalón): lo frena; no lo entierra.
11. **Botón creado sobre arena:** la física lo asienta en la cima de la pila, no en el piso de abajo.
12. **Arena creada sobre un botón ya existente:** lo rodea y queda debajo de la superficie, pero sigue sólido y visible; ¿se puede pulsar desde dentro de la arena?
13. **El soporte desaparece** (la arena de abajo se aparta): el objeto creado cae.
14. **Objeto sobre agua:** flota o se hunde según su densidad (botón 1,5, `div` 0,5).
15. **Dos objetos creados** apilados sobre arena.
16. **Naranjoso rodando** contra un montículo de arena: ¿lo frena, lo atraviesa, se estrella?
17. **Naranjoso cubierto** de arena o en el agua; el **Mímico** sobre arena o en el estanque.
18. **Materiales en el mismo cuerpo:** pies en arena, cuerpo en agua, cabeza en humo.
19. **Fuego bajo arena**: la arena sofoca las llamas de sus celdas; ¿qué pasa si un objeto arde enterrado?
20. **Reinicio de la sala al morir** ([D-151](../07-audit/decision-log.md#d-151)): todo vuelve, incluso un jugador enterrado (la grilla se reinicia).
21. **Pausa del Hacker Mode:** nada de esto corre en pausa, y el jugador enterrado no puede cavar mientras edita.
22. **Salto en agua y en arena a la vez** (orilla): que no se rompa salir nadando del agua.
23. **Rendimiento:** medir el costo de muestrear la grilla por cada cuerpo vivo en cada cuadro, y el de apartar granos, con la [simulación](../06-production/s1-simulation-plan.md#rendimiento) como referencia.
24. **Backup y guardado** ([recovery](recovery.md)): un jugador enterrado al restaurar.
25. **Código del jugador:** un `div` con material puede crear arena sobre el jugador; por la Energy tiene costo ([Q-126](../07-audit/open-questions.md#q-126)). Revisar que no sea un modo de matarse trivial ni de escapar de un enemigo sin costo.

Revisado contra [game-breaking-risks](../07-audit/game-breaking-risks.md): los casos 7 y 25 son los de riesgo (quedar atrapado sin salida y abuso de la creación de materiales).

## 6. Qué toca en el código

| Pieza | Cambio |
|---|---|
| `codex_world/contact.rs` | `sample` separa **suelo** (hasta el escalón, bajo los pies) de **enterrado** (arena alrededor, más arriba); hoy `lift` mezcla las dos |
| `codex_world/movement.rs` | un tercer medio, "enterrado", junto a caminar y nadar; cavar |
| `codex_world/enemies.rs` | Naranjoso lee el material (flotar, frenarse) en vez de ignorarlo |
| Tests | hay que reescribir los de arena del jugador (`walks_up_the_sand_slope…`, `a_wall_of_sand_taller…`, los de `contact`) porque cambian de significado |

## 7. Plan por pasos propuesto

Las decisiones que faltan para B2 y B3 están en el [plan de preguntas](../07-audit/open-questions.md#plan-de-preguntas-de-b2--2026-12-19) (Q-149 a Q-158).
Cada paso con su PR, de menor a mayor riesgo, y cada uno medible. Una prueba **en el juego** de cada paso, con el jugador y la arena a la vista, además de los tests.

| Paso | Qué | Cómo saber que anda | Estado |
|---|---|---|---|
| **B0** | Decidir Q-136 a Q-139 | las cuatro preguntas respondidas ([D-156](../07-audit/decision-log.md#d-156), [D-157](../07-audit/decision-log.md#d-157)) | Hecho |
| **B1** | Los objetos creados tienen cuerpo, gravedad y soporte | un botón creado junto a la arena no queda tapado; un `div` con material no llena un objeto | Hecho |
| **B2** | `contact::sample` separa suelo de enterrado, **sin** cambiar aún el movimiento | tests nuevos de medición para los casos 1, 3, 9 y 10; arregla K-01 y K-02 | Hecho |
| **B3** | Medio "enterrado" y cavar atravesando | casos 1, 2, 5, 7 y 22 probados; siempre hay salida; va con [K-05](../06-production/known-issues.md#k-05) | Hecho, con la mezcla de agua y arena (caso 22) sin probar a mano |
| **B4** | Naranjoso lee el material: flota, se frena, lo cubre la arena | casos 16 y 17; el estanque lo lleva y vuelve a su lugar; decisiones en el [plan de preguntas de los enemigos](../07-audit/open-questions.md#plan-de-preguntas-de-los-enemigos-b4--2026-12-19) (Q-167 a Q-174) | Parcial: Naranjoso usa el mismo paso de física que el jugador (cae, flota en el agua, pisa la arena y sale cavando, se frena contra cajas y paredes de arena, no choca con el Mímico) y tiene idle con vida. Respira: con la cabeza bajo el agua o enterrada se queda sin aire (6 s, `PROPUESTA`) y pierde vida de a poco como el jugador ([D-177](../07-audit/decision-log.md#d-177)). Falta: que enterrada «se sacuda» con animación, entierro al rodar contra la arena, el Mímico leyendo el material, el estanque que la lleva y vuelve a su lugar probado a mano |
| **B5** | Cavar moviendo granos, midiendo el rendimiento | caso 23 | Pendiente |

## Medio enterrado: lo implementado en B3

Números provisorios, todos constantes de `movement.rs`:

| Zona | Cómo se mueve | Constantes |
|---|---|---|
| Superficie (0 a 2 celdas) | Se apoya en la cima exacta; quieto se hunde hasta `SINK_MAX` (5 px) a `SINK_SPEED`; al caminar se libera a `FREE_SPEED` | `SINK_MAX`, `SINK_SPEED`, `FREE_SPEED`, `SAND_WALK_FACTOR` (0,6 sobre arena, ya existía) |
| Pesado (2 a 4) | La arena que cae no lo sube; caminando sube hasta la cima a `HEAVY_RISE_SPEED`; camina a `HEAVY_WALK_FACTOR` (0,4) | `HEAVY_*` |
| Enterrado (más de 4) | Medio espeso: la arena anula toda la gravedad (`SAND_BUOYANCY` = 1: enterrado no se hunde, se queda donde está) y frena `SAND_DRAG`; camina a `BURIED_WALK_FACTOR` (0,2); tocar salto es un salto corto (`DIG_HOP_SPEED`), mantener es la brazada (`DIG_ACCEL`); no lo frena una pared de arena | `SAND_*`, `DIG_*`, `BURIED_WALK_FACTOR` |

- **La profundidad cuenta solo la arena continua desde los pies hacia arriba** (promedio de las columnas): granos sueltos que caen sobre el cuerpo sin rodearlo no lo entierran.
- **Caer sobre la arena no entierra:** viene cayendo, aterriza sobre la cima aunque haya entrado varias celdas. Solo la arena que cae *encima* de un cuerpo apoyado lo entierra ([I-39](../07-audit/ideas.md#i-39)).
- **Apoyado y quieto no lo sube la arena que llega.** Si desaparece la de abajo, cae.
- **El aire** ya lo mide la banda de la nariz (B2); con arena o agua encima gasta aire al mismo ritmo.
- **Diferencia con [D-168](../07-audit/decision-log.md#d-168):** la decisión decía «pesado ~65 % de la velocidad», pero caminar sobre arena en superficie ya andaba al 60 % (de antes), así que pesado quedó en 40 % para que siga siendo más lento que la superficie. A confirmar jugando.
- **Pruebas** (`codex_game`): hundirse quieto y quedarse, no ser lanzado por la arena que cae, y salir de pilas de 8, 20 y 40 celdas antes de que se acabe el aire.
