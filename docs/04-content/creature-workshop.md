# Taller de criaturas: cómo se vence cada una

> Estado: `PROPUESTA` para decidir entre Arturo y Horacio, leyéndolo juntos · Responde a [Q-199](../07-audit/open-questions.md#q-199) y alimenta [Q-200](../07-audit/open-questions.md#q-200) y [Q-203](../07-audit/open-questions.md#q-203) · Fuentes: [bestiary](../01-narrative/bestiary.md), [D-191](../07-audit/decision-log.md#d-191), [D-189](../07-audit/decision-log.md#d-189), [D-064](../07-audit/decision-log.md#d-064), [viruses](../03-systems/viruses.md), [I-55](../07-audit/ideas.md#i-55)

## Cómo usar este documento

1. Leer la **Parte 0** (reglas comunes) y decidir `G-1` a `G-7`: son las que dan sentido a todo lo demás.
2. Recorrer las **fichas** por mundo. Cada una trae lo que dice hoy el bestiario, una propuesta de cómo se resolvería, las preguntas con sus opciones y un renglón **Decisión** para anotar lo acordado.
3. **★** marca la opción que recomienda Claude. Todo es `PROPUESTA` hasta que se anote como decisión `D-xx`.
4. Al terminar: una decisión que reúna lo acordado, y reescribir la columna «Cómo se vence» del bestiario solo de las criaturas decididas.

> **Idea de partida (Arturo, 2026-12-23):** muchas criaturas serían **mixtas**, y otras **trabas o compuertas** que se abren al resolver el puzzle. Resolverlo sería **cortar el poder que NULL tiene sobre ella**. Encaja con [D-191](../07-audit/decision-log.md#d-191): las criaturas son datos que NULL tiene cautivos, y vencerlas las **libera**. Ya hay un antecedente: [viruses](../03-systems/viruses.md) separa una familia «Físico» (patadas, caídas, materiales) de una «Red» (código).

## Los tres papeles

| Papel | Qué es | Cómo se vence | Ejemplo hoy |
|---|---|---|---|
| **Combate** | Una pelea de destreza. Lo que se aprende es moverse, esquivar y usar el mundo | Patada, pisotón y, más adelante, armas. El código es un atajo opcional | Naranjoso, Esqueleto |
| **Compuerta** | La criatura **tapa un paso** o un recurso hasta que se resuelve su puzzle. El camino físico no le alcanza | Con código: se **corta el control de NULL** sobre ella y se libera. Al liberarse, el paso se abre | Gólem |
| **Mixto** | Se pelea, pero **para terminarla** hay que resolver algo | La patada la frena o la daña, y el código (o un objeto de la sala) la termina | Zombie |

## Resumen para completar juntos

| Criatura | Mundo | Papel propuesto | Papel acordado |
|---|---|---|---|
| Naranjoso | W1+ (ya está) | Combate, con atajo de código en W2 | |
| Mímico | W0+ (ya está) | Mixto (inspeccionar y elegir) | |
| Esqueleto | W1+ (ya está) | Combate con giro (el cráneo) | |
| Hada | después de la slice | Combate | |
| Zombie | W1+ | Mixto | |
| Gólem | W1–W3 | Compuerta | |
| Momia | W1 | Mixto | |
| Minotauro / laberinto | W1 | Compuerta (de sala) | |
| Doppelgänger | W1–W4 | Compuerta | |
| Fantasma | W2 | Mixto (revelarlo y luego vencerlo) | |
| Poltergeist | W3 | Compuerta (de sala) | |
| Vampiro | W3 | Mixto | |
| Hidra | W3 | Compuerta | |
| Medusa | W3 | Compuerta (paso con línea de visión) | |
| Licántropo | W3 | Mixto | |
| Sombra | W3 | Compuerta física (trampa), con código opcional | |
| Enjambre | W3 | Compuerta | |
| Kraken | W3 | Combate de agua, con código opcional | |

---

## Parte 0: reglas comunes

### G-1. ¿Qué significa «cortar el control de NULL» en pantalla?
Hoy [D-191](../07-audit/decision-log.md#d-191) dice que vencerlas las libera, pero no cómo se ve.
- **a) ★** Algo **visible sobre la criatura** (una cadena, un cable o un candado) que muestra la atadura. Resolver el puzzle la corta.
- **b)** Un **terminal** en la sala que la controla; se apaga y listo.
- **c)** Nada visible: se libera sola al resolver.

