# Arquitectura de la IA de los enemigos (informe de Q-168)

> **Estado:** informe de investigación. **Firme desde [D-179](../07-audit/decision-log.md#d-179):** capacidades como componentes, el contrato `Intent` y el Esqueleto como segunda especie. **Sigue abierta** [Q-177](../07-audit/open-questions.md#q-177) (cerebro propio o librería); lo demás es `PROPUESTA`. Responde a [Q-168](../07-audit/open-questions.md#q-168) (¿cómo se arman los enemigos para reusar piezas?) y a la idea [I-41](../07-audit/ideas.md#i-41). Fecha: 2026-12-20.
>
> **Resumen:** seguir la opción **B** de Q-168 (capacidades como componentes que cada especie combina u omite), con un **contrato único entre el cerebro y el cuerpo** (`Intent`), **sin sumar todavía una librería de IA** y con una **migración por pasos que no cambia el comportamiento** (los tests de hoy son la red de seguridad).

## 1. Dónde estamos

Hechos del código en `dev` (v0.21.2), no opiniones:

| Pieza | Hoy | ¿Reusable por otra especie? |
|---|---|---|
| Física y material | `step_in_world` en `movement.rs` ([D-175](../07-audit/decision-log.md#d-175)); la usan el jugador y Naranjoso | **Sí**, ya está compartida |
| Sprite y animación | `load_naranjoso_sheets`, `dress_naranjoso` y `show_enemies` (elige el cuadro según `Mood`, velocidad y suelo) | No: escrito para Naranjoso |
| Vista | `sees`, `smoke_on_the_way`, `segment_hits`: funciones sueltas (cono, alcance, sólidos y humo) | **Sí**, pero se llaman desde `naranjoso_ai` |
| Decisión + movimiento + ataque | `naranjoso_ai`: un solo sistema de unas 230 líneas con el `Mood` de Naranjoso (`Idle`, `Return`, `Alert`, `Chase`, `Bite`, `Telegraph`, `Roll`, `Lost`), la memoria (`last_seen`, `home`), el idle con vida, los saltos y la rendición ante obstáculos ([D-178](../07-audit/decision-log.md#d-178)) | **No**: todo mezclado |
| Mímico | `mimic_bite`: otro sistema suelto, sin movimiento | No |

Lo que hoy está **mezclado** en `naranjoso_ai` y es genérico: percibir (ver y notar a quien está cerca), recordar (dónde lo vio, su puesto), **ejecutar** un movimiento (caminar con el factor de la arena, saltar si lo frena algo, rendirse tras tres saltos), y elegir el cuadro de dibujo. Lo que es **propio de Naranjoso**: el grafo de estados (aviso, patada, rodada) y sus números.

## 2. Qué van a pedir las demás especies

Del [bestiario](../01-narrative/bestiary.md) (columna «Comportamiento»), qué capacidad pide cada una. Es lo que decide qué piezas conviene separar:

| Especie | Ve | Oye / nota | Se mueve | Ataca | Particular |
|---|---|---|---|---|---|
| Naranjoso | cono | cerca (100 px) | camina, salta, rueda | patada | idle con vida; se rinde |
| Mímico | no | no | **no camina** | mordida al abrirlo | varias formas ([D-154](../07-audit/decision-log.md#d-154)) |
| Zombie | sí | probable | camina | infecta | se levanta de nuevo |
| Esqueleto | sí | — | camina | lanza un hueso (no lastima al tocarlo) | se desarma y se rearma |
| Fantasma | — | — | **atraviesa** | daña por contacto | invisible (`visibility: hidden`) |
| Momia | sí | — | camina lento | — | capas (`div` anidados) |
| Gólem | sí | — | camina | empuja | se activa/desactiva con una cadena |
| Vampiro | cerca | — | — | **drena** Energy o Memory | cerca, no ataca |
| Enjambre | — | — | **cientos** | picar | nace de un bucle |
| Medusa | línea de visión | — | — | **congela** al mirar | efecto, no daño |
| Kraken | — | — | sale del agua con retraso | tentáculos | temporizadores |

Capacidades que **se repiten**: *percibir* (cono de visión, cercanía, oído), *moverse* (caminar, saltar, trepar, rodar, atravesar, quedarse quieto), *atacar* (contacto, a distancia, drenar, infectar, congelar), *cuerpo* (cómo reacciona al material: flotar, asfixiarse, arder, sus debilidades, [D-175](../07-audit/decision-log.md#d-175)) y *memoria* (último lugar visto, puesto). Lo que **no** se repite, y por eso no conviene forzar en una pieza común, es el **cerebro**: qué hace cada especie con eso.

## 3. Opciones

### A. Un sistema por especie, compartiendo solo funciones
Es lo que hay hoy, con algo de limpieza. **Pros:** cero trabajo ahora, cada especie es legible de una vez. **Contras:** cada enemigo nuevo copia los saltos, la rendición, el idle y la elección de cuadros; arreglar un bug (como el de los saltos infinitos) hay que arreglarlo N veces. No cumple lo que pidió Arturo: mejorar una capacidad y que todas la aprovechen.

### B. Capacidades como componentes + un cerebro por especie *(recomendada)*
Las piezas genéricas pasan a **componentes de datos** y **sistemas compartidos**; cada especie declara cuáles tiene y trae su propio cerebro (una máquina de estados chica). Encaja con el ECS de Bevy y con lo ya decidido: «una capacidad puede sustituir a otra» y «cada especie puede omitir las que no tiene» ([D-175](../07-audit/decision-log.md#d-175), [I-41](../07-audit/ideas.md#i-41)). **Contras:** hay que fijar bien el contrato entre piezas, o se vuelve un sistema genérico antes de tiempo.

### C. Dirigida por datos (un archivo describe cada especie)
**Pros:** se agrega una especie sin tocar código; sirve para el modding. **Contras:** hoy hay dos especies con comportamientos muy distintos; un lenguaje de descripción de comportamientos es mucho más trabajo que las especies que describiría. Q-168 ya decía no pasar a C hasta tener tres o cuatro especies parecidas. Se **mantiene** esa regla.

### D. Una librería de comportamiento
Existen varias para Bevy, de cuatro familias. Datos tomados de sus páginas públicas, **sin probarlas**:

| Familia | Librerías | Idea |
|---|---|---|
| Árboles de comportamiento | [bevior_tree](https://github.com/hyranno/bevior_tree) (declara Bevy 0.17), [bevy_behave](https://docs.rs/bevy_behave) | árbol de nodos (secuencia, selector, acción) |
| IA de utilidad | [big-brain](https://codeberg.org/stephanvs/big-brain) (con soporte de 0.17 y ya migrando a 0.18), [bevy-yoetz](https://docs.rs/crate/bevy-yoetz/latest) (0.17), [Cranium](https://github.com/scrdest/Cranium) (0.17) | puntajes por acción, elige la de mayor puntaje |
| Planificadores (HTN/GOAP) | [bevy_bae](https://docs.rs/crate/bevy_bae/latest) (0.17) | planifica tareas hacia un objetivo |
| Máquinas de estados | seldom_state (sin verificar su versión de Bevy) | estados y transiciones como componentes |

Otras, como [beet](https://docs.rs/crate/beet/0.0.4/source/README.md), mezclan varias y una de sus versiones depende de una bifurcación de Bevy. **Pros:** no se escribe el motor de decisiones. **Contras para este proyecto:**
- **Versión fija:** el proyecto está en Bevy 0.17.3 ([D-013](../07-audit/decision-log.md#d-013)); son librerías chicas que se mueven con cada versión de Bevy y pueden quedar rezagadas o forzar a actualizarlo.
- **Pausa, reinicio y azar:** el Hacker Mode pausa el mundo (`Simulation::Running`), la sala se rehace al morir (`RoomObject`) y el azar tiene que salir de una semilla guardada. Cada librería habría que comprobarla contra las tres cosas.
- **Legibilidad:** el comportamiento de Naranjoso son ocho estados con tiempos; en un árbol o en puntajes sería más difícil de leer, no menos. Los enemigos de la slice son simples; la utilidad y los planificadores brillan con muchas opciones simultáneas, que todavía no hay.
- **Para enseñar:** los enemigos se **inspeccionan** en el Hacker Mode y su `HtmlSource` cuenta su comportamiento ([D-132](../07-audit/decision-log.md#d-132)); un cerebro propio y chico es más fácil de explicar que una librería.

**Cuándo revisarla:** si aparecen ≥3 especies con cerebros que se parecen en la forma (por ejemplo un Zombie y un Esqueleto con la misma lógica de persecución) o si un comportamiento pide planificar (Hidra, Sombra). Hasta entonces, no.

## 4. Diseño propuesto (`PROPUESTA`)

Un **cerebro decide** y un **cuerpo ejecuta**; hablan por un solo contrato:

```
Percepción (compartida)  →  Cerebro (por especie)  →  Intent  →  Locomoción (compartida)  →  step_in_world
   Senses → Perceived        lee Perceived, Mood        escribe        lee Intent + Locomotion
```

| Componente | Qué es | Ejemplo |
|---|---|---|
| `Senses` | qué percibe y hasta dónde: `vision: Option<cono>`, `notice_range: Option<f32>`, `hearing: Option<f32>` | Naranjoso: cono de 300 px, 40°, nota a 100 px; el Fantasma no ve; el Vampiro solo nota de cerca |
| `Perceived` | lo que **sí** percibió este cuadro: `sees`, `noticed`, `last_seen`, objetivo | lo escribe un sistema compartido y lo lee el cerebro |
| `Intent` | lo que el cerebro **quiere**: `walk` (−1 a 1), `speed`, `jump`, `swim_down`, `face`, `attack: Option<…>` | `naranjoso_brain` pone `walk = 1`, `speed = CHASE_SPEED` |
| `Locomotion` | **cómo puede** moverse: `can_jump`, `can_climb`, `can_swim`, `phases_through`, velocidades | Naranjoso: salta y nada, no trepa; Fantasma: atraviesa; Mímico: ninguna |
| `Attacks` (uno por clase) | datos del golpe: alcance, aviso, daño, empuje, cadencia | patada: 2 cuartos, aviso 0,35 s; rodada: 1 cuarto + empuje |
| `BodyProfile` | qué le hace el material: `water_lift`, `breathes`, `flammable`, perjuicios e inmunidades | Naranjoso: flota, respira, arde; Esqueleto: no respira |
| `Brain` (por especie) | marca y estado del cerebro (`Mood` de la especie) | `NaranjosoBrain`, `MimicBrain` |

**Sistemas compartidos** (se escriben una vez): percepción, locomoción (caminar con el factor de la arena, saltar cuando algo frena, rendirse tras `MAX_HOPS`, bajar al agua; hoy vive en `naranjoso_ai` y `naranjoso_physics`), mover con `step_in_world`, y la elección de cuadro a partir de `Intent` y el suelo.
**Sistemas por especie:** el cerebro y su animación particular (la rodada, la patada).

### Por qué `Intent` es la pieza clave
- Una capacidad nueva (trepar) se agrega **en la locomoción** y toda especie con `Locomotion.can_climb` la aprovecha; el cerebro solo dice «quiero ir hacia allá».
- Una capacidad que **sustituye** a otra se resuelve en la locomoción: si el cerebro pide ir hacia un lugar más alto, salta quien salta y trepa quien trepa.
- Se pueden probar cerebros **sin física** (escribir `Intent` y comprobarlo) y la locomoción **sin cerebro**.
- El Mímico (sin `Locomotion`) y el Fantasma (que atraviesa) no necesitan casos especiales en el cerebro.

## 5. Plan de migración (cada paso con su PR, sin cambiar el comportamiento)

Los tests de `enemies.rs` (29 hoy, incluidas la rendición ante obstáculos, el girar a la espalda, mirar a ambos lados, flotar y bucear) son la red de seguridad: tienen que pasar **sin tocarlos** en cada paso.

| Paso | Qué | Cómo saber que está bien |
|---|---|---|
| **E0** ✅ | Sacar la **percepción** a un sistema y un componente `Perceived` (vista y cercanía; el *último lugar visto* sigue en el cerebro hasta E1). Hecho en `perception.rs`: `Senses`, `Perceived` y `perceive` | los tests de visión y de girar al lado de la espalda pasan igual (pasan; los de visión se movieron sin cambios) |
| **E1** ✅ | Introducir **`Intent`** y la **locomoción compartida** (la parte de caminar, saltar y rendirse que estaba en `naranjoso_ai`). Hecho en `locomotion.rs`: `Facing`, `Intent`, `Locomotion`, `Motion`, y los sistemas `feel_motion` (antes del cerebro) y `locomote` (después) | mismos tests de saltos, rendición y flotar; pasan sin tocar su lógica. Diferencia: la rendición tras los saltos la lee el cerebro un cuadro después |
| **E2** ✅ | **`Attacks`** como datos (patada y rodada). Hecho en `attacks.rs`: `Strike` (golpe de cerca: alcance, aviso, enfriamiento, daño), `Charge` (embestida: distancias, aviso, duración, velocidad, daño, empuje) y `hit`; Naranjoso y el Mímico declaran los suyos | los tests de aviso, daño y empuje pasan igual (pasan); sin la rodada declarada, fallan los dos tests de rodar |
| **E3** ✅ | **`BodyProfile`**: `water_lift` sale de la constante (`profile.rs`). Respira quien tiene un `Air` propio (sin él, no se asfixia): `Air::with_secs` y el sistema `breathe_enemies` en `asphyxia.rs`; Naranjoso, 6 s de aire (`PROPUESTA`). Arder y las debilidades e inmunidades entran después en el perfil | tests nuevos: sumergido pierde vida de a poco, y flotando con los ojos sobre el agua no se asfixia |
| **E4** ✅ | **Segunda especie como prueba: el Esqueleto** ([D-179](../07-audit/decision-log.md#d-179), [D-180](../07-audit/decision-log.md#d-180); sprite «3 - Skeleton» de *Sprite Pack 6*, CC0, en `assets/skeleton/`). Hecho en `skeleton.rs`: reusa la percepción, la locomoción, la física y el aviso de ataque; trae solo su cerebro (`Pose`), su dibujo y el hueso (`Throw` en `attacks.rs`). Omite lo que no tiene: no salta (`Locomotion` sin `hop_speed`) y no respira (sin `Air`). Camina cojeando, avisa y lanza un hueso en arco (sale a mitad de la animación, no lastima al tocarlo: [D-188](../07-audit/decision-log.md#d-188)) y se desarma al recibir daño o al pisarlo ([D-186](../07-audit/decision-log.md#d-186)) y se rearma si pasa un rato sin que lo pisen. **F8** lo pone delante del jugador (todavía no vive en la sala). El Mímico (sin `Locomotion`) se prueba después | 7 tests propios; cambiar la física a genérica no rompió ninguno de los 169 anteriores |
| **E5** | Comunidades, debilidades e inmunidades por especie ([I-41](../07-audit/ideas.md#i-41)) | recién con ≥3 especies |

Cada paso se versiona como cambio chico (parche) porque no agrega mecánica visible, salvo E3.

### Qué enseñó E4 sobre el contrato

- **Funciona:** el Esqueleto necesitó muy poco código propio (cerebro, dibujo, hueso). La percepción, el caminar, la física del agua y la arena, el golpe al tocar y el aviso salieron de lo compartido.
- **Costó un ajuste:** la física de los enemigos filtraba por `Naranjoso`; pasó a ser genérica (cualquiera con `Body` y `BodyProfile`).
- **Queda para la próxima:** el cerebro repite el patrón «ver, avisar, perseguir, perder, volver» de Naranjoso. Con una tercera especie conviene sacarlo a una pieza compartida; con dos, todavía no.

## 6. Riesgos y cómo se cuidan

- **Sobreingeniería:** se evita con la regla de arriba (no C, no librería hasta tener ≥3 especies parecidas) y con E4, que obliga a probar el contrato con una segunda especie real antes de generalizar.
- **Rendimiento (el Enjambre son cientos):** el diseño por componentes es barato, pero el Enjambre probablemente pida un camino propio (sin percepción por cuadro por cada bicho). Se decide cuando se llegue ([Q-178](../07-audit/open-questions.md#q-178)). Revisar contra [game-breaking-risks](../07-audit/game-breaking-risks.md).
- **Orden de los sistemas, pausa y reinicio:** percepción → cerebro → locomoción → física en cadena, todos bajo `Simulation::Running`; las entidades siguen marcadas `RoomObject`. Hoy ya es así.
- **Determinismo:** el azar sale de una semilla por criatura (hoy, el idle de Naranjoso); en el diseño nuevo, de un componente `Seed` con la misma regla ([principios de simulación](../03-systems/simulation-and-materials.md)).
- **Legibilidad para el jugador:** que la IA se arme con piezas no debe cambiar lo que se ve: V-7 de la [vertical-slice-spec](../06-production/vertical-slice-spec.md).

## 7. Qué falta decidir

- [Q-176](../07-audit/open-questions.md#q-176) y [Q-178](../07-audit/open-questions.md#q-178): resueltas en [D-179](../07-audit/decision-log.md#d-179).
- [Q-177](../07-audit/open-questions.md#q-177): ¿cerebros **propios** (máquinas de estados chicas) o una librería, y cuándo se revisa? **Abierta.**
