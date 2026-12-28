# Taller de criaturas: cómo se estudia, se vence y se desbloquea cada una

> Estado: **Parte 0 confirmada por Arturo y Horacio → [D-197](../07-audit/decision-log.md#d-197); fichas de Naranjoso, Esqueleto y Hada respondidas por Arturo → [D-199](../07-audit/decision-log.md#d-199); faltan las otras 15** · Responde a [Q-199](../07-audit/open-questions.md#q-199) y alimenta [Q-200](../07-audit/open-questions.md#q-200) y [Q-203](../07-audit/open-questions.md#q-203) · Fuentes: [bestiary](../01-narrative/bestiary.md), [D-191](../07-audit/decision-log.md#d-191), [D-189](../07-audit/decision-log.md#d-189), [D-064](../07-audit/decision-log.md#d-064), [viruses](../03-systems/viruses.md), [level-design](level-design.md), [codex](../02-pedagogy/codex.md), [I-55](../07-audit/ideas.md#i-55), [I-57](../07-audit/ideas.md#i-57), [I-58](../07-audit/ideas.md#i-58)

## Cómo usar este documento

1. Leer la **Parte 0** (reglas comunes) y decidir `G-1` a `G-15`: son las que dan sentido a todo lo demás.
2. Recorrer las **fichas** por mundo. Cada una trae lo que dice hoy el bestiario, su **rango** y papel propuestos, **qué se aprende al estudiarla**, qué desbloquea, cómo se resolvería, las preguntas con opciones y un renglón **Decisión** para anotar lo acordado.
3. **★** marca la opción que recomienda Claude. Todo es `PROPUESTA` hasta que se anote como decisión `D-xx`.
4. Al terminar: una decisión que reúna lo acordado, y reescribir la columna «Cómo se vence» del bestiario solo de las criaturas decididas.

## Las ideas de partida (Arturo, 2026-12-23)

1. **Mixtas y compuertas.** Muchas criaturas serían **mixtas**, y otras **trabas o compuertas** que se abren al resolver el puzzle. Resolverlo sería **cortar el poder que NULL tiene sobre ella**. Encaja con [D-191](../07-audit/decision-log.md#d-191): las criaturas son datos que NULL tiene cautivos, y vencerlas las **libera**.
2. **Estudiar y desbloquear.** Al **analizar** a una criatura y soltar su bloqueo, queda **desbloqueada**: en el nivel siguiente vive esa especie, junto con las que ya se desbloquearon. Así el jugador **aprende del bicho** y puede usarlo, saber cosas de él o saber cómo vencerlo.
3. **Los guardianes son los jefes o las IAs.** Si el mundo es procedural, tiene que haber **enemigos comunes** para investigar y juntar cosas. Las **compuertas grandes** tienen más sentido en las especies de **jefes o IAs**, que serían los **guardianes**.
4. **Hay que pulir** la mecánica y **cómo se estudia cada enemigo**.
5. **Entrar en la criatura.** Invocada, no solo ayuda: se puede **entrar en ella y jugar como ese personaje**, como la poción caótica de Noita pero **con control y sin caos** ([I-58](../07-audit/ideas.md#i-58)).

Antecedente en el repo: [viruses](../03-systems/viruses.md) ya separa una familia «Físico» (patadas, caídas, materiales) de otra «Red» (código).

## Rango y papeles

Cada criatura tiene un **rango** y, según el rango, un **papel**.

| Rango | Dónde vive | Papel | Cómo se vence | Ejemplo |
|---|---|---|---|---|
| **Común** | En las salas, en cantidad. Se **investiga**, se junta lo que suelta y se **estudia** | **Combate** | Pelea de destreza: patada, pisotón y, más adelante, armas. El código es un atajo opcional | Naranjoso, Esqueleto |
| **Común** | Ídem | **Mixto** | Se pelea, pero para terminarla hay que resolver algo | Zombie |
| **Común** | Ídem | **Puzzle de sala** | No es una pelea: una compuerta **chica** de la sala que se abre con código | Poltergeist, Enjambre |
| **Guardián** | Varios por mundo, uno por camino. Es una **IA con nombre** que toma la forma grande de una especie y tapa el paso | **Compuerta grande** (el puzzle) y **pelea de jefe** | Se **corta su control de NULL** con lo que el jugador estudió de las comunes | Gólem, Hidra |

## El ciclo: explorar, estudiar, liberar, desbloquear

`PROPUESTA` para pulir entre los dos:

1. **Explorar.** Las salas traen criaturas comunes. El jugador las evita, las enfrenta o las investiga.
2. **Estudiar** (G-8). Cada criatura se estudia en **cuatro capas** que se completan **jugando**: su **aspecto** (verla), su **conducta** (observarla), su **debilidad** (probarla) y su **atadura** (cortarla). Cada capa completa suma una parte de su entrada en el Codex.
3. **Liberar.** Cortar la atadura (o vencerla, [G-1](#g-1-qué-significa-cortar-el-control-de-null-en-pantalla)) la deja en _standby_ y la web la recupera ([D-191](../07-audit/decision-log.md#d-191)).
4. **Desbloquear** (G-9). La especie queda **desbloqueada**: el generador puede ponerla en niveles siguientes ([level-design](level-design.md) N-1: cada plantilla declara qué requiere), el Codex ya trae lo que se aprendió, y la criatura liberada puede ser una **ayuda** ([I-52](../07-audit/ideas.md#i-52)) o **un cuerpo en el que entrar** ([I-58](../07-audit/ideas.md#i-58), G-13 a G-15).
5. **Guardián y pelea de jefe** ([D-197](../07-audit/decision-log.md#d-197)). Una terminal de la sala controla al guardián. **Resolver su puzzle lo libera de su guardia y desbloquea la pelea:** en ese momento **NULL pasa de la terminal al guardián**, cuyos **ojos toman el color de NULL**, y empieza una **batalla de jefe como en un juego normal**. La liberación total del control de NULL **ocurre en la batalla**. Algunas batallas pueden ser **temáticas** ([I-59](../07-audit/ideas.md#i-59)). Lo estudiado de las comunes es la llave: da ventajas contra el jefe ([Q-208](../07-audit/open-questions.md#q-208)).
6. **Si se pierde,** se vuelve al santuario, pero **el puzzle del guardián queda resuelto** y solo se repite la pelea (G-4).

> **Por qué conviene.** (a) El **combate puede ser físico** y el juego igual enseña, porque la entrada del Codex de cada criatura **enseña su concepto** (cómo el Gólem enseña texto y atributos). Eso responde a [Q-200](../07-audit/open-questions.md#q-200). (b) El jugador siente que **crece su conocimiento**, no solo su fuerza. (c) El generador tiene un criterio claro para elegir qué especies mostrar.

**Tensiones que hay que pulir** (se vuelven preguntas en G-8 a G-12):
- La **slice no tiene generación procedural** ([vertical-slice-spec](../06-production/vertical-slice-spec.md)): las salas son a mano. El ciclo completo es para la versión con generador; en la slice sirve como **estructura de las entradas del Codex**.
- **«Liberada» contra «reaparece»:** [D-191](../07-audit/decision-log.md#d-191) la devuelve a la web. ¿Reaparece el *individuo*, otro individuo de la *especie*, o solo como aliada? (G-9).
- **NULL se adapta** ([D-071](../07-audit/decision-log.md#d-071)): elige variantes de sala para contrarrestar al jugador. Si conoce las especies desbloqueadas, podría usarlas **en contra**: coherente, pero hay que ponerle tope.
- **Farmeo** ([R-44](../07-audit/game-breaking-risks.md#r-44)): estudiar se hace **una vez por especie**, no repetible.
- **El Codex no tiene hoy una sección de bestiario** (tiene Skills, Knowledge, Discoveries, Quests y References).

## Resumen para completar juntos

| Criatura | Mundo | Rango propuesto | Papel propuesto | Acordado |
|---|---|---|---|---|
| Naranjoso | W1+ (ya está) | Común | Combate, con atajo de código en W2 | **Común · Combate**, atajo por HTML con el atributo desbloqueado ([D-199](../07-audit/decision-log.md#d-199)) |
| Mímico | W0+ (ya está) | Común | Mixto | |
| Esqueleto | W1+ (ya está) | Común | Combate con giro (el cráneo) | **Común · Combate con giro**; enseña `ul`/`li` ([D-199](../07-audit/decision-log.md#d-199)) |
| Hada | después de la slice | Común | Combate | **Común · Combate**; enseña `img` y `alt` ([D-199](../07-audit/decision-log.md#d-199)) |
| Zombie | W1+ | Común | Mixto | |
| Gólem | W1–W3 | **Guardián** (versión chica común) | Compuerta grande | |
| Momia | W1 | Común | Mixto | |
| Minotauro / laberinto | W1 | **Guardián** de laberinto, o sala | Compuerta | |
| Doppelgänger | W1–W4 | Común | Puzzle de sala | |
| Fantasma | W2 | Común | Mixto | |
| Poltergeist | W3 | Común | Puzzle de sala | |
| Vampiro | W3 | Común | Mixto | |
| Hidra | W3 | **Guardián** | Compuerta grande | |
| Medusa | W3 | **Guardián** | Compuerta grande | |
| Licántropo | W3 | Común | Mixto | |
| Sombra | W3 | Común | Puzzle de sala (físico) | |
| Enjambre | W3 | Común | Puzzle de sala | |
| Kraken | W3 | **Guardián** de agua | Combate con código opcional | |

---

## Parte 0: reglas comunes

### G-1. ¿Qué significa «cortar el control de NULL» en pantalla?
Hoy [D-191](../07-audit/decision-log.md#d-191) dice que vencerlas las libera, pero no cómo se ve.
- **a) ★** Algo **visible sobre la criatura** (una cadena, un cable o un candado) que muestra la atadura. Resolver el puzzle la corta.
- **b)** Un **terminal** en la sala que la controla; se apaga y listo.
- **c)** Nada visible: se libera sola al resolver.

★ **a)**: la atadura es lo que se **lee con el Scanner** (W0) y da pistas. Lo común a todas ayuda a aprender: «si algo está atado a NULL, hay que cortar la atadura».
**Decisión:** **Respondida (Arturo, 2026-12-23):** mezcla de a) y b). Atadura visible sobre la criatura **y** una terminal en la sala; al entrar NULL, pasa de la terminal al jefe y sus **ojos toman el color de NULL** (rojo sangre u otro a elegir). [D-197](../07-audit/decision-log.md#d-197)

### G-2. ¿Qué le hace la patada a una criatura de compuerta (guardián o puzzle)?
- **a)** **Nada** (inmune), con una señal clara de «protegida». 
- **b) ★** La **empuja o frena** un instante, sin daño.
- **c)** La daña, pero **se regenera** ([D-064](../07-audit/decision-log.md#d-064)).

★ **b)**: se siente que algo pasa y se aprende que no alcanza. Con **a)** alguien puede patear cinco minutos sin entender.
**Decisión:** **Respondida:** la patada **aparta**: si la empuja hacia atrás, **vuelve a su puesto**, o **ataca** al jugador y **vuelve a su puesto**; no la daña ni la libera. [D-197](../07-audit/decision-log.md#d-197)

### G-3. Pista cuando el jugador no encuentra la solución
Sin una pista, una compuerta puede dejar a alguien trabado ([game-breaking-risks](../07-audit/game-breaking-risks.md)).
- **a) ★** El **Scanner** (W0) muestra la atadura y una propiedad sospechosa.
- **b)** NAVI dice algo tras varios intentos.
- **c)** Ambas, en dos niveles: Scanner siempre, NAVI solo si lleva rato.

**Decisión:** **Respondida en parte:** c) en dos niveles (Scanner siempre; NAVI tras **más intentos**, con **consejos modulares**: tips de web, curiosidades). **No se fija hasta hacer un análisis previo** → [Q-205](../07-audit/open-questions.md#q-205).

### G-4. ¿Una compuerta resuelta queda abierta?
- **a) ★** **Sí, para siempre** si era de camino; las criaturas de combate vuelven al reiniciar la sala.
- **b)** Se reinicia con la sala, como todo lo demás ([Q-190](../07-audit/open-questions.md#q-190)).
- **c)** Depende: abierta si cuesta mucho, reiniciable si es corta.

**Decisión:** **Confirmada (Arturo y Horacio):** sí. Al perder y volver al santuario, el **puzzle del guardián queda resuelto** y solo se repite la **pelea**; las criaturas comunes reaparecen como siempre (excepción a [D-024](../07-audit/decision-log.md#d-024)). [D-197](../07-audit/decision-log.md#d-197), [Q-208](../07-audit/open-questions.md#q-208).

### G-5. Mundos y niveles de acceso
El código se desbloquea por mundo: Scanner W0, HTML W1, CSS W2, JS W3 ([hacker-mode](../03-systems/hacker-mode.md)). Una compuerta nunca debe pedir una herramienta que el jugador todavía no tiene. ¿Se acepta esto como **regla de diseño** (con una prueba que lo verifique cuando existan las salas)?
- **a) ★** Sí.
- **b)** No: puede haber compuertas «prematuras» a modo de promesa, que se vuelven a visitar.

**Decisión:** **Respondida:** b) se permiten compuertas **prematuras** como promesa para volver más tarde (con `???`). [D-197](../07-audit/decision-log.md#d-197)

### G-6. Recompensa de vencer o liberar
[D-064](../07-audit/decision-log.md#d-064) y [R-44](../07-audit/game-breaking-risks.md#r-44): la primera muerte da Energy. [D-191](../07-audit/decision-log.md#d-191): vencer libera. [Q-203](../07-audit/open-questions.md#q-203): ¿hay botín?
- **a) ★** Se mantiene: **la primera liberación da Energy**, sin otro botín.
- **b)** Ninguna recompensa; lo que se gana es el paso o el aprendizaje.
- **c)** Las de compuerta dan un **dato** (una entrada del Codex) además de abrir el paso.

**Decisión:** **Respondida:** a) y c): la **primera liberación** da Energy y **un dato del Codex**. El balance de Energy se ajusta cuando se mida lo que necesita el jugador al reiniciar el nivel. [D-197](../07-audit/decision-log.md#d-197)

### G-7. Quién hace qué
Cada criatura de compuerta o mixta necesita **las dos partes**: el mundo (cuerpo, física, arte; Arturo) y el puzzle de código (Hacker Mode, editor; Horacio). Ver [team-plan](../06-production/team-plan.md).
- **a) ★** Se trabaja **de a una criatura** de punta a punta (como pasó con el Esqueleto).
- **b)** Primero las compuertas con código y después los cuerpos.

**Decisión:** **Confirmada (Arturo y Horacio):** **Horacio** = compuertas, terminales y lógica de código; **Arturo** = cuerpos, arte, animaciones y entradas del bestiario. Los **materiales y objetos** se reparten más adelante.

### G-8. ¿Cómo se estudia una criatura?
Hoy el Scanner (W0) muestra ID, tipo, propiedades y estado ([hacker-mode](../03-systems/hacker-mode.md)). Estudiar sería **más que escanear**.
- **a) ★** **Cuatro capas** que se completan **jugando**, cada una con su entrada en el Codex: **aspecto** (verla), **conducta** (observarla: ver su ataque y esquivarlo), **debilidad** (probarla: usarla bien una vez) y **atadura** (cortarla). La entrada completa **enseña su concepto** de HTML, CSS o JS.
- **b)** Un solo escaneo largo mirándola un tiempo.
- **c)** Se completa solo al liberarla.

*Motivo:* **a)** es lo que hace Noita con sus descubrimientos y encaja con la sección **Discoveries** del [Codex](../02-pedagogy/codex.md). Tiene un efecto bueno: quien evita pelear aprende menos de la criatura, y quien la enfrenta aprende más.
**Decisión:** **Respondida:** a) y b): se estudia **jugando** (cuatro capas) **y con un escaneo largo**. [D-197](../07-audit/decision-log.md#d-197)

### G-9. ¿Qué significa «desbloqueada»? ¿Reaparece?
[D-191](../07-audit/decision-log.md#d-191): al liberarla, la criatura vuelve a la web. Arturo quiere que en el nivel siguiente **viva esa especie**.
- **a) ★** Se desbloquea la **especie**: otros individuos (NULL tiene muchas copias de datos) aparecen en niveles siguientes, ya **conocidos** (el Codex trae sus pistas). El individuo liberado queda en _standby_ y se puede **invocar** como aliado ([I-52](../07-audit/ideas.md#i-52)).
- **b)** Reaparece **el mismo individuo**: NULL lo recaptura al empezar el nivel.
- **c)** Solo como aliada: no vuelve como enemiga.

*Motivo:* **a)** respeta D-191 y da las dos cosas que pidió Arturo: ver la especie otra vez y poder **usarla**. **b)** choca con «se libera».
**Decisión:** **Respondida:** a): se desbloquea la **especie**; aparecen **otros individuos** y las especies de niveles anteriores **siguen apareciendo** (se acumulan). [D-197](../07-audit/decision-log.md#d-197)

### G-10. ¿Quiénes son los guardianes?
Los jefes son IAs ([D-191](../07-audit/decision-log.md#d-191)), pero no hay lista.
- **a) ★** **Especies del bestiario en versión grande** (el Gólem guardián, la Hidra guardiana): reaprovecha arte y conceptos, y el guardián **se vence con lo estudiado de las versiones chicas**.
- **b)** **IAs propias con nombre y personalidad**, que no son criaturas del bestiario.
- **c)** Mezcla: algunos de cada tipo.