★ **a)**: la atadura es lo que se **lee con el Scanner** (W0) y da pistas. Lo común a todas ayuda a aprender: «si algo está atado a NULL, hay que cortar la atadura».
**Decisión:** ☐ ______________

### G-2. ¿Qué le hace la patada a una criatura de compuerta?
- **a)** **Nada** (inmune), con una señal clara de «protegida». 
- **b) ★** La **empuja o frena** un instante, sin daño.
- **c)** La daña, pero **se regenera** ([D-064](../07-audit/decision-log.md#d-064)).

★ **b)**: se siente que algo pasa y se aprende que no alcanza. Con **a)** alguien puede patear cinco minutos sin entender.
**Decisión:** ☐ ______________

### G-3. Pista cuando el jugador no encuentra la solución
Sin una pista, una compuerta puede dejar a alguien trabado ([game-breaking-risks](../07-audit/game-breaking-risks.md)).
- **a) ★** El **Scanner** (W0) muestra la atadura y una propiedad sospechosa.
- **b)** NAVI dice algo tras varios intentos.
- **c)** Ambas, en dos niveles: Scanner siempre, NAVI solo si lleva rato.

**Decisión:** ☐ ______________

### G-4. ¿Una compuerta resuelta queda abierta?
- **a) ★** **Sí, para siempre** si era de camino; las criaturas de combate vuelven al reiniciar la sala.
- **b)** Se reinicia con la sala, como todo lo demás ([Q-190](../07-audit/open-questions.md#q-190)).
- **c)** Depende: abierta si cuesta mucho, reiniciable si es corta.

**Decisión:** ☐ ______________

### G-5. Mundos y niveles de acceso
El código se desbloquea por mundo: Scanner W0, HTML W1, CSS W2, JS W3 ([hacker-mode](../03-systems/hacker-mode.md)). Una compuerta nunca debe pedir una herramienta que el jugador todavía no tiene. ¿Se acepta esto como **regla de diseño** (con una prueba que lo verifique cuando existan las salas)?
- **a) ★** Sí.
- **b)** No: puede haber compuertas «prematuras» a modo de promesa, que se vuelven a visitar.

**Decisión:** ☐ ______________

### G-6. Recompensa de vencer o liberar
[D-064](../07-audit/decision-log.md#d-064) y [R-44](../07-audit/game-breaking-risks.md#r-44): la primera muerte da Energy. [D-191](../07-audit/decision-log.md#d-191): vencer libera. [Q-203](../07-audit/open-questions.md#q-203): ¿hay botín?
- **a) ★** Se mantiene: **la primera liberación da Energy**, sin otro botín.
- **b)** Ninguna recompensa; lo que se gana es el paso o el aprendizaje.
- **c)** Las de compuerta dan un **dato** (una entrada del Codex) además de abrir el paso.

**Decisión:** ☐ ______________

### G-7. Quién hace qué
Cada criatura de compuerta o mixta necesita **las dos partes**: el mundo (cuerpo, física, arte; Arturo) y el puzzle de código (Hacker Mode, editor; Horacio). Ver [team-plan](../06-production/team-plan.md).
- **a) ★** Se trabaja **de a una criatura** de punta a punta (como pasó con el Esqueleto).
- **b)** Primero las compuertas con código y después los cuerpos.

**Decisión:** ☐ ______________

---

## Fichas: lo que ya está en el juego o en la slice

