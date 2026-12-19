# Plan de vida, daño y muerte del jugador

> Estado: las reglas con `D-xxx` son firmes; los números son provisorios y viven en constantes del código (`PROPUESTA`). Fuentes: [player](../03-systems/player.md), [runs-and-death](../03-systems/runs-and-death.md), la [especificación de la slice](vertical-slice-spec.md) y la [matriz de materiales](../03-systems/materials-matrix.md).

La vida del jugador sostiene a Naranjoso, el fuego que quema ([I-19](../07-audit/ideas.md)), la asfixia ([I-18](../07-audit/ideas.md)) y la reaparición. Es del frente A, en `codex_world`, con el contrato en `codex_core`.

## Reglas

| Regla | Fuente |
|---|---|
| El jugador tiene vida y puede morir | [player](../03-systems/player.md) |
| La vida está **sellada**: no se modifica por código; solo la cambian los mensajes del mundo | [player](../03-systems/player.md), [property-permissions](../03-systems/property-permissions.md) |
| La vida se guarda en **cuartos de corazón** y se muestra como **corazones**, arriba a la izquierda | [D-150](../07-audit/decision-log.md#d-150), [especificación de la slice](vertical-slice-spec.md#interfaz-en-pantalla) |
| Se parte con **3 corazones** (12 cuartos) | quests de mesa ([growing-bridge](../04-content/quests/growing-bridge.md), [the-way-home](../04-content/quests/the-way-home.md)) |
| Tras un golpe hay **1 s sin daño**, también para el fuego | [D-148](../07-audit/decision-log.md#d-148) |
| La muerte se muestra con un **fundido** breve | [D-149](../07-audit/decision-log.md#d-149) |
| Al morir, la **sala vuelve a su estado inicial** | [D-151](../07-audit/decision-log.md#d-151) |
| En W0, si se muere antes del santuario, se vuelve **al inicio**; en W1 se reaparece en el santuario | [especificación de la slice](vertical-slice-spec.md#muerte-en-la-slice) |
| La muerte no exige repetir el tutorial ni borra lo confirmado | [especificación de la slice](vertical-slice-spec.md#muerte-en-la-slice) |
| La asfixia usa un **medidor de aire** que aparece solo cuando falta | [D-152](../07-audit/decision-log.md#d-152) |
| El fuego hace daño mientras toca | [matriz de materiales](../03-systems/materials-matrix.md) |
| `PROPUESTA`: en la slice **nada mata de un golpe desde la vida llena**. El peligro es acumular golpes con poca vida | [Q-143](../07-audit/open-questions.md#q-143) |
| `PROPUESTA`: la mordida de Naranjoso quita **medio corazón**; la spec y *The Way Home* dicen uno entero | [Q-143](../07-audit/open-questions.md#q-143) |

## Pasos

| Paso | Qué es | Estado |
|---|---|---|
| **H1 · Vida y corazones** | Componente `Health`, mensajes de daño y curación, corazones en pantalla | Hecho |
| **H2 · Muerte y reaparición** | Fundido, reinicio de la sala y vuelta al punto de reaparición | Hecho |
| **H3 · Daño del entorno** | Fuego y asfixia | Hecho |
| **H4 · Naranjoso y Mímico** | Vista, persecución, mordida, rodada y empujón | Hecho |
| **H5 · Curación y santuarios** | Descansar, curar y elegir dónde se reaparece | Hecho |

Lo que falta de cada paso está en [Lo que falta](#lo-que-falta).

## Vida y corazones

- **Contrato en `codex_core`** (`health.rs`): `Health { quarters, max }` en cuartos de corazón, los mensajes `Damage`, `Heal` y `Died`, y `Grace` (el período sin daño). El Scanner puede leer la vida sin depender de `codex_world`.
- **Aplicación en `codex_world`** (`health.rs`): el daño no afecta a quien está en su período sin daño (1 s); dos golpes en el mismo cuadro cuentan como uno. El período se pausa con el Hacker Mode abierto y el jugador parpadea mientras dura.
- **Corazones:** arriba a la izquierda, 11×10 px nativos (×3), uno por corazón máximo, llenos por cuartos de izquierda a derecha.
- **Herramienta de prueba:** `F5` quita medio corazón al jugador y `F6` le devuelve uno.

## Muerte y reaparición

- **Al llegar a 0** el jugador queda sin control (no camina ni salta, solo cae), la pantalla se funde a negro en 0,7 s y, ya en negro, se reinicia la sala. Después la pantalla se aclara en 0,5 s.
- **El reinicio:** el jugador vuelve al punto de reaparición con la vida llena y sin período sin daño; la grilla de materiales vuelve a la de la sala (sin el agua, el fuego ni el humo que hubiera) y la caja de madera se vuelve a armar, aunque se haya quemado. Naranjoso y el Mímico vuelven a su lugar.
- **Dónde se reaparece:** 50 px a la derecha del santuario activo; si no hay ninguno, en el inicio (`PLAYER_START`).
- **Contrato con el frente de código:** `codex_core::RoomReset` se emite una vez, en el momento del reinicio. `codex_hack` lo lee (`clear_on_room_reset`, en `editor.rs`) para borrar los elementos que el jugador creó y devolver la Energy a su base.
- **El panel de luz conserva su estado** (revelado o encendido), porque la especificación conserva la práctica completada. Si debería volver a ocultarse es la [Q-134](../07-audit/open-questions.md#q-134).

## Fuego

Constantes en `burning.rs`, provisorias ([I-19](../07-audit/ideas.md)).

| Regla | Valor |
|---|---|
| Para contar como "estar en el fuego" | al menos 2 celdas de fuego tocando el cuerpo (a una celda de distancia) |
| Un roce no prende | hay que estar en el fuego 0,3 s seguidos; si se sale, ese calor se enfría el doble de rápido |
| Daño mientras arde | 1 golpe por segundo, que espera a que termine el período sin daño |
| Empeora si sigue en el fuego | 1, 2 y hasta 3 cuartos por golpe: sube un nivel cada 1,5 s dentro del fuego |
| Al salir | sigue ardiendo 3 s (con el nivel que tenía) y se apaga solo |
| El agua lo apaga | cuerpo con un 25 % o más sumergido; queda mojado 4 s |
| Mojado no prende | igual que la caja de madera; el fuego lo seca 3 veces más rápido, así que si sigue en el fuego termina prendiéndose |
| La arena lo apaga | arena que cubre el 30 % o más del cuerpo (enterrado), no la que pisa |
| Se ve | naranja vacilante mientras arde, azulado mientras está mojado |

No corre con el Hacker Mode abierto, y al morir se limpian el fuego, el calor y la humedad.

## Asfixia

Constantes en `asphyxia.rs`, provisorias ([D-152](../07-audit/decision-log.md#d-152), [I-18](../07-audit/ideas.md)).

| Regla | Valor |
|---|---|
| Qué tapa el aire | agua o arena sobre la **cabeza** (las 6 filas de arriba del cuerpo), al menos la mitad cubierta; con el agua al pecho se respira ([K-02](known-issues.md#k-02--la-asfixia-empieza-con-el-agua-al-cuello)) |
| Aire | 8 s con la cabeza tapada; se llena 4 veces más rápido al respirar |
| Sin aire | 1 cuarto de corazón por segundo, esperando al período sin daño |
| Medidor | aparece bajo los corazones solo cuando falta aire, se pone rojo bajo el 25 % y se esconde al llenarse |
| Filtro | azul que cubre la pantalla, más fuerte cuanto menos aire (hasta 30 % de opacidad) |

No corre con el Hacker Mode abierto; al morir el aire vuelve a lleno. "Falta aire" quiere decir cabeza tapada por agua o arena: el humo no cuenta y la simulación no tiene oxígeno. Un jugador que flota sube solo a la superficie.

## Naranjoso y Mímico

Constantes en `enemies.rs` y `movement.rs`, provisorias (`PROPUESTA`). Dibujos provisorios: cuadrados de color.

| Qué | Regla |
|---|---|
| Vista de Naranjoso | cono de 40° de media apertura y 300 px de alcance; no atraviesa sólidos ni 3 o más celdas de humo ([D-011](../07-audit/decision-log.md): la vista lee presentación) |
| Al verte | se detiene 0,6 s con la cabeza inclinada y después te persigue (130 px/s) |
| Si te pierde | va hasta donde te vio, espera 3 s y vuelve a su lugar (60 px/s); si un obstáculo le corta el paso, también te pierde |
| **Mordida de Naranjoso** | al alcanzarte persiguiendo se agranda y tiembla 0,35 s (el aviso) y recién ahí muerde **medio corazón** (2 cuartos); si en ese tiempo te corriste, muerde al aire. Una mordida cada 1,5 s. No empuja ([I-25](../07-audit/ideas.md)) |
| **Rodada de Naranjoso** | si te ve a media distancia (110 a 280 px) se encoge y vibra 0,6 s (el aviso) y rueda hasta 1 s a 340 px/s hacia donde estabas. Si te toca: **un cuarto de corazón y un empujón** hacia adelante y arriba. Si choca con algo o no te toca, termina; no vuelve a rodar hasta pasados 3 s |
| **Mordida del Mímico** | es un cofre sólido: tocarlo no hace nada. Cuando lo quieren **abrir** (`E` a menos de 24 px) muerde **3 cuartos**, más que Naranjoso porque no se ve venir, y queda despierto y rojizo: desde ahí muerde a quien se quede pegado, cada 1,5 s. Hay un solo Mímico con varias formas ([D-154](../07-audit/decision-log.md#d-154)); su daño es la [Q-132](../07-audit/open-questions.md#q-132) |
| **Empujón** | mensaje `Knock { target, impulse }` en `codex_world`: le da al jugador esa velocidad y le quita el control (caminar y saltar) 0,3 s mientras se va frenando. Sirve para cualquier golpe que empuje, como la patada ([D-015](../07-audit/decision-log.md)) |
| Vida propia | Naranjoso 2 corazones y el Mímico 3 (`Health`); nada les hace daño todavía. La patada le hará poco daño a Naranjoso, sin matarlo en la slice ([D-132](../07-audit/decision-log.md)) |
| Inspección | los dos tienen `Inspectable` y `HtmlSource`: Naranjoso aparece como `NARANJOSO_01` y dice `class="friendly"` con `data-behavior="bite"`; el Mímico dice `class="chest"` con `data-type="mimic"` |

- **Pausa y reinicio:** con el Hacker Mode abierto se congelan; al morir el jugador vuelven a su lugar.
- **Naranjoso no es un `Collider`:** la simulación toma todo `Collider` por pared y desplazaría el agua y la arena. Tiene su propia caja (`Body`) y camina por el material sin apartarlo.
- **Ubicación en la sala de prueba:** Naranjoso a la derecha, sobre el estanque (x = 300), y el Mímico antes del estanque (x = 160). El jugador llega a ese lado subiendo el pedestal y saltando sobre la caja; lo comprueba una prueba de `codex_game`.
- `PROPUESTA` ([I-24](../07-audit/ideas.md)): cada fuente de daño lleva su empuje. Mordida y manotazo, ninguno; golpe o escopetazo, poco; explosión, mucho.

## Santuario y curación

Módulo `sanctuary.rs`, provisorio (`PROPUESTA`; lo que falta decidir está en [Q-135](../07-audit/open-questions.md#q-135)).

| Qué | Regla |
|---|---|
| Dónde | un santuario en la sala, a la izquierda del inicio (x = −450); dibujo provisorio: un pilar menta que brilla |
| Cómo se usa | `E` a menos de 40 px. Más corto que pulsar un botón (80 px), para que quien pulsa `E` por un botón creado junto al inicio no descanse sin querer |
| Qué hace | lo vuelve el **santuario activo** (ahí se reaparece al morir, [runs-and-death](../03-systems/runs-and-death.md)) y la **Energy vuelve a su base** ([resources](../03-systems/resources.md)) |
| Cuánto cura | **un corazón (4 cuartos)**, sin pasar el máximo |
| Escasez | cura **una sola vez**: queda apagado (gris) hasta que se muera y la sala se rehaga. Descansar con la vida llena activa el santuario pero no gasta la cura |
| Al morir | el santuario vuelve a curar |

**Contrato:** `codex_core::Rested` se emite al descansar. `codex_hack` lo lee (`restore_energy_on_rest`, en `editor.rs`) para devolver la Energy a su base, igual que con `RoomReset`.

## Lo que falta

- **Vida:** curación fuera de los santuarios (comida, bayas, antídotos); corazones máximos que se ganan en quests, cofres o escondites, y otros que solo curan ([I-26](../07-audit/ideas.md)). Revisar que no se vuelva una espiral de vida baja sin cura ni castigue a quien inspecciona mucho.
- **Muerte:** la animación de muerte, que llega con el arte.
- **Fuego:** que el jugador en llamas prenda lo que lo rodea, que aceite y madera empeoren el estado y que el humo lo afecte.
- **Asfixia:** que el humo cuente, oxígeno en la simulación ([I-18](../07-audit/ideas.md)) y la natación vertical para hundirse a propósito.
- **Naranjoso y Mímico:**
  - Movimiento: que floten o los lleve la corriente ([B4](../03-systems/body-material-interaction.md#7-plan-por-pasos-propuesto)), que trepen o salten obstáculos y que patrullen o investiguen ruidos ([I-32](../07-audit/ideas.md)).
  - Combate: la patada y el empuje del jugador sobre ellos; que los mate o ahuyente algo; esquivar la rodada pasando por encima; que la rodada se estrelle contra una pared y Naranjoso quede aturdido; que rodar dependa de la vida o la especie ([I-30](../07-audit/ideas.md)).
  - Mímico: sus otras formas ([I-28](../07-audit/ideas.md)).
- **Santuario:** el santuario roto que se repara, como paso obligatorio de W0 ([D-123](../07-audit/decision-log.md#d-123)); la caja segura; varios santuarios por mundo; la animación de descansar; y el cartel "E: descansar", que necesita la fuente de texto del juego.
- **Fuera de la slice:** caídas con daño, ácido y electricidad, pérdida de objetos y jefes.

## Preguntas abiertas

| Pregunta | Tema |
|---|---|
| [Q-132](../07-audit/open-questions.md#q-132) | Cuánto daño hace el Mímico y qué lo dispara |
| [Q-134](../07-audit/open-questions.md#q-134) | Si el panel de luz vuelve a ocultarse al morir o descansar |
| [Q-135](../07-audit/open-questions.md#q-135) | Cuánto cura el santuario y cuántas veces |
| [Q-143](../07-audit/open-questions.md#q-143) | Si la mordida de Naranjoso quita un corazón o medio |

## Revisión contra los riesgos

A revisar contra [game-breaking-risks](../07-audit/game-breaking-risks.md): morir en bucle (reaparecer dentro del fuego o encerrado), perder progreso confirmado al reiniciar la sala, y que el daño de un material no se entienda (necesita feedback, [D-087](../07-audit/decision-log.md)).
