# Simulación de materiales (S1)

> Estado: S1 hecho; los números son provisorios y viven en constantes del código (`PROPUESTA`) · Frente A, Arturo ([D-107](../07-audit/decision-log.md)) · Fila S1 del [roadmap](prototype-roadmap.md) · Fase 1 del [team-plan](team-plan.md#fases)

## Objetivo

Una sala con una grilla de celdas de **arena, agua, fuego y humo** que convive con los objetos rígidos (piso, caja de madera, jugador). Es la prueba de que la simulación tipo Noita entra en Rust con Bevy ([D-038](../07-audit/decision-log.md)).

**Criterio de S1** (roadmap):
1. El agua impide que la madera arda; al secarse, puede arder.
2. El humo cambia la visibilidad.
3. Se registran FPS y resolución, con ≥ 60 FPS en la PC objetivo.

## Pasos

| Paso | Qué es | Estado |
|---|---|---|
| **1 · Grilla y render** | Crate `codex_sim` con la grilla y reglas puras, sin Bevy; en `codex_world`, una capa que dibuja la grilla en una sola textura con filtro `nearest` | Hecho |
| **2 · Caer y fluir** | Arena y agua caen, se apilan y se desparraman; el paso se detiene con `Simulation::Paused` | Hecho |
| **3 · Sólidos** | Las celdas respetan el piso, el pedestal, la caja y las paredes | Hecho |
| **4 · Fuego, madera y humo** | Fuego que se propaga, calienta y consume lo combustible; el agua apaga y moja; el fuego produce humo que sube | Hecho |
| **5 · Humo y visibilidad** | El humo oscurece la zona según su densidad | Hecho |
| **6 · Medir** | FPS por resolución y por cantidad de celdas, en `release` | Hecho |

## La grilla

- **Datos:** la grilla es un arreglo plano. Cada celda guarda su material y, si es fuego o humo, la vida que le queda. Las celdas ocupadas por cuerpos (jugador, caja, objetos) se marcan aparte para que el material las respete.
- **Arena:** cae y se apila en un montículo de unos 34°.
- **Agua:** cae, se desparrama y se nivela en superficies parejas.
- **Fuego y madera:** la madera es un objeto rígido que arde, no celdas de madera. La caja de madera arde a 300°; con agua alrededor no arde, y seca sí.
- **Humo:** sube y oscurece la zona según su densidad, de forma parecida al velo del panel de luz. Las constantes de opacidad se ajustan a ojo.
- **Pausa:** el paso se detiene con `Simulation::Paused` (Hacker Mode abierto).

## Resolución y escala

- La grilla mide **320×180**, una celda por píxel de arte, igual que el lienzo ([D-136](../07-audit/decision-log.md#d-136)).
- 320×180 divide exacto las pantallas 16:9 comunes: ×4 en 1280×720, ×6 en 1920×1080, ×8 en 2560×1440 y ×12 en 3840×2160.
- La escena se dibuja con el mayor factor entero que entre en la ventana, centrada y con barras negras. `F11` alterna pantalla completa.
- Para medir otra resolución: `CODEX_GRID=ANCHOxALTO`.

## Rendimiento

Medido en el equipo de Arturo: GeForce GTX 1660 Ti, Vulkan, Windows, compilación `release`. `PROPUESTA`: esa es la PC objetivo. Falta repetir la medición en el equipo de Horacio ([Q-142](../07-audit/open-questions.md#q-142)). En `debug` la simulación es unas 30 veces más lenta ([K-03](known-issues.md#k-03--los-fps-caen-con-mucha-arena-o-agua)).

**Solo la simulación** (`cargo run --release -p codex_sim --example bench`, un hilo, sin Bevy). El presupuesto de un paso a 64 por segundo es de 15,6 ms. "A píxeles" es lo que cuesta pasar la grilla a la textura, que se paga en cada paso donde algo cambia. Las celdas ocupadas incluyen las del piso sólido; la escena "lluvia" tiene un desagüe para que siempre haya material en movimiento.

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

**En el juego completo** (`CODEX_GRID=ANCHOxALTO CODEX_BENCH=10`, y `CODEX_STRESS=1` para la lluvia continua; 10 s por corrida tras 120 cuadros de calentamiento, dos corridas por caso, redibujando toda la grilla en cada cuadro, sin límite de FPS):

| Grilla | Escena | FPS medios | Cuadro medio | Peor cuadro |
|---|---|---|---|---|
| 320×180 | quieta | 833 y 853 | 1,2 ms | 4,1 ms |
| 320×180 | con lluvia | 855 y 852 | 1,2 ms | 2,6 ms |
| 512×288 | quieta | 678 y 664 | 1,5 ms | 3,7 ms |
| 512×288 | con lluvia | 613 y 625 | 1,6 ms | 5,5 ms |

La simulación, en un hilo y sin optimizar, usa menos del 9 % del presupuesto a 512×288 y menos del 26 % a 960×540. Las regiones activas y los varios hilos ([D-089](../07-audit/decision-log.md)) quedan como reserva. Son escenas sintéticas, no una sala jugada.

## El jugador y el material

El material no empuja al jugador; él lo pisa o lo atraviesa según lo que toque ([I-15](../07-audit/ideas.md)). La grilla es la fuente de verdad: el jugador no se marca como sólido en ella. [`contact.rs`](../../crates/codex_world/src/contact.rs) mide, desde su caja, cuánta arena hay en sus pies y qué fracción de su cuerpo está en agua, y [`movement.rs`](../../crates/codex_world/src/movement.rs) usa esa medición. Números a ojo, para ajustar jugando.

- **Arena = suelo:** si hay arena dentro de sus pies, se lo sube hasta apoyarlo encima. Sube escalones de hasta `STEP_UP_CELLS` (4 celdas, 12 px); una pared de arena más alta lo frena como una caja. Se busca arena hasta `LIFT_RANGE_CELLS` (8 celdas) sobre los pies. Caminar sobre arena va al `SAND_WALK_FACTOR` (60 %) de la velocidad, y desde ella se puede saltar.
- **Agua:** con el cuerpo sumergido, el empuje anula `WATER_BUOYANCY` (90 %) de la gravedad y el agua frena (`WATER_DRAG`), así que **se hunde de a poco**; mantener salto **nada hacia arriba** (`SWIM_ACCEL`). Caminar dentro del agua es más lento (hasta `WATER_WALK_SLOW`, 50 %).
- **Fuego y asfixia:** el jugador se quema y se queda sin aire según el [plan de vida](health-plan.md#fuego).
- **Inicio:** el jugador nace en x = −400, a la izquierda del montículo de arena de la sala (−280…−120).
- **Lo que falta:**
  - Que el humo lo afecte.
  - Que la arena o el agua que caen sobre él no lo levanten: hoy el contacto lo sube y queda montado encima de lo que cae. Se quiere que se mantenga abajo y la arena lo entierre de a poco ([I-39](../07-audit/ideas.md)).
  - Que se quede quieto sobre la arena: hoy vibra ([K-01](known-issues.md#k-01--el-personaje-vibra-sobre-la-arena)).
  - Que el agua frene y haga flotar como agua de verdad ([K-05](known-issues.md#k-05--el-agua-no-se-comporta-como-agua-con-los-cuerpos)).
  - El plan para todo eso está en [cuerpos y materiales](../03-systems/body-material-interaction.md).

## Riesgos

Revisados contra [game-breaking-risks](../07-audit/game-breaking-risks.md):
- Con el montículo de la sala se puede subir al pedestal desde la arena: si una sala de la slice lleva arena cerca de un salto clave, hay que revisar la ruta.
- Una pared de arena alta frena el paso, y el jugador puede quedar en un hueco si la arena lo rodea. Hoy puede saltar; con la barra de aire hay que asegurar la salida.

## Cuidados

- **Rendimiento:** no se usa una entidad de Bevy por celda. La grilla es un arreglo plano y se actualiza en un solo sistema; la textura se sube una vez por cuadro.
- **Determinismo:** reglas locales sin azar escondido; el azar sale de una semilla guardada ([principios de simulación](../03-systems/simulation-and-materials.md#principios-de-simulación-y-rendimiento)).
- **Estado lógico y visual separados:** la textura es solo el dibujo; la fuente de verdad es la grilla.
- **Reacciones en cadena:** tope por segundo y borde de sala ([D-087](../07-audit/decision-log.md)).
- **Alcance:** nada de ácido, arena de uso jugable, electricidad ni datos. Quedan fuera de la slice ([D-093](../07-audit/decision-log.md), [D-128](../07-audit/decision-log.md)).

## Contrato con el frente de código

S1 no toca el contrato de S3. Si el Scanner debe poder leer una celda o la temperatura de un objeto, se acuerda con Horacio antes de cambiar `codex_core`, como con el panel de luz.