### Naranjoso (W1+, implementado)
**Hoy:** si te ve, te sigue y te muerde; rueda; se lo elimina a patadas ([D-189](../07-audit/decision-log.md#d-189)). Concepto: presentación vs. comportamiento ([D-004](../07-audit/decision-log.md#d-004)). El bestiario dice que se vence rompiendo su línea de visión o inspeccionándolo (`class="friendly"` pero `data-behavior="kick"`).
**Papel propuesto:** **Combate**, con un atajo de código cuando haya CSS.
**Cómo se resolvería:**
- Físico: patada, pisotón, esquivarlo saltando ([D-178](../07-audit/decision-log.md#d-178)).
- Código: en W0 y W1 solo **leer** su `data-behavior`; en W2 (CSS Override) **cambiar su apariencia** para que no te reconozca.

**Preguntas:**
- **N-1.** ¿El atajo de código existe? **a) ★** Sí: cambiar `data-behavior` a `friendly` lo calma sin pelear, y queda liberado. **b)** Solo lectura (el inspector revela, sin acción). **c)** No. *Motivo:* desde W2; en W0–W1 solo **b)**.
- **N-2.** ¿Calmarlo y eliminarlo son lo mismo? **a)** Iguales: los dos lo liberan. **b) ★** Calmado no vuelve al reiniciar la sala; eliminado sí. *Motivo:* premia entender sin castigar la patada ([I-53](../07-audit/ideas.md#i-53) queda aparte).
- **N-3.** Su destino y su viñeta siguen en [Q-120](../07-audit/open-questions.md#q-120).

**Decisión:** ☐ ______________
**Toca:** Arturo (mundo), Horacio (el atajo con CSS en W2).

### Mímico (W0+, implementado)
**Hoy:** parece un cofre y muerde al abrirlo; con varias formas ([D-154](../07-audit/decision-log.md#d-154)); vencido suelta madera y su premio ([D-181](../07-audit/decision-log.md#d-181)). Enseña: **inspeccioná antes de tocar**.
**Papel propuesto:** **Mixto**: una trampa que se resuelve **mirando**.
**Cómo se resolvería:**
- El Scanner muestra `data-type="mimic"`; con eso el jugador decide: abrirlo (muerde), patearlo o quemarlo.

**Preguntas:**
- **M-1.** ¿Inspeccionarlo lo deja **inofensivo** o solo avisa? **a) ★** Solo avisa. **b)** Lo deja inofensivo (no muerde) pero sigue siendo un Mímico que se puede patear para el premio. 
- **M-2.** Los Mímicos futuros con otras formas: ¿cada forma cambia **cómo se detecta**? **a) ★** Sí, cada forma una pista distinta. **b)** Siempre el mismo `data-type`.

**Decisión:** ☐ ______________
**Toca:** ya implementado; solo ajusta pistas.

### Esqueleto (W1+, implementado)
**Hoy:** lanza un hueso, se desarma al golpearlo y se rearma; no lastima al tocarlo ([D-180](../07-audit/decision-log.md#d-180), [D-188](../07-audit/decision-log.md#d-188)); la patada cargada saca el cráneo de la pila y, si no lo recupera a tiempo, se pierde en humo violeta ([D-190](../07-audit/decision-log.md#d-190)). Concepto: objeto reconstruido desde sus partes.
**Papel propuesto:** **Combate con giro**: llevarse el cráneo es la forma de terminarlo.
**Cómo se resolvería:**
- Físico: pisotón o patada lo desarma; la cargada rueda el cráneo.
- Código: ninguno por ahora.

**Preguntas:**
- **E-1.** ¿Llevarte el cráneo lo libera **del todo** o solo mientras lo tenés? **a) ★** Del todo. **b)** Solo mientras lo llevás (si lo soltás, vuelve a buscarlo).
- **E-2.** ¿Tiene un atajo de código? Concepto «array de huesos». **a) ★** No. **b)** En W1: un `data-bones` editable (menos huesos, menos peligro).
- **E-3.** [D-064](../07-audit/decision-log.md#d-064) dice que se rearma **0 a 3 veces al azar**. ¿Se mantiene con el cráneo (Q-185)? **a) ★** Sí. **b)** Si hay cráneo en juego, no hace falta el azar. *Motivo:* hasta probarlo.

**Decisión:** ☐ ______________
**Toca:** Arturo (cráneo rodando, pendiente de [Q-188](../07-audit/open-questions.md#q-188)).

### Hada (después de la slice)
**Hoy:** enemiga voladora a distancia que se cansa ([D-193](../07-audit/decision-log.md#d-193)). Concepto: **por decidir**, y se prueba hasta que se defina el papel del código ([Q-193](../07-audit/open-questions.md#q-193)).
**Papel propuesto:** **Combate**, con una debilidad de folclore como atajo.
**Cómo se resolvería:**
- Físico: se la derriba cuando baja a descansar (patada o pisotón); se devuelve su proyectil con la patada ([Q-204](../07-audit/open-questions.md#q-204)).
- Código: decir su **verdadero nombre** (leer su `id`) le quita poder; la **sal** (un material nuevo) le corta el paso.

**Preguntas:**
- **H-1.** ¿El nombre verdadero es un atajo real? **a) ★** Sí: su `id` se lee con el inspector y editarlo la libera. **b)** Solo una pista narrativa. *Motivo:* es lo más fácil de dar.
- **H-2.** ¿Se agrega la **sal** como material? **a)** Sí, un grano nuevo. **b) ★** Todavía no. *Motivo:* hasta que exista el taller de mezclas ([Q-201](../07-audit/open-questions.md#q-201)).
- **H-3.** ¿Qué ilusión hace con sus luces? **a) ★** Un **señuelo** (un falso objeto o una falsa plataforma). **b)** Una **trampa** que lleva al jugador a un peligro. **c)** Invierte los controles un instante (riesgoso). *Motivo:* es legible y se resuelve con el inspector.

**Decisión:** ☐ ______________
**Toca:** Arturo (vuelo y teletransporte), Horacio (el `id`).

---

## Fichas de W1

### Zombie (W1+, de la primera versión jugable, sin implementar)
**Hoy:** te persigue, se levanta de nuevo e **infecta** ([D-063](../07-audit/decision-log.md#d-063)); se rearma 0 a 3 veces al azar y se termina «terminando el proceso» ([D-064](../07-audit/decision-log.md#d-064)). Concepto: código muerto / procesos zombie.
**Papel propuesto:** **Mixto**: se pelea y se levanta; el código lo termina.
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
**Papel propuesto:** **Compuerta**.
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
**Papel propuesto:** **Mixto**: las capas de afuera caen a golpes; el núcleo pide código.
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
**Papel propuesto:** **Compuerta de sala** (más un fenómeno que una criatura).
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
**Papel propuesto:** **Compuerta**.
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
**Papel propuesto:** **Mixto**: se revela con CSS y después se puede vencer físicamente.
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
**Papel propuesto:** **Compuerta de sala** (un fenómeno más que una criatura con cuerpo).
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
**Papel propuesto:** **Mixto**.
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
**Papel propuesto:** **Compuerta** (golpear empeora).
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
**Papel propuesto:** **Compuerta** de un paso con línea de visión.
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
**Papel propuesto:** **Mixto**.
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
**Papel propuesto:** **Compuerta física** (se resuelve moviéndote), con código opcional.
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
**Papel propuesto:** **Compuerta**.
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
**Papel propuesto:** **Combate de agua**, con código opcional.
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

## Cosas que quedan afuera de este taller

- **Jefes.** D-191 dice que son IAs, pero no hay lista; se habla aparte.
- **Criaturas de «la familia»** (el conejito, la nube, la mascota, la flor del [bestiario](../01-narrative/bestiary.md)): son ideas y no tienen mundo asignado.
- **Virus** ([viruses](../03-systems/viruses.md)): tienen sus propias familias.

## Después de la sesión

1. Anotar lo decidido en una `D-xx` que **cierre Q-199** (y, según lo que salga, [Q-200](../07-audit/open-questions.md#q-200)).
2. Reescribir la columna «Cómo se vence» del [bestiario](../01-narrative/bestiary.md) de las criaturas decididas.
3. Registrar como `Q-xx` lo que haya quedado abierto, y como `I-xx` lo que sea una idea nueva.
4. Revisar contra [game-breaking-risks](../07-audit/game-breaking-risks.md): sobre todo R-15 (modo dios) y que ninguna compuerta deje a nadie trabado.