Y además: **¿cuántos por mundo?** **a) ★** Uno por mundo, que cierra el tramo. **b)** Varios, uno por cada camino.
*Motivo:* **a)** deja claro qué se estudió para qué.
**Decisión:** **Respondida:** *qué son:* b) aplicado a a): **IAs propias con nombre** que toman la **forma grande de una especie** del bestiario (NULL potencia y agranda a un monstruo común). *Cuántos:* b) **varios por mundo, uno por camino**. [D-197](../07-audit/decision-log.md#d-197)

### G-11. ¿Dónde vive el bestiario dentro del Codex?
El Codex tiene Skills, Knowledge, Discoveries, Quests y References ([codex](../02-pedagogy/codex.md)).
- **a) ★** Una **sección nueva «Bestiario»**, con una entrada por criatura y sus cuatro capas. Lo no estudiado se ve como **`???`** ([D-090](../07-audit/decision-log.md#d-090)).
- **b)** Dentro de **Discoveries** (sin sección nueva).
- **c)** Dentro de **Knowledge**, como un concepto más.

*Motivo:* una sección propia deja ver «cuánto me falta» de un vistazo. Es el frente de Horacio (Codex y Hacker Mode): conviene que lo opine.
**Decisión:** **Respondida:** a) sección nueva «Bestiario» con `???`. Confirmada por Horacio. [D-197](../07-audit/decision-log.md#d-197)

### G-12. El generador y el conocimiento
[Level-design](level-design.md) N-1 dice que una plantilla de sala solo se usa si el jugador ya tiene los conceptos que requiere. Las criaturas son un caso más.
- **a) ★** Cada plantilla declara **qué especies pueden aparecer**, y el generador solo usa las **desbloqueadas** (más las de ese mundo). **NULL** ([D-071](../07-audit/decision-log.md#d-071)) elige entre ellas, con tope.
- **b)** Las especies aparecen por mundo, sin importar lo estudiado, y el desbloqueo solo da **ventajas** (pistas, aliados).
- **c)** Mezcla: las del mundo siempre, y las desbloqueadas de mundos anteriores aparecen de visita.

