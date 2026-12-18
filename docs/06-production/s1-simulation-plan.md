# Plan de S1: simulación de materiales

> Estado: `PROPUESTA` · Frente A, Arturo ([D-107](../07-audit/decision-log.md)) · Alcance de la fila S1 del [roadmap](prototype-roadmap.md) · Criterio técnico de [engine-evaluation](../05-technical/engine-evaluation.md)

## Objetivo

Una sala con una grilla de celdas de **agua, fuego y humo** que convive con los objetos rígidos (piso, caja de madera, jugador), y medir cuánto aguanta. Es la prueba de que la simulación tipo Noita entra en Rust con Bevy ([D-038](../07-audit/decision-log.md)).

**Cómo saber que S1 terminó** (roadmap):
1. El agua impide que la madera arda; al secarse, puede arder.
2. El humo cambia la visibilidad.
3. Se registran FPS y resolución. Criterio de engine-evaluation: **≥ 60 FPS con 512×288 celdas activas** en la PC objetivo.

La PC objetivo no está definida en los docs. `PROPUESTA`: la de Arturo (GPU GeForce GTX 1660 Ti, según el registro de arranque de Bevy), anotando el modelo en el resultado.

## Decisiones abiertas

| Tema | Propuesta | Dónde se cierra |
|---|---|---|
| Resolución de la grilla frente al arte (320×180 nativos, ×3) | Probar **320×180** (una celda por píxel de arte, se ve coherente con los sprites) y **512×288** (el criterio de engine-evaluation) y comparar | [Q-16](../07-audit/open-questions.md), con una decisión al terminar S1 |
| Qué datos tiene una celda | Un byte de material y un byte de estado (vida del fuego, temperatura gruesa). Más datos solo si hace falta | Paso 1 |
| Cómo se acopla un objeto rígido con la grilla | El objeto marca celdas sólidas; las celdas vecinas le suman calor o humedad | Paso 3 |

## Pasos

Cada paso es una rama corta desde `dev` con su PR, como en S0. Primero el paso 1; el resto se ajusta con lo que se mida.

| Paso | Qué se construye | Cómo se sabe que está |
|---|---|---|
| **1 · Grilla y render** (hecho, ver Mediciones) | Crate nuevo `codex_sim` con la grilla (un vector plano) y reglas puras, sin Bevy, para poder probarlas y medirlas. En `codex_world`, una capa que dibuja la grilla en una sola textura con filtro `nearest` | Se ve una grilla con arena y agua puestas a mano; hay un contador de FPS y la resolución se cambia con una constante |
| **2 · Caer y fluir** (hecho; el agua se nivela en superficies parejas y el montículo de arena tiene ~34°) | Reglas de arena y agua: caer, apilar y desparramarse; el paso se detiene con `Simulation::Paused` | Tests de las reglas, resultado repetible con la misma semilla y el agua llena un hueco |
| **3 · Sólidos y jugador** (hecho; el jugador empuja el material, no lo frena ni flota: eso queda para después) | Las celdas respetan el piso, el pedestal, la caja y las paredes; el jugador y la caja no atraviesan el agua sin más | El agua se acumula contra la caja y el piso, y no los traspasa |
| **4 · Fuego, madera y humo** (hecho; la madera es un objeto rígido que arde, no celdas de madera) | Fuego que se propaga, calienta y consume lo combustible; la caja de madera arde a 300°; el agua apaga y moja; el fuego produce humo que sube | Criterio 1 de S1: con agua alrededor la caja no arde; seca, sí |
| **5 · Humo y visibilidad** (hecho; las constantes de opacidad se ajustan a ojo) | El humo oscurece la zona según su densidad, de forma parecida al velo del panel de luz | Criterio 2 de S1 |
| **6 · Medir** (hecho, ver Mediciones; falta decidir la Q-16) | Tabla de FPS por resolución y por cantidad de celdas activas, en `release`. Si no alcanza: regiones activas ([D-089](../07-audit/decision-log.md)), bloques que se saltan si están quietos, o varios hilos | Criterio 3 de S1 y una decisión sobre [Q-16](../07-audit/open-questions.md) |

## Mediciones

PC de Arturo: GeForce GTX 1660 Ti, Vulkan, Windows. Compilación `release`, sin límite de FPS, 10 s por corrida tras 120 cuadros de calentamiento. Se miden en el juego con `CODEX_GRID=ANCHOxALTO CODEX_BENCH=10 codex_game.exe` (la resolución por defecto es 320x180).

**Paso 1, solo dibujo** (grilla estática con arena y agua; en cada cuadro se convierte toda la grilla a píxeles y se sube la textura, que es el peor caso para el dibujo; todavía no hay reglas):

