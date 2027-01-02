# Plan de implementación: Naranjoso, Esqueleto y Hada

> Estado: `PROPUESTA` para revisar entre Arturo y Horacio · Fuentes: [D-199](../07-audit/decision-log.md#d-199), [D-200](../07-audit/decision-log.md#d-200), [D-197](../07-audit/decision-log.md#d-197), [creature-workshop](../04-content/creature-workshop.md), [enemy-ai-architecture](../05-technical/enemy-ai-architecture.md), [team-plan](team-plan.md)

## Cómo se lee

- **Reparto** ([G-7](../04-content/creature-workshop.md#g-7-quién-hace-qué), [D-197](../07-audit/decision-log.md#d-197)): **Horacio** = compuertas, terminales y lógica de código (atributos, Codex, Scanner); **Arturo** = cuerpos, arte, animaciones y entradas del bestiario. Los materiales y objetos se reparten más adelante.
- **Orden de trabajo** (Arturo, 2026-12-28): primero las tres que ya existen, una de punta a punta, y después las otras 15 fichas.
- **Antes de implementar** cada criatura nueva de HTML se le **pregunta a Arturo** ([Q-209](../07-audit/open-questions.md#q-209)); el Hada se **estudia bien antes y durante el testeo** (H-5).
- Cada tarea sale de una rama de `dev` y vuelve por PR; lo que es solo documentación va directo a `dev` ([D-166](../07-audit/decision-log.md#d-166)). Cada PR aceptado sube la versión.

## Qué hay hoy (revisado en el código)

| | Naranjoso | Esqueleto | Hada |
|---|---|---|---|
| Cuerpo y cerebro | Sí: sigue, patea de cerca, rueda, flota, nada, se asfixia | Sí: lanza un hueso, se desarma al pisarlo, renace, pila de huesos | **No** |
| Muerte | Sí: queda su dibujo aplastado medio segundo | Sí: se desarma; la cabeza **no** es una pieza propia todavía | No |
| Sprites | `squished`, `smacked` conectados; `blink` y `roll_stop` **sin conectar** | `jumping` conectado; `hurt`, `limping`, `preparing_jump`, `landed`, `twitching`, `inactive`, `standing_wakeup` **sin conectar** | 9 hojas en `crates/codex_world/assets/fairy/`, **sin conectar** |
| Capacidades | `Locomotion`: salto corto y cavar; `Attacks`: patada y rodada | Idem, con `Throw` (el hueso) | `Locomotion` **no tiene vuelo** |

## Fase 0: destrabar lo que ya está decidido (primero, en paralelo)

| Id | Qué | Quién | Depende de |
|---|---|---|---|
| **P0-1** | Renombrar `BITE` a `KICK` en el código del Naranjoso, sin cambiar comportamiento. **Hecho** | Arturo | — |
| **P0-2** | **Celda de ceniza** en la simulación (granular, densidad 0,5), paso 1 de A-ASH. **Hecho** | Arturo | [D-200](../07-audit/decision-log.md#d-200) |
| **P0-3** | `div` de ceniza en el editor (B-ED8), con 3 de Energy y 256 gotas. **Hecho** | Horacio | P0-2 |
| **P0-4** | **A-DROP**: romper y soltar unidades con la tabla provisoria de D-200. **Hecho** salvo el Mímico ([Q-211](../07-audit/open-questions.md#q-211)): hoy la patada no lo alcanza | Arturo | contrato `DropInWorld`, ya existe |
| **P0-5** | Contrato **`Stamina`** (gastar y recuperar) en `codex_core`, y la barra junto al jugador, que convive con la del oxígeno. **Hecho**: la patada cargada ya gasta 35; falta decidir con Horacio si la barra también se muestra junto a la Energy | Arturo (contrato y lógica), Horacio (dónde se dibuja junto a la Energy) | D-200 |
| **P0-6** | Que la madera al arder deje ceniza (25 % humo), paso 2 de A-ASH. **Hecho** con 50 % de ceniza; falta medir si 50 o 75 % | Arturo | P0-2 |

## Fase 1: Naranjoso

Ya está casi todo; falta lo nuevo de D-199.

| Id | Qué | Quién | Depende de |
|---|---|---|---|
| **N-1** | Conectar `roll_stop` (al frenar la rodada) y `blink` (quieto sin verte). **Hecho** | Arturo | P0-1 |
| **N-2** | **Estado calmado:** al pasar su `data-behavior` a `friendly` queda ayudando (sigue y patea a los hostiles) y no vuelve al reiniciar la sala; eliminado sí vuelve | Arturo (cerebro y estado) | N-4 |
| **N-3** | Editar `data-behavior` desde el inspector y que el cambio llegue al cerebro | Horacio | N-4 |
| **N-4** | **Registro de atributos y etiquetas desbloqueados** ([I-63](../07-audit/ideas.md#i-63)), que se conserva al morir ([D-026](../07-audit/decision-log.md#d-026)) | Horacio | — |
| **N-5** | Estudio por capas: aspecto, conducta, debilidad y atadura, con su entrada en el Codex | Horacio (entrada y Scanner), Arturo (los eventos del mundo que cuentan) | N-4, G-11 |
| **N-6** | La escena del Naranjoso sin corromper y NAVI ([I-63](../07-audit/ideas.md#i-63)) | Juntos, **cuando haya mapas** | mapas, [Q-120](../07-audit/open-questions.md#q-120) |

**Respondidas ([D-203](../07-audit/decision-log.md#d-203)):** el calmado es el mismo dibujo con un **detalle** (la marca de NULL: ojos negros con pupila de rojo error) y **patrulla**; seguir y resguardar quedan como otras conductas de la misma propiedad. **Confirmado ([D-204](../07-audit/decision-log.md#d-204)):** el detalle lo lleva el **hostil** y desaparece al calmarlo; falta dibujarlo (queda en [art-pending](../00-overview/art-pending.md)). La sociedad de Naranjosos ([I-67](../07-audit/ideas.md#i-67), [Q-213](../07-audit/open-questions.md#q-213)) se estudia aparte y no bloquea esta fase.

## Fase 2: Esqueleto

La slice excluye al Esqueleto hasta el playtest ([slice-plan](slice-plan.md)): es **para probar**, con `F8`.

| Id | Qué | Quién | Depende de |
|---|---|---|---|
| **E-1** | Conectar los sprites sin usar: `hurt`, `limping` (pocos huesos), `preparing_jump`, `landed`, `twitching`, `standing_wakeup`. **Parcial:** `hurt`, `landed`, `twitching`, `standing_wakeup` y `limping` (con 2 huesos o menos) conectados; **`preparing_jump` espera a que el Esqueleto salte** (hoy camina y cava, no salta, [Q-183](../07-audit/open-questions.md#q-183)) | Arturo | — |
| **E-2** | **Lanzar cuesta un hueso**: el Esqueleto lleva huesos, el lanzado queda en el suelo, lo recoge y, sin huesos, se desarma. **Hecho** con 5 huesos (provisorio): al volver a su puesto va a buscar el que tiró si está a menos de 240 px, y al rearmarse recupera todos. El hueso que queda suelto vuelve saltando (E-4) | Arturo | — |
| **E-3** | El **cráneo como pieza propia**: separado, con vida, se puede romper; rueda o da saltitos hacia su cuerpo; **sin cráneo no dispara**; el cuerpo va a buscar el suyo u otro (D-190, 15 s provisorios) | Arturo | [Q-188](../07-audit/open-questions.md#q-188) (sigue abierta hasta probarlo) |
| **E-4** | Un hueso suelto **vuelve saltando** hacia el cuerpo. **Hecho** (provisorio): da saltitos de unos 80 px/s de avance (240 px en unos 3 s) hacia el Esqueleto más cercano al que le falte algún hueso, dentro de los 240 px, y se recupera al tocarlo. **No** salta si al Esqueleto no le falta ninguno ni si está más lejos que eso. **Sin probar:** qué hace con una caja alta de por medio (podría no poder pasarla) | Arturo | E-2 |
| **E-5** | El **estudio por capas** y su entrada «Bestiario» (`ul` y `li`) | Horacio | N-4, N-5 |
| **E-6** | **Atajo opcional** con `<ul>` y `<li>` (el cráneo, un `li` con vida o «encantado») | Horacio | **se le pregunta a Arturo antes**; si es complejo se omite |

**Respondidas (provisorias):** lleva **5 huesos** y un hueso suelto tardaría **3 s** en volver saltando (E-4, todavía sin hacer). Se ajustan al probar.

## Fase 3: Hada

**No se escribe código hasta estudiarla** (H-5): el primer paso es una sesión de diseño con prueba, y se vuelve a estudiar durante el testeo.

| Id | Qué | Quién | Depende de |
|---|---|---|---|
| **H-0** | **Estudio previo:** un prototipo mínimo (cuerpo que vuela con la hoja `idle_flying`) para probar el vuelo y la distancia, antes de decidir el resto | Arturo | — |
| **H-1** | **Vuelo** en `Locomotion` (no entra en arena ni en agua) y percepción | Arturo | H-0 |
| **H-2** | **Ataque a distancia:** dos proyectiles y el tercero cargado que la cansa; el aviso | Arturo | pieza común `Projectile` ([Q-204](../07-audit/open-questions.md#q-204)) |
| **H-3** | **Cansancio:** baja o se teletransporta a descansar y vuelve; las espinas la afectan si se cansa | Arturo | H-2 |
| **H-4** | **Muerte** disuelta en la estela de chispas, y liberada se queda haciendo lo suyo | Arturo (con tu edición de `hurt`) | H-2 |
| **H-5** | **Concepto `img` y `alt`**: sus luces son una imagen falsa y el `alt` dice su nombre; el atajo se pule | Horacio | N-4, **se le pregunta a Arturo antes** |
| **H-6** | **Señuelo** de sus luces ([I-64](../07-audit/ideas.md#i-64)) | Arturo | H-2 |
| **H-7** | Conectar los sprites de `assets/fairy/` | Arturo | H-1 |

**Preguntas a Arturo antes de empezar:** el tamaño del Hada (los dibujos son de 16×16 o más grandes); cuántos dobles a la vez en el señuelo.

## Lo que viene después de las tres

- **Sección «Bestiario» del Codex** (G-11): Horacio, cuando N-5 funcione.
- **Invocar** con la tableta y **entrar** en una criatura (G-13 a G-15): falta decidir cómo se entra ([Q-207](../07-audit/open-questions.md#q-207)) y la moneda ([Q-206](../07-audit/open-questions.md#q-206)). **No se empieza** hasta cerrarlas.
- Las otras 15 fichas del [taller](../04-content/creature-workshop.md).

## Riesgos a revisar ([game-breaking-risks](../07-audit/game-breaking-risks.md))

- **R-55:** un Hada que vuela o un Esqueleto aliado pueden saltar pruebas; el validador de niveles (N-3) tiene que contarlos.
- **Daño injusto a distancia:** el hueso y el proyectil del Hada llevan aviso ([D-180](../07-audit/decision-log.md#d-180)); nada mata de un golpe ([D-161](../07-audit/decision-log.md#d-161)).
- **Farmeo** ([R-44](../07-audit/game-breaking-risks.md#r-44)): estudiar y la Energy de la primera liberación se dan una vez por especie.
- **Quedarse sin aguante** sin poder defenderse (a probar, D-200).

## Orden propuesto

1. **Fase 0**, en paralelo: Arturo hace P0-4, P0-5 y P0-6; Horacio hace N-4.
2. **Naranjoso** (N-1 a N-5).
3. **Esqueleto** (E-1 a E-5).
4. **Hada** (H-0 primero, después el resto).