*Motivo:* **a)** hace que estudiar tenga consecuencia. Cuidado con [N-3](level-design.md): siempre hay que garantizar un camino de salida.
**Decisión:** **Respondida:** a). [D-197](../07-audit/decision-log.md#d-197)

### G-13. ¿Se puede **entrar** en una criatura invocada y jugar como ella?
Idea de Arturo (2026-12-23): no solo ayuda; se **entra en ella y se es ese personaje**, como la poción caótica de Noita pero **con control y sin caos** ([I-58](../07-audit/ideas.md#i-58)). El contrato `Intent` de la [arquitectura de IA](../05-technical/enemy-ai-architecture.md) (el cerebro decide, el cuerpo ejecuta) lo permite sin tocar la locomoción: la entrada del jugador pasa a ser su cerebro.
- **a) ★** Sí, como una **segunda forma de jugar**, que se desbloquea al completar sus cuatro capas de estudio (G-8).
- **b)** Solo ayuda ([I-52](../07-audit/ideas.md#i-52)): no se entra.
- **c)** Se entra solo en **momentos o puzzles fijados** por el diseño, no libremente.

*Motivo:* **a)** premia estudiar a fondo («poderoso para usarlo») y cumple lo que diferencia a esto de Noita: la criatura se **elige** y se puede **dejar**.
**Decisión:** **Respondida:** a). Se entra como segunda forma de jugar, desbloqueada con las cuatro capas. [D-197](../07-audit/decision-log.md#d-197)

### G-14. ¿Cómo funciona y qué lo limita?
- **a) ★** Se controla su cuerpo con **sus** capacidades (el Hada vuela y dispara, el Gólem empuja, el Esqueleto lanza huesos), por un **tiempo limitado** que gasta **aguante o Energy** ([D-192](../07-audit/decision-log.md#d-192)). El **cuerpo del jugador queda quieto y vulnerable** donde estaba. Se sale con una tecla o al agotarse el tiempo.
- **b)** Sin tiempo ni costo: es un modo permanente. Riesgo de **modo dios** ([R-15](../07-audit/game-breaking-risks.md#r-15)) y de saltar pruebas ([R-55](../07-audit/game-breaking-risks.md#r-55)).
- **c)** Solo se le dan **órdenes** a la criatura (no se entra): es la idea original de [I-52](../07-audit/ideas.md#i-52).

Y si la criatura **cae** mientras se la controla:
- **a) ★** Se vuelve al propio cuerpo **sin daño**, y la criatura queda en _standby_ un rato antes de poder invocarla otra vez.
- **b)** Se vuelve con **daño leve**.
- **c)** Se pierde la invocación (la especie sigue desbloqueada).

*Motivo:* **a)** limita sin castigar y el cuerpo quieto y vulnerable da tensión. Cuida que nada mate de un golpe ([D-161](../07-audit/decision-log.md#d-161)).
**Decisión:** **Respondida:** a), pero la **moneda no sería Energy** (o no solo): hay que **analizar otra** para que gastarla no sea abusivo → [Q-206](../07-audit/open-questions.md#q-206).

### G-15. ¿Quién se puede ser?
- **a) ★** Solo criaturas **comunes con sus cuatro capas completas**: no guardianes ni jefes.
- **b)** Cualquiera menos los jefes.
- **c)** Cualquiera, incluidos los guardianes.