| Grilla | Celdas | FPS medios (4 corridas: 2 por resolución, alternadas) | Cuadro medio |
|---|---|---|---|
| 320×180 | 57 600 | 192 (1.ª, con el sistema frío) y 703 | 5,2 y 1,4 ms |
| 512×288 | 147 456 | 535 y 695 | 1,9 y 1,4 ms |

Lectura: dibujar la grilla no es el cuello de botella en ninguna de las dos resoluciones (el criterio es ≥ 60 FPS). Los números varían mucho entre corridas, así que sirven como orden de magnitud, no para comparar las dos resoluciones. **Lo que falta medir es el costo de las reglas** (pasos 2 a 5); esa es la medición que decide [Q-16](../07-audit/open-questions.md).

Sobre cuál elegir, además del rendimiento: 320×180 divide exacto las pantallas 16:9 más comunes (×4 en 1280×720, ×6 en 1920×1080, ×8 en 2560×1440, ×12 en 3840×2160), mientras que 512×288 no (1920 / 512 = 3,75). Eso favorece a 320×180 para la escala de ventana con factor entero.

### Paso 6, con las reglas completas

Mismo equipo (GTX 1660 Ti, Windows, `release`). Reglas de arena, agua, fuego y humo, neblina, sólidos y combustión activas.

**Solo la simulación** (`cargo run --release -p codex_sim --example bench`, un hilo, sin Bevy). El presupuesto de un paso a 64 por segundo es de 15,6 ms. "A píxeles" es lo que cuesta pasar la grilla a la textura, que se paga en cada paso donde algo cambia.

| Grilla | Escena | Celdas ocupadas | Paso | Peor paso | A píxeles | Del presupuesto |
|---|---|---|---|---|---|---|
| 320×180 | reposo | 21 218 | 0,20 ms | 0,41 ms | 0,23 ms | 2,7 % |
| 320×180 | lluvia | 24 806 | 0,17 ms | 0,46 ms | 0,25 ms | 2,7 % |
| 320×180 | incendio | 30 114 | 0,36 ms | 0,57 ms | 0,26 ms | 4,0 % |
| 512×288 | reposo | 54 428 | 0,46 ms | 0,83 ms | 0,58 ms | 6,6 % |
| 512×288 | lluvia | 63 637 | 0,40 ms | 0,84 ms | 0,61 ms | 6,5 % |
| 512×288 | incendio | 68 853 | 0,69 ms | 1,09 ms | 0,60 ms | 8,3 % |
| 960×540 | reposo | 191 240 | 1,57 ms | 3,01 ms | 2,14 ms | 23,7 % |
| 960×540 | lluvia | 223 640 | 1,46 ms | 2,43 ms | 2,13 ms | 23,0 % |
| 960×540 | incendio | 216 248 | 1,93 ms | 3,25 ms | 2,09 ms | 25,7 % |

Las celdas ocupadas incluyen las del piso sólido. La escena "lluvia" tiene un desagüe sobre el piso para que siempre haya material en movimiento.

**En el juego completo** (`CODEX_GRID=ANCHOxALTO CODEX_BENCH=10`, y `CODEX_STRESS=1` para la lluvia continua; dos corridas por caso, redibujando toda la grilla en cada cuadro, sin límite de FPS):

| Grilla | Escena | FPS medios | Cuadro medio | Peor cuadro |
|---|---|---|---|---|
| 320×180 | quieta | 833 y 853 | 1,2 ms | 4,1 ms |
| 320×180 | con lluvia | 855 y 852 | 1,2 ms | 2,6 ms |
| 512×288 | quieta | 678 y 664 | 1,5 ms | 3,7 ms |
| 512×288 | con lluvia | 613 y 625 | 1,6 ms | 5,5 ms |

**Lectura.** Las dos resoluciones cumplen con mucho margen el criterio de engine-evaluation (≥ 60 FPS con 512×288 celdas activas): la simulación, un hilo y sin optimizar, usa menos del 9 % del presupuesto de un paso a 512×288, y hasta 960×540 entra (menos del 26 %). No hace falta, por ahora, simular solo regiones activas ni usar varios hilos ([D-089](../07-audit/decision-log.md) queda como reserva).

**Límites de esta medición:** un solo equipo (el de Arturo); escenas sintéticas, no una sala jugada; todavía sin otros enemigos ni sistemas del juego; y la PC objetivo sigue sin definirse en los docs. Conviene repetirla en el equipo de Horacio y en uno más modesto.