*Motivo:* **a)** los guardianes tienen que seguir siendo un obstáculo, y las comunes son las que se estudian. **Cuidado con [R-55](../07-audit/game-breaking-risks.md#r-55):** si un puzzle se puede esquivar volando con el Hada, el validador de [level-design](level-design.md) (N-3) tiene que **contarlo** como camino válido o ponerle una barrera. Las **aliadas están fuera de la slice** ([vertical-slice-spec](../06-production/vertical-slice-spec.md)), así que esto es para la versión con generador. Cada especie necesitaría **todas sus animaciones** bajo control del jugador, no solo las de la IA.
**Decisión:** **Respondida, con cambio:** **no se puede ser un jefe**; se puede ser la **versión chica de cualquier monstruo común** (si no, liberarlos no tendría sentido). Entrar quizá requiera que **te infecte un virus como NULL**, solo en casos controlados, **o no** → [Q-207](../07-audit/open-questions.md#q-207).

---

## Fichas: lo que ya está en el juego o en la slice

### Naranjoso (W1+, implementado)
**Hoy:** si te ve, te sigue y te **patea** de cerca (el bestiario y [D-132](../07-audit/decision-log.md#d-132) dicen «muerde» y el código lo llama `BITE`, pero su HTML dice `data-behavior="kick"` y Arturo confirmó que **patea**: hay que corregirlo en la próxima decisión); rueda; se lo elimina a patadas ([D-189](../07-audit/decision-log.md#d-189)). Concepto: presentación vs. comportamiento ([D-004](../07-audit/decision-log.md#d-004)). El bestiario dice que se vence rompiendo su línea de visión o inspeccionándolo (`class="friendly"` pero `data-behavior="kick"`).
**Rango y papel propuesto:** **Común** · **Combate**, con atajo de código en W2.
**Estudiarla:** *Aspecto:* naranjita tierna. *Conducta:* te sigue al verte, patea de cerca y rueda. *Debilidad:* su vista lee presentación ([D-011](../07-audit/decision-log.md#d-011)). *Atadura:* `class="friendly"` contra `data-behavior="kick"`. El Codex enseña **presentación contra comportamiento** ([D-004](../07-audit/decision-log.md#d-004)).
**Al desbloquearla:** es la primera especie que conoce el jugador. Sigue siendo enemigo común, pero ya se la sabe leer. Liberada, podría volver a su viejo oficio de **guiar a quien se pierde** ([bestiario](../01-narrative/bestiary.md), «Antes de la corrupción») como aliada ([I-52](../07-audit/ideas.md#i-52)).
**Cómo se resolvería:**
- Físico: patada, pisotón, esquivarlo saltando ([D-178](../07-audit/decision-log.md#d-178)).
- Código: en W0 y W1 solo **leer** su `data-behavior`; en W2 (CSS Override) **cambiar su apariencia** para que no te reconozca.

**Preguntas:**
- **N-1.** ¿El atajo de código existe? **a) ★** Sí: cambiar `data-behavior` a `friendly` lo calma sin pelear, y queda liberado. **b)** Solo lectura (el inspector revela, sin acción). **c)** No. *Motivo:* desde W2; en W0–W1 solo **b)**.
- **N-2.** ¿Calmarlo y eliminarlo son lo mismo? **a)** Iguales: los dos lo liberan. **b) ★** Calmado no vuelve al reiniciar la sala; eliminado sí. *Motivo:* premia entender sin castigar la patada ([I-53](../07-audit/ideas.md#i-53) queda aparte).
- **N-3.** Su destino y su viñeta siguen en [Q-120](../07-audit/open-questions.md#q-120).

**Decisión (Arturo, 2026-12-27; falta Horacio en lo de CSS/HTML):**
- **N-1** a): el atajo existe. Como cambiar un atributo es nativo de HTML, **hace falta una excusa** de por qué no es trivial: **para usar una etiqueta o un atributo hay que desbloquearlo** y queda en el registro ([I-63](../07-audit/ideas.md#i-63)). Escena propuesta: un Naranjoso **que nunca pudo ser corrompido** (gigante o con cicatrices) agradece la liberación y, antes de abrir el obstáculo, **NAVI pide escanearlo** para saber por qué: su `behavior` es `friendly`, y para leerlo ya hay que haber conseguido el atributo. **Al pasar su `data-behavior` a `friendly` queda ayudando:** no va obligado a la nube, puede **quedarse en esa forma si quiere**. **Por ahora solo el Naranjoso se queda ayudando**, por ser de cuerpo a cuerpo; en las demás especies se verá **caso por caso** si pueden **quedarse sin ayudar** o irse. Excepción a [D-191](../07-audit/decision-log.md#d-191) (liberar = _standby_ en la nube), a registrar al cerrar.
- **N-2** b): calmado no vuelve y eliminado sí. **A pulir:** que el nivel no quede vacío al reiniciar tantas veces; se tiende a lo procedural.
- **N-3** a): cada capa se gana jugando. **Corrección:** el Naranjoso **patea, no muerde**.
- **N-4** a): el Codex enseña **presentación contra comportamiento**. Cómo se descubre: un Naranjoso **contaminado** tiene su `data-behavior` en hostil, y al ver después a un **Naranjoso sin contaminar** con `data-behavior="friendly"`, **el jugador saca el concepto por comparación**.
- **N-5** a): aparece como enemigo conocido y el liberado se invoca. Ideas nuevas de **aliado como llave de metroidvania** → [I-62](../07-audit/ideas.md#i-62).
- **N-6** a): al entrar se es su **versión chica** y se tienen sus poderes **de defensa**; el giro aparta a todos al rodar. Se sale con una tecla o al acabarse el tiempo.
- **N-7** [Q-120](../07-audit/open-questions.md#q-120) **queda abierta**: faltan los mapas diseñados para decidir destinos y huella.
- **N-8** a): conectar `roll_stop` y `blink` al implementar.
- **Idea de nivel** (jefe: Naranjoso gigante preso y horda de chicos) → [I-61](../07-audit/ideas.md#i-61).
**Toca:** Arturo (mundo), Horacio (el atajo con CSS en W2).

### Mímico (W0+, implementado)
**Hoy:** parece un cofre y muerde al abrirlo; con varias formas ([D-154](../07-audit/decision-log.md#d-154)); vencido suelta madera y su premio ([D-181](../07-audit/decision-log.md#d-181)). Enseña: **inspeccioná antes de tocar**.
**Rango y papel propuesto:** **Común** · **Mixto** (una trampa que se resuelve mirando).
**Estudiarla:** *Aspecto:* un cofre. *Conducta:* muerde al abrirlo. *Debilidad:* inspeccionar antes de tocar; se patea o se quema. *Atadura:* `data-type="mimic"`. El Codex enseña a **leer atributos antes de actuar**.
**Al desbloquearla:** conocido, el Scanner **lo marca de entrada** en los cofres de niveles siguientes: el susto deja de servir, la lección no. Sus formas nuevas ([D-154](../07-audit/decision-log.md#d-154)) se estudian aparte.
**Cómo se resolvería:**
- El Scanner muestra `data-type="mimic"`; con eso el jugador decide: abrirlo (muerde), patearlo o quemarlo.

**Preguntas:**
- **M-1.** ¿Inspeccionarlo lo deja **inofensivo** o solo avisa? **a) ★** Solo avisa. **b)** Lo deja inofensivo (no muerde) pero sigue siendo un Mímico que se puede patear para el premio. 
- **M-2.** Los Mímicos futuros con otras formas: ¿cada forma cambia **cómo se detecta**? **a) ★** Sí, cada forma una pista distinta. **b)** Siempre el mismo `data-type`.

**Decisión:** ☐ ______________
**Toca:** ya implementado; solo ajusta pistas.

### Esqueleto (W1+, implementado)
**Hoy:** lanza un hueso, se desarma al golpearlo y se rearma; no lastima al tocarlo ([D-180](../07-audit/decision-log.md#d-180), [D-188](../07-audit/decision-log.md#d-188)); la patada cargada saca el cráneo de la pila y, si no lo recupera a tiempo, se pierde en humo violeta ([D-190](../07-audit/decision-log.md#d-190)). Concepto: objeto reconstruido desde sus partes.
**Rango y papel propuesto:** **Común** · **Combate** con giro (el cráneo).
**Estudiarla:** *Aspecto:* huesos. *Conducta:* lanza un hueso con aviso y se rearma. *Debilidad:* el cráneo. *Atadura:* el arreglo de huesos. El Codex enseña **objetos y arreglos**.
**Al desbloquearla:** reaparece en niveles siguientes y quien conoce el truco del cráneo va directo a él. Liberado, un **aliado que lanza huesos** (I-52).
**Cómo se resolvería:**
- Físico: pisotón o patada lo desarma; la cargada rueda el cráneo.
- Código: ninguno por ahora.

**Preguntas:**
- **E-1.** ¿Llevarte el cráneo lo libera **del todo** o solo mientras lo tenés? **a) ★** Del todo. **b)** Solo mientras lo llevás (si lo soltás, vuelve a buscarlo).
- **E-2.** ¿Tiene un atajo de código? Concepto «array de huesos». **a) ★** No. **b)** En W1: un `data-bones` editable (menos huesos, menos peligro).
- **E-3.** [D-064](../07-audit/decision-log.md#d-064) dice que se rearma **0 a 3 veces al azar**. ¿Se mantiene con el cráneo (Q-185)? **a) ★** Sí. **b)** Si hay cráneo en juego, no hace falta el azar. *Motivo:* hasta probarlo.

**Decisión (Arturo, 2026-12-28; Horacio confirma el atajo de E-2, 2026-12-28):**
- **E-1** «depende»: con el cráneo **separado de los huesos** se le puede **quitar vida y romperlo**. Si pasa el tiempo y el cuerpo se levanta, **va a buscar el cráneo o toma otro** si hay más de uno. **Sin cráneo no dispara, porque no ve.** El cráneo podría **rodar o dar saltitos hacia su cuerpo** si no lo pateamos lejos ni lo agarramos. **Duda abierta (E-10):** si se le saca un hueso, ¿lo busca sin límite, queda incompleto y se va desarmando, o los huesos vuelven solos?
- **E-2** a pulir: un `<ul>` con un `<li>` por hueso y uno que sea el cráneo, con **la vida como atributo**, o un atributo editable **«encantado»**; también quitarle varios `<li>`. **Si es muy complejo, basta con vencerlo como en E-1.**
- **E-3** a). **E-4** a), más lo de E-1.
- **E-5** abierta → **análisis de HTML y criaturas** más abajo y [Q-209](../07-audit/open-questions.md#q-209): `array` y objetos son más de JS; para HTML tiene sentido `ul`, `ol` y `li`, o se guarda el Esqueleto para JS y se buscan otras criaturas.
- **E-6** a): **no se queda ayudando** (no se puede pasar a `friendly`); se **invoca** y ayuda, y se puede **ser él**. Ventaja: **no le afecta la falta de oxígeno**, así que pasa mapas de agua. **A resolver:** sin huesos queda sin armas, porque el agua les quita peso.
- **E-7** a), más lo de E-6: una **inmunidad controlada** para pasar niveles difíciles de proyectiles o de agua ([I-62](../07-audit/ideas.md#i-62)).
- **E-8** a). **E-9** a): sigue en [Q-188](../07-audit/open-questions.md#q-188) hasta probar el cráneo.
- **E-10** b): lanzar un hueso **le cuesta un hueso** al Esqueleto, que lo recoge del suelo; si se queda sin huesos, se desarma. **Además**, como todo está encantado, **un hueso suelto puede volver saltando** hacia el cuerpo, aparte de que el Esqueleto vaya a buscarlo.
- **E-5** y [Q-209](../07-audit/open-questions.md#q-209): el análisis de HTML **le sirve a Arturo**; elige la **C**.
**Toca:** Arturo (cráneo rodando, pendiente de [Q-188](../07-audit/open-questions.md#q-188)).

### Hada (después de la slice)
**Hoy:** enemiga voladora a distancia que se cansa ([D-193](../07-audit/decision-log.md#d-193)). Concepto: **por decidir**, y se prueba hasta que se defina el papel del código ([Q-193](../07-audit/open-questions.md#q-193)).
**Rango y papel propuesto:** **Común** (después de la slice) · **Combate**.
**Estudiarla:** *Aspecto:* vuela y brilla. *Conducta:* dos disparos y uno cargado; se cansa y se teletransporta. *Debilidad:* el cansancio, el agua y su verdadero nombre. *Atadura:* su `id`. El Codex enseña **identificadores**.
**Al desbloquearla:** es el caso más claro de **usarla**: liberada, se invoca con la tableta para ayudar ([D-193](../07-audit/decision-log.md#d-193)).
**Cómo se resolvería:**
- Físico: se la derriba cuando baja a descansar (patada o pisotón); se devuelve su proyectil con la patada ([Q-204](../07-audit/open-questions.md#q-204)).
- Código: decir su **verdadero nombre** (leer su `id`) le quita poder; la **sal** (un material nuevo) le corta el paso.

**Preguntas:**
- **H-1.** ¿El nombre verdadero es un atajo real? **a) ★** Sí: su `id` se lee con el inspector y editarlo la libera. **b)** Solo una pista narrativa. *Motivo:* es lo más fácil de dar.
- **H-2.** ¿Se agrega la **sal** como material? **a)** Sí, un grano nuevo. **b) ★** Todavía no. *Motivo:* hasta que exista el taller de mezclas ([Q-201](../07-audit/open-questions.md#q-201)).
- **H-3.** ¿Qué ilusión hace con sus luces? **a) ★** Un **señuelo** (un falso objeto o una falsa plataforma). **b)** Una **trampa** que lleva al jugador a un peligro. **c)** Invierte los controles un instante (riesgoso). *Motivo:* es legible y se resuelve con el inspector.

**Decisión (Arturo, 2026-12-28; falta Horacio en lo del código):**
- **H-1** a): el atajo existe, pero **hay que encontrar una forma mejor ligada a HTML**: el `img` y su `alt`, o, por ser un ser mágico, **ayudarla a sacarse el atributo que la deja corrupta**. Sujeto a [I-63](../07-audit/ideas.md#i-63) (el atributo hay que desbloquearlo).
- **H-2** b): sin sal por ahora. **Guardar la idea** de que la sal no la deja salir de un **círculo de sal**, o se queda cansada → [I-65](../07-audit/ideas.md#i-65).
- **H-3** a): un señuelo. **Quizá también de enemigos o de ella**, como el doble equipo de Pokémon: **solo el original hace daño y se lo puede apuntar** → [I-64](../07-audit/ideas.md#i-64).
- **H-4** b): enseña **`img` y su `alt`**; sus luces son una imagen falsa.
- **H-5** a): hay que **estudiarla bien antes de implementarla y durante el testeo**.
- **H-6** a): **se queda en el mundo, pero hace la suya**. Su ilusión podría servir al jugador: **poner nuestra imagen para distraer enemigos** y pasar obstáculos de hordas ([I-64](../07-audit/ideas.md#i-64)).
- **H-7** a), con límites: **las espinas la afectan si se cansa**, así que para espinas es mejor el Naranjoso (vive en naranjos con espinas); el Hada sirve para **llegar a lugares altos** y **pasar lagos de ácido**. Los obstáculos pueden tener **dos soluciones** (un monstruo o `div` de cierto material); se la limita con **rotas que achican las espinas**, **enemigos que la cansen si dispara mucho** o un puzzle del Codex ([I-62](../07-audit/ideas.md#i-62)). Se verá al implementar los obstáculos.
- **H-8** a). **H-9** a): al morir se disuelve en la estela de chispas; **liberada**, se queda en el mundo haciendo lo suyo **o se va a otro lado**.
**Toca:** Arturo (vuelo y teletransporte), Horacio (el `id`).

---

## Fichas de W1

### Zombie (W1+, de la primera versión jugable, sin implementar)
**Hoy:** te persigue, se levanta de nuevo e **infecta** ([D-063](../07-audit/decision-log.md#d-063)); se rearma 0 a 3 veces al azar y se termina «terminando el proceso» ([D-064](../07-audit/decision-log.md#d-064)). Concepto: código muerto / procesos zombie.
**Rango y papel propuesto:** **Común** · **Mixto**.
**Estudiarla:** *Aspecto:* un muerto. *Conducta:* persigue, infecta y se levanta. *Debilidad:* terminar su proceso. *Atadura:* su identificador de proceso (`pid`). El Codex enseña **procesos y código muerto**.
**Al desbloquearla:** conocido, se lo termina de un paso; en niveles siguientes viene **en grupos o con variantes** que exigen lo aprendido. Como aliado: sin decidir (infecta).
**Cómo se resolvería:**
- Físico: la patada lo derriba, pero se vuelve a levantar.
- Código: un **identificador de proceso** visible (un número que se lee con el Scanner) que se borra para terminarlo.

**Preguntas:**
- **Z-1.** ¿Qué es «terminar el proceso» físicamente? **a) ★** Un **nodo con su pid** pegado a él que se borra con HTML. **b)** Un objeto en la sala (un terminal). **c)** Un botón creado con `E`.
- **Z-2.** ¿Qué hace la **infección**? **a) ★** Daño leve por un rato (poco a poco). **b)** Resta Energy mientras dure. **c)** Lo segundo, limpiable con agua o una pastilla. *Motivo:* para empezar. Revisar [viruses](../03-systems/viruses.md): ¿es lo mismo que un virus?
- **Z-3.** ¿Se levanta solo 0–3 veces (D-064) o hasta que se termina el proceso? **a)** 0–3 al azar. **b) ★** Siempre, hasta terminarlo. *Motivo:* así el código no es opcional en esta criatura, que es mixta.

**Decisión:** ☐ ______________
**Toca:** Arturo (cuerpo, arte, IA), Horacio (el nodo y su borrado).

### Gólem (W1–W3)
**Hoy:** bloque gigante que avanza, con una palabra en la frente (`"alive"`); quitar una letra lo desactiva.
**Rango y papel propuesto:** **Guardián** (W1) · **Compuerta grande**; una versión chica puede ser común.
**Estudiarla:** *Aspecto:* un bloque con una palabra. *Conducta:* avanza y empuja. *Debilidad:* la patada no lo daña. *Atadura:* la palabra de la frente. El Codex enseña **texto y atributos**.
**Al desbloquearla:** aparecen **gólems chicos** como enemigos comunes cuyo puzzle ya se sabe resolver, y el desactivado queda como **bloque pesado** reutilizable ([D-189](../07-audit/decision-log.md#d-189)).
**Cómo se resolvería:**
- Físico: la patada lo **empuja**, no lo daña; el Gólem avanza hacia el jugador y empuja cosas (se cruza con empujar y agarrar, [D-189](../07-audit/decision-log.md#d-189)).
- Código: leer la palabra de la frente y **cambiar un carácter** (`alive` → `alie`). Se corta la atadura y queda como **bloque inerte**.

**Preguntas:**
- **GO-1.** ¿Qué queda al desactivarlo? **a) ★** Un **bloque pesado** que se puede empujar (un recurso de puzzle: tapón, puente, peso para una placa). **b)** Se disuelve. **c)** Un cadáver de piedra inmóvil.
- **GO-2.** ¿La palabra se lee a simple vista o solo con el Scanner? **a) ★** A simple vista, para que se vea el puzzle. **b)** Solo con el Scanner. *Motivo:* (es un puzzle de lectura; el Scanner confirma).
- **GO-3.** ¿Cuándo aparece? **a) ★** W1 con HTML (editar el texto). **b)** W3, más enredado (la palabra se arma con JS).