**Decisión para la Q-16** ([D-136](../07-audit/decision-log.md), provisoria hasta repetir la medición en el equipo de Horacio): quedarse con **320×180** (una celda por píxel de arte, el mismo que usa el escenario): rinde de sobra, divide exacto las pantallas 16:9 comunes y simplifica la escala de ventana con factor entero. 512×288 también rinde, pero no divide 1920 y las celdas no coinciden con los píxeles del arte. Si se confirma, se registra como `D-xxx` y se marca la Q-16 como resuelta.

La **escala de la ventana** ya está arreglada: la escena se dibuja con el mayor factor entero del lienzo 320×180 que entre en la ventana, centrada y con barras negras, y `F11` alterna pantalla completa (antes: se arreglaba tras el paso 6) ([pendiente del roadmap](prototype-roadmap.md#pendiente-escala-de-la-ventana)), ya con la resolución definitiva.

## El jugador y el material (hecho como primera versión)

Antes (paso 3) el jugador **apartaba** el material al caminar, como si lo atravesara. Ahora el material no lo empuja y él lo pisa o lo atraviesa según lo que toque ([I-15](../07-audit/ideas.md)). Es una primera versión con números a ojo, para probar en el juego y ajustar.

- **Cómo:** el jugador ya no se marca como sólido en la grilla. [`contact.rs`](../../crates/codex_world/src/contact.rs) mide, desde su caja, cuánta arena hay en sus pies y qué fracción de su cuerpo está en agua; [`movement.rs`](../../crates/codex_world/src/movement.rs) usa esa medición. La grilla sigue siendo la fuente de verdad.
- **Arena = suelo:** si hay arena dentro de sus pies, se lo sube hasta apoyarlo encima. Sube escalones de hasta `STEP_UP_CELLS` (4 celdas, 12 px); una pared de arena más alta lo frena como una caja. Se busca arena hasta `LIFT_RANGE_CELLS` (8 celdas) sobre los pies: la arena que cae sobre su cabeza no lo levanta. Caminar sobre arena va al `SAND_WALK_FACTOR` (60 %) de la velocidad, y desde ella se puede saltar.
- **Agua:** con el cuerpo sumergido, el empuje anula `WATER_BUOYANCY` (90 %) de la gravedad y el agua frena (`WATER_DRAG`), así que **se hunde de a poco**; mantener salto **nada hacia arriba** (`SWIM_ACCEL`). Caminar dentro del agua es más lento (hasta `WATER_WALK_SLOW`, 50 %).
- **Lo que no hace todavía:** barra de aire y ahogo ([I-18](../07-audit/ideas.md)); quemarse ([I-19](../07-audit/ideas.md), depende del HP); el humo no lo afecta; la arena que cae sobre él lo atraviesa (no lo entierra ni lo lastima).
- **Cambio de la demo:** el jugador nace en x = −400 (antes −250) porque el montículo de arena de la demo está en −280…−120.
- **Revisión contra [game-breaking-risks](../07-audit/game-breaking-risks.md):** con el montículo de la demo se puede subir al pedestal desde la arena, así que si una sala de la slice lleva arena cerca de un salto clave hay que revisar la ruta. Una pared de arena alta frena el paso, pero el jugador puede quedar en un hueco si la arena lo rodea (hoy puede saltar; con barra de aire habrá que pensar la salida).
- **Verificado:** tests de la consulta de contacto, de la física en agua y de integración (subir el montículo, no apartar la arena, pared alta, caer al agua); en el juego se vio subir el montículo y quedar parado sobre él. El agua no se miró todavía a ojo.

## Cuidados

- **Rendimiento:** no se usa una entidad de Bevy por celda. La grilla es un arreglo plano y se actualiza en un solo sistema; la textura se sube una vez por cuadro.
- **Determinismo:** reglas locales sin azar escondido; el azar sale de una semilla guardada ([principios de simulación](../03-systems/simulation-and-materials.md#principios-de-simulación-y-rendimiento)).
- **Estado lógico y visual separados:** la textura es solo el dibujo; la fuente de verdad es la grilla.
- **Reacciones en cadena:** tope por segundo y borde de sala ([D-087](../07-audit/decision-log.md)); se tiene en cuenta desde el paso 4.
- **Alcance:** nada de ácido, arena de uso jugable, electricidad ni datos. Quedan fuera de la slice ([D-093](../07-audit/decision-log.md), [D-128](../07-audit/decision-log.md)).

## Contrato con el frente de código

S1 no toca el contrato de S3. Si más adelante el Scanner debe poder leer una celda o la temperatura de un objeto, se acuerda con Horacio antes de cambiar `codex_core`, como con el panel de luz.