**Decisión:** ☐ ______________
**Toca:** Arturo (el bloque y su empuje), Horacio (editar la palabra).

### Momia (W1)
**Hoy:** envuelta en capas (`div` dentro de `div`); se desenvuelve hasta el núcleo. Concepto: código legado.
**Rango y papel propuesto:** **Común** · **Mixto**.
**Estudiarla:** *Aspecto:* envuelta en capas. *Conducta:* lenta, protegida. *Debilidad:* las capas de afuera caen a golpes. *Atadura:* el anidado. El Codex enseña **anidar elementos**.
**Al desbloquearla:** reaparece con **más capas**: la misma criatura sube de dificultad sin criatura nueva.
**Cómo se resolvería:**
- Físico: cada patada saca una capa de afuera.
- Código: el núcleo queda protegido por un nivel de anidado que se **desenvuelve con HTML** (borrar un `div` envolvente).

**Preguntas:**
- **MO-1.** ¿Cuántas capas? **a) ★** Tres (patada, patada, HTML). **b)** Variable por sala.
- **MO-2.** ¿Qué hay en el núcleo? **a) ★** Una criatura frágil que se libera. **b)** Un **dato o llave** que abre un paso. **c)** Las dos. *Motivo:* sola, para que sea criatura y no cofre.
- **MO-3.** ¿Es lenta como dice el bestiario? **a) ★** Sí, camina lento. **b)** Quieta, como una compuerta.

**Decisión:** ☐ ______________
**Toca:** Horacio (desenvolver con HTML), Arturo (capas y arte).

### Minotauro / laberinto (W1)
**Hoy:** pasillos que vuelven al mismo lugar; se corta el ciclo leyendo los `href`.
**Rango y papel propuesto:** **Guardián** de laberinto · **Compuerta**; o puzzle de sala si no tiene cuerpo.
**Estudiarla:** *Aspecto:* pasillos iguales. *Conducta:* te devuelve al principio. *Debilidad:* ninguna física. *Atadura:* los `href` en ciclo. El Codex enseña **enlaces**.
**Al desbloquearla:** el generador usa **ciclos más largos** en laberintos de niveles siguientes.
**Cómo se resolvería:**
- Físico: no sirve; el camino físico da vueltas.
- Código: las puertas llevan un `href` visible; hay que **romper el ciclo** cambiando el destino de una.

**Preguntas:**
- **MI-1.** ¿Hay una **criatura** que lo vigile o es solo la sala? **a) ★** Solo la sala. **b)** Un guardián (el minotauro) que patrulla el laberinto y te persigue hasta que cortás el ciclo.
- **MI-2.** ¿Cómo se ve el ciclo? **a)** El mismo pasillo repetido (cámara que no avanza). **b) ★** Un indicador de «ya pasaste por acá». *Motivo:* más fácil de armar.

**Decisión:** ☐ ______________
**Toca:** Arturo (diseño de la sala), Horacio (`href` editable).

### Doppelgänger (W1–W4)
**Hoy:** una copia exacta de un objeto o de vos que hace lo contrario; se distinguen por el `id`.
**Rango y papel propuesto:** **Común** · **Puzzle de sala**.
**Estudiarla:** *Aspecto:* igual al original. *Conducta:* hace lo contrario. *Debilidad:* ninguna física. *Atadura:* el `id`. El Codex enseña **identificadores únicos**.
**Al desbloquearla:** aparece como **copias de objetos reales** en salas futuras; en W4, como copia del jugador.
**Cómo se resolvería:**
- Físico: no sirve; se ven iguales.
- Código: inspeccionar el `id` de los dos y quedarse con el real.

**Preguntas:**
- **D-1.** En W1, ¿es una criatura o un **puzzle de objetos** (dos plataformas iguales, una falsa)? **a) ★** Puzzle de objetos en W1 y criatura solo en W4. **b)** Criatura desde W1.
- **D-2.** ¿Qué pasa si te quedás con el equivocado? **a) ★** La falsa se rompe y caés (un costo leve). **b)** Sigue habiendo dos. 
- **D-3.** ¿La copia «de vos» es la **Sombra** ([ficha](#sombra-w3))? **a)** Son la misma criatura. **b) ★** Distintas: la Sombra imita con retraso, el Doppelgänger hace lo contrario.

**Decisión:** ☐ ______________
**Toca:** Horacio (inspeccionar `id`), Arturo (el cuerpo de la copia).

---

## Fichas de W2

### Fantasma (W2)
**Hoy:** invisible pero sólido o dañino; se ve solo en Hacker Mode; se revela con CSS (`visibility`/`opacity`).
**Rango y papel propuesto:** **Común** · **Mixto**.
**Estudiarla:** *Aspecto:* invisible (se ve en Hacker Mode). *Conducta:* sólido o dañino. *Debilidad:* una vez revelado, la patada. *Atadura:* `opacity` y `visibility`. El Codex enseña **presentación y visibilidad**.
**Al desbloquearla:** el Scanner ya **lo delata** en niveles siguientes: una pista desbloqueada.
**Cómo se resolvería:**
- Físico: invisible, la patada lo atraviesa; revelado, se lo golpea.
- Código: **revelarlo** poniendo `opacity: 1` y `visibility: visible`; de ahí en más es un combate.

**Preguntas:**
- **F-1.** ¿El Scanner (W0) lo muestra aunque no haya CSS? **a) ★** Sí, con un contorno tenue (pista). **b)** No: hace falta CSS.
- **F-2.** Una vez revelado, ¿se vence a patadas o es compuerta? **a) ★** Combate normal. **b)** Compuerta: revelarlo basta, queda quieto.
- **F-3.** ¿Atraviesa las paredes (la [arquitectura de IA](../05-technical/enemy-ai-architecture.md) lo lista como «atraviesa»)? **a)** Sí. **b) ★** No: lo vuelve más simple y justo. *Motivo:* al principio (ver [enemy-ai-architecture](../05-technical/enemy-ai-architecture.md)).

**Decisión:** ☐ ______________
**Toca:** Horacio (CSS), Arturo (la capacidad de atravesar, si se elige).

---

## Fichas de W3

### Poltergeist (W3)
**Hoy:** puertas que se cierran y plataformas que se mueven solas; se quita el listener que nadie registró.
**Rango y papel propuesto:** **Común** · **Puzzle de sala** (un fenómeno).
**Estudiarla:** *Aspecto:* una chispa. *Conducta:* mueve objetos solo. *Debilidad:* ninguna física. *Atadura:* un `listener` huérfano. El Codex enseña **eventos**.
**Al desbloquearla:** su foco ya aparece **marcado** en salas futuras.
**Cómo se resolvería:**
- Físico: no hay a quién patear.
- Código: encontrar el `listener` fantasma con JS y quitarlo.

**Preguntas:**
- **P-1.** ¿Tiene cuerpo? **a) ★** No: es un **foco visible** (una chispa) en el objeto que mueve. **b)** Una criatura que flota y se ve.
- **P-2.** ¿Hace daño? **a) ★** No, solo molesta (cierra puertas). **b)** Sí, con objetos lanzados.

**Decisión:** ☐ ______________
**Toca:** Horacio (listeners y JS).

### Vampiro (W3)
**Hoy:** drena **Energy o Memory** mientras está cerca; se libera cerrando lo que dejó abierto.
**Rango y papel propuesto:** **Común** · **Mixto**.
**Estudiarla:** *Aspecto:* pálido. *Conducta:* drena cerca. *Debilidad:* la patada lo aleja. *Atadura:* las referencias abiertas. El Codex enseña **memoria**.
**Al desbloquearla:** reaparece como amenaza para quien deja scripts abiertos.
**Cómo se resolvería:**
- Físico: la patada lo **aleja**, pero vuelve.
- Código: «fuga de memoria»: cerrar las referencias abiertas (objetos de la sala) para que no tenga de qué drenar.

**Preguntas:**
- **V-1.** ¿Qué drena? **a)** **Energy** (toca el contrato de Horacio). **b) ★** **Memory** (los scripts activos; ver [resources](../03-systems/resources.md)). *Motivo:* es el recurso del código y encaja con el concepto.
- **V-2.** ¿Qué son las «referencias abiertas»? **a)** Objetos de la sala marcados (ventanas, grifos). **b) ★** Scripts del propio jugador sin cerrar. *Motivo:* castiga el desorden y enseña.
- **V-3.** ¿Cuánto drena? Nunca debe dejar al jugador sin salida ([Q-155](../07-audit/open-questions.md#q-155)). **a) ★** Tope: hasta cero, sin matar.

**Decisión:** ☐ ______________
**Toca:** Horacio (Memory y scripts), Arturo (la criatura).

### Hidra (W3)
**Hoy:** cada golpe la duplica; hay que agregar el **caso base**.
**Rango y papel propuesto:** **Guardián** (W3) · **Compuerta grande**.
**Estudiarla:** *Aspecto:* varias cabezas. *Conducta:* cada golpe la duplica. *Debilidad:* ninguna física (empeora). *Atadura:* la recursión sin caso base. El Codex enseña **recursión**.
**Al desbloquearla:** como guardiana, al liberarla abre el paso; sus **cabezas sueltas** quedan como enemigo común conocido.
**Cómo se resolvería:**
- Físico: cada patada crea una cabeza más (hay que ponerle **tope**).
- Código: leer la «función» que la repite y **agregar la condición de corte**.

**Preguntas:**
- **HY-1.** ¿Tope de cabezas? **a) ★** 4 como máximo. **b)** 8. Cuida el rendimiento y que no se vuelva injusta ([K-03](../06-production/s1-simulation-plan.md#mucho-material)).
- **HY-2.** ¿Cómo se ve el caso base? **a) ★** Un contador (`depth`) visible que se pone en 0. **b)** Una condición `if` en un panel.
- **HY-3.** ¿Se puede reiniciar sin morir? **a) ★** Sí, saliendo y volviendo a la sala.

**Decisión:** ☐ ______________
**Toca:** Horacio (JS y condición), Arturo (cabezas y tope).

### Medusa (W3)
**Hoy:** si te mira, congela objetos o te inmoviliza un instante.
**Rango y papel propuesto:** **Guardián** (W3) · **Compuerta grande**.
**Estudiarla:** *Aspecto:* ojos. *Conducta:* congela lo que mira. *Debilidad:* romper la línea de visión. *Atadura:* un estado congelado. El Codex enseña **estado e inmutabilidad**.
**Al desbloquearla:** liberada, su mirada puede **congelar enemigos** como aliada (I-52).
**Cómo se resolvería:**
- Físico: **romper la línea de visión** con un muro, arena o agua.
- Código: trabajar con una **copia** del objeto congelado (`Object.freeze` sobre el original, no sobre la copia) para pasar.

**Preguntas:**
- **ME-1.** ¿Congela al jugador o solo objetos? **a) ★** Solo objetos y plataformas. **b)** Al jugador, un instante, con aviso (puede frustrar).
- **ME-2.** ¿La solución física es **definitiva** o solo esquiva? **a) ★** Esquiva: sigue ahí. **b)** Definitiva si la tapás con material. *Motivo:* así el código es la salida limpia.

**Decisión:** ☐ ______________
**Toca:** Arturo (línea de visión), Horacio (copias y estados).

### Licántropo (W3)
**Hoy:** inofensivo hasta que se cumple una condición (`if (luz < 10)`) y entonces se transforma.
**Rango y papel propuesto:** **Común** · **Mixto**.
**Estudiarla:** *Aspecto:* normal. *Conducta:* se transforma si se cumple algo. *Debilidad:* evitar la condición. *Atadura:* el `if`. El Codex enseña **condicionales**.
**Al desbloquearla:** conocido, el jugador **provoca** la transformación a propósito, por ejemplo para que rompa una pared.
**Cómo se resolvería:**
- Físico: si se transforma, es un combate duro.
- Código: **leer la condición** y evitar que se cumpla (mantener la luz).

**Preguntas:**
- **L-1.** ¿La condición usa la **luz** del `light-btn` de Horacio? **a) ★** Sí, es la misma luz. **b)** Otra variable (hora, temperatura).
- **L-2.** ¿Se puede **aprovechar** la transformación? **a) ★** Sí: transformado, rompe una pared. **b)** No.
- **L-3.** ¿Cómo se ve la condición? **a)** Un panel con el `if` legible. **b) ★** En su `data-` con el Scanner. *Motivo:* en W1–W2 se lee en el Scanner; en W3 se pasa al panel (**a**).

**Decisión:** ☐ ______________
**Toca:** Horacio (la luz y la condición), Arturo (la transformación).

### Sombra (W3)
**Hoy:** repite tus movimientos de hace unos segundos; se la lleva a una trampa usando su retraso.
**Rango y papel propuesto:** **Común** · **Puzzle de sala** (físico).
**Estudiarla:** *Aspecto:* tu silueta. *Conducta:* repite tus pasos con retraso. *Debilidad:* una trampa. *Atadura:* el historial. El Codex enseña **arreglos e historial**.
**Al desbloquearla:** reaparece como **mecanismo de puzzle**: se la usa para pisar placas lejanas.
**Cómo se resolvería:**
- Físico: la guiás con tu propio recorrido hasta una **placa** o una trampa.
- Código: **cambiar el retraso** del historial (`delay`).

**Preguntas:**
- **S-1.** ¿Daña por contacto? **a) ★** No: bloquea (ocupa lugares y botones). **b)** Sí.
- **S-2.** ¿El código es obligatorio? **a) ★** No: se resuelve moviéndote. **b)** Sí en algunas salas.

**Decisión:** ☐ ______________
**Toca:** Arturo (grabar y reproducir recorridos), Horacio (el retraso editable).

### Enjambre (W3)
**Hoy:** cientos de bichitos que salen de un nodo sin parar; se corta el loop que los genera.
**Rango y papel propuesto:** **Común** · **Puzzle de sala**.
**Estudiarla:** *Aspecto:* bichitos. *Conducta:* salen sin parar de un nodo. *Debilidad:* ninguna física (son infinitos). *Atadura:* el bucle. El Codex enseña **bucles**.
**Al desbloquearla:** su nodo generador **ya se marca** en salas futuras.
**Cómo se resolvería:**
- Físico: cada bicho cae de un golpe, pero **el nodo sigue emitiendo**: es inútil.
- Código: leer el `loop` del generador y **cortarlo**.

**Preguntas:**
- **EN-1.** ¿Cuántos a la vez? **a) ★** Tope de 20. **b)** 50. Cuida el rendimiento ([K-03](../06-production/s1-simulation-plan.md#mucho-material)).
- **EN-2.** ¿Se parece a un virus de [viruses](../03-systems/viruses.md) (Loop Worm, Tag Eater)? **a)** Son lo mismo: el Enjambre es el virus «visible». **b) ★** Distintos. *Motivo:* el virus es de red y el Enjambre es una criatura.
- **EN-3.** ¿Daña? **a) ★** Picada leve de ¼ de corazón.

**Decisión:** ☐ ______________
**Toca:** Arturo (emisión y tope), Horacio (el loop).

### Kraken (W3)
**Hoy:** tentáculos que aparecen con retraso desde el agua; se predice el `setTimeout`.
**Rango y papel propuesto:** **Guardián** de agua (W3) · **Combate** con código opcional.
**Estudiarla:** *Aspecto:* tentáculos. *Conducta:* aparecen con retraso. *Debilidad:* el patrón. *Atadura:* un temporizador. El Codex enseña **tiempos y eventos asíncronos**.
**Al desbloquearla:** como guardián de un tramo con agua; liberado, el agua queda **navegable**.
**Cómo se resolvería:**
- Físico: aprender el patrón y esquivarlo; pisar o patear un tentáculo.
- Código: ver el temporizador (un contador al inspeccionar) y **adelantarse** al ritmo; o editarlo para frenarlo.

**Preguntas:**
- **K-1.** ¿Es un **jefe**? **a)** Sí: dura varias rondas. **b) ★** No: es un peligro de una sala con agua. *Motivo:* hasta que se hablen los jefes.
- **K-2.** ¿Qué agua necesita? Hoy el agua es simulación ([D-175](../07-audit/decision-log.md#d-175)). **a) ★** Una sala con un estanque grande. 
- **K-3.** ¿Cuánto daño hace un tentáculo? **a) ★** ½ corazón, con aviso largo.

**Decisión:** ☐ ______________
**Toca:** Arturo (agua y tentáculos), Horacio (temporizador visible).

---

## Análisis: qué criaturas enseñan HTML

Lo pidió Arturo al contestar E-5. El [currículo de HTML](../02-pedagogy/curriculum-html.md) tiene diez conceptos y el bestiario cubre solo algunos. **Todo es `PROPUESTA`**; las criaturas nuevas son ideas de nombre, no decisiones. Decide [Q-209](../07-audit/open-questions.md#q-209).

| Concepto de HTML | Quién lo enseña hoy | Propuesta |
|---|---|---|
| Atributos (`class`, `id`, `data-*`) | Naranjoso, Mímico, Doppelgänger | Ya cubierto |
| `a` y `href` | Minotauro / laberinto (W1) | Ya cubierto |
| `div` y anidado | Momia (W1) | Ya cubierto; `section` puede ir con ella |
| `h1` y `p` (texto) | Gólem (la palabra de la frente) | Cubierto a medias |
| `ul`, `ol` y `li` | Nadie | **Esqueleto en W1**: una lista de partes donde un `li` es el cráneo. El `array` queda para JS: la **Sombra** (W3) ya enseña arreglos, o un Esqueleto avanzado |
| `button`, `img`, `input`, `label`, `form` | Nadie | Criaturas nuevas: ideas de nombre, por ejemplo un **tanque** que se carga y dispara al enviar un `form`, o una criatura **eléctrica** que descarga si el `input` no es del tipo esperado (`type`), o el **gusano** de [I-45](../07-audit/ideas.md#i-45) como `ol` (una secuencia ordenada de segmentos) |
| `img` y el Hada | Hada: concepto sin decidir ([Q-193](../07-audit/open-questions.md#q-193)) | Si el Hada es «la luz que engaña», puede ser el `img` falso |

*Por qué el Esqueleto como `ul`:* aparece en **W1, el mundo de HTML**, y su concepto actual («una lista de partes») es una lista. Pasarlo a JS lo adelantaría a un mundo que todavía no tiene JS.

---

## Cosas que quedan afuera de este taller

- **La lista de jefes e IAs.** D-191 dice que los jefes son IAs. G-10 decide **qué son** (especies grandes o IAs propias), pero **quiénes y cómo son** se habla aparte.
- **Criaturas de «la familia»** (el conejito, la nube, la mascota, la flor del [bestiario](../01-narrative/bestiary.md)): son ideas y no tienen mundo asignado.
- **Virus** ([viruses](../03-systems/viruses.md)): tienen sus propias familias.

## Después de la sesión

1. Anotar lo decidido en una `D-xx` que **cierre Q-199** y, según lo que salga, [Q-200](../07-audit/open-questions.md#q-200) (qué enseña cada encuentro: las entradas del Codex) y [Q-203](../07-audit/open-questions.md#q-203) (invocar y recursos).
2. Reescribir la columna «Cómo se vence» del [bestiario](../01-narrative/bestiary.md) de las criaturas decididas.
3. Registrar como `Q-xx` lo que haya quedado abierto, y como `I-xx` lo que sea una idea nueva.
4. Revisar contra [game-breaking-risks](../07-audit/game-breaking-risks.md): sobre todo R-15 (modo dios) y que ninguna compuerta deje a nadie trabado.
