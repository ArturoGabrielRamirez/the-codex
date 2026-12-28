# Bestiario de NULL: miedos humanos hechos código

> Estado: `FIRME` como idea ([D-057](../07-audit/decision-log.md#d-057), [D-059](../07-audit/decision-log.md#d-059)) · Primera versión `FIRME` ([D-063](../07-audit/decision-log.md#d-063)) · Resto del catálogo `PROPUESTA`

Público: resoluble desde 15 años, apunta a 20–40 ([D-060](../07-audit/decision-log.md#d-060)). Tono: inquietante, terror moderado, sin gore.

NULL fue entrenado con conocimiento humano, así que sabe **qué nos da miedo**. Sus creaciones toman la forma de criaturas del folclore y de situaciones angustiantes, pero **cada una está construida con un concepto de programación**: para vencerla hay que entender ese concepto.

> Regla de diseño: cada criatura es un **arquetipo genérico** del folclore (zombie, fantasma, hidra…), nunca la versión concreta de una película, libro o juego.

`FIRME` [D-191](../07-audit/decision-log.md#d-191): el mundo digital es la web caída y las criaturas son **datos e IAs que NULL tiene prisioneras**. NULL, al separarse de NAVI, perdió la creatividad y recurre al folclore de internet y de los humanos: de ahí la fantasía y el terror. **No mueren: se liberan**; vencerlas las devuelve a la web (a la nube, en _standby_) y la red se va recuperando. Invocarlas como aliadas ([I-52](../07-audit/ideas.md#i-52)) y los dos finales ([I-53](../07-audit/ideas.md#i-53)) son ideas.

## Criaturas

| Criatura | Miedo humano | Concepto de programación | Qué hace | Cómo se vence | Mundo |
|---|---|---|---|---|---|
| **Zombie** | Los muertos que vuelven; el contagio | **Código muerto** / procesos zombie (término real) | Te persigue; se levanta de nuevo si nadie lo "termina"; **te puede infectar** | Terminar el proceso que lo mantiene vivo | W1+ |
| **Esqueleto** | Los huesos que se rearman | **Objeto reconstruido desde sus partes** (un array de huesos) | Al golpearlo se desarma y quedan los huesos en el suelo; cada cierto tiempo **se rearma** y te vuelve a seguir. No lastima al tocarlo: **lanza un hueso**, de cerca y de lejos, con aviso ([D-180](../07-audit/decision-log.md#d-180), [D-188](../07-audit/decision-log.md#d-188)) | Llevarte un hueso clave (el cráneo) para que no pueda rearmarse | W1+ |
| **Hada** `PROPUESTA` | Las luces que engañan; el pueblo pequeño que no perdona | **`img` y su texto alternativo (`alt`)**: sus luces son una imagen falsa ([D-199](../07-audit/decision-log.md#d-199)) | **Vuela** y no entra en arena ni agua. Mantiene distancia y dispara de a dos o tres proyectiles lentos (¼ de corazón, con aviso); después se cansa, baja o se teletransporta a descansar y vuelve. No lastima al tocarla ([D-193](../07-audit/decision-log.md#d-193)) | Se la derriba cuando se cansa (patada o pisotón). Debilidades del folclore que ya existen en el mundo: el agua; guardadas: sal, hierro, su verdadero nombre | Después de la slice |
| **Fantasma** | Lo invisible que está ahí | `visibility: hidden` / `opacity: 0` | Elemento invisible pero **sólido o dañino**; se ve solo en Hacker Mode | Revelarlo con CSS o esquivarlo usando la inspección | W2 |
| **Poltergeist** | Objetos que se mueven solos | **Listeners huérfanos** / eventos inesperados | Puertas que se cierran, plataformas que se mueven sin causa visible | Encontrar y quitar el listener que nadie registró | W3 |
| **Vampiro** | Lo que te chupa la vida | **Fuga de memoria** (memory leak) | Te drena **Energy** o **Memory** mientras está cerca | Liberar las referencias / cerrar lo que dejó abierto | W3 |
| **Hidra** | Cortás una cabeza y salen dos | **Recursión** sin caso base / fork bomb | Cada golpe la duplica | Agregar el **caso base**: cortar la recursión, no las cabezas | W3 |
| **Gólem** | La criatura animada por una palabra | Una **propiedad/cadena** que la activa | Bloque gigante que avanza; en la frente tiene escrita una palabra (`"alive"`) | **Borrar o cambiar un carácter** de esa palabra (como en el mito: quitar una letra lo desactiva). Conecta con el tema de los typos | W1–W3 |
| **Medusa** | Quedar petrificado | `Object.freeze` / estado congelado | Si te mira, **congela** objetos (o te inmoviliza un instante) | Romper la línea de visión, trabajar con copias, "descongelar" | W3 |
| **Licántropo** | El que cambia al cumplirse algo | **Condicionales** | Inofensivo hasta que se cumple una condición (`if (luz < 10)`); ahí se transforma | Leer su condición y evitar que se cumpla (o aprovecharla) | W3 |
| **Momia** | Lo antiguo envuelto | **Código legado** / anidamiento excesivo | Criatura envuelta en capas (`div` dentro de `div` dentro de `div`) | **Desenvolver** la estructura: quitar capas hasta el núcleo | W1 |
| **Doppelgänger** | Tu doble | **Clonación de nodos** / suplantación | Copia exacta de un objeto (o de vos) que hace lo contrario | Inspeccionar el `id`: los dos se ven igual, pero no son lo mismo | W1–W4 |
| **Sombra** | Algo que te imita | **Arrays / historial** | Repite tus movimientos de hace unos segundos (lee tu historial de inputs) | Usar su retraso: llevarla a una trampa | W3 |
| **Enjambre** | Insectos, plaga | **Loop que genera bugs** (literalmente "bugs") | Cientos de bichitos que salen de un nodo sin parar | Cortar el loop que los genera, no matarlos uno por uno | W3 |
| **Minotauro / laberinto** | Perderse sin salida | **Enlaces circulares** / redirecciones infinitas | Pasillos que vuelven al mismo lugar | Leer los `href` y romper el ciclo | W1 |
| **Mímico** | Lo seguro que no es seguro | Apariencia de cofre, `data-type="mimic"` verificable | Una sola criatura con varias formas ([D-154](../07-audit/decision-log.md#d-154)); en la slice imita un cofre, pero muerde al abrirlo. Vencido a patadas suelta madera y su premio, si tiene; quemado deja humo y ceniza ([D-181](../07-audit/decision-log.md#d-181), [D-182](../07-audit/decision-log.md#d-182)) | Inspeccionar antes de tocar | W0+ |
| **Kraken** | Lo que acecha en lo profundo | **Eventos asíncronos** / timers | Tentáculos que aparecen con retraso desde el agua | Predecir el `setTimeout`: anticipar cuándo sale | W3 |

## Criaturas disfrazadas

> [D-059](../07-audit/decision-log.md#d-059): seres que **no dan miedo** a la vista, pero se transforman. Concepto común: **la presentación no es el comportamiento** ([D-004](../07-audit/decision-log.md#d-004)). Se ven tiernos (CSS), pero su script dice otra cosa (JS).

| Criatura | A la vista | Qué hace | Concepto | Cómo se vence | Mundo |
|---|---|---|---|---|---|
| **Naranjoso** ⭐ | Una **naranjita tierna** | **Si te ve, te empieza a seguir y te patea** | Presentación vs. comportamiento; un listener de "visión" | Romper su línea de visión (su vista lee presentación, [D-011](../07-audit/decision-log.md#d-011)): esconderte o cambiar tu apariencia; inspeccionarlo revela que su `class` dice `friendly` pero `data-behavior="kick"` | W1+ |

> ⭐ **Naranjoso es uno de los personajes originales del juego.** Es obligatorio y su nombre no se cambia ([D-059](../07-audit/decision-log.md#d-059)).

Más ideas para la familia (propuesta): un **conejito** que se vuelve gigante si lo tocás (`transform: scale`), una **nube** que llueve ácido cuando estás debajo, una **mascota** que te sigue y le avisa a NULL dónde estás, una **flor** que se abre y dispara.

### Antes de la corrupción

`FIRME` [D-132](../07-audit/decision-log.md#d-132): Naranjoso era bueno antes de corromperse. Hoy se acerca, persigue y patea al jugador que ve. Conserva `class="friendly"`, pero su comportamiento dice `kick` (corregido en [D-199](../07-audit/decision-log.md#d-199): patea, no muerde). Se lo puede **eliminar a patadas** ([D-189](../07-audit/decision-log.md#d-189)): patearlo mientras rueda le hace daño y lo desvía, y sigue rodando. Qué pasa con su viñeta: [Q-190](../07-audit/open-questions.md#q-190).

`PROPUESTA`: antes se acercaba a quienes se perdían para guiarlos. Una imagen antigua podría mostrar ese mismo gesto y cambiar la lectura del primer encuentro. Su oficio y su destino siguen abiertos ([Q-120](../07-audit/open-questions.md#q-120)).

## Primera versión jugable

> [D-063](../07-audit/decision-log.md#d-063)

| Criatura | Se regenera | Daño especial | Notas |
|---|---|---|---|
| **Mímico** | No | Mordida al querer abrirlo | Enseña: **inspeccioná antes de tocar** |
| **Esqueleto** | Sí, hasta cierto punto | Solo ataque | Se desarma al golpearlo y se rearma cada cierto tiempo |
| **Zombie** | Sí, hasta cierto punto | **Infección** | Distinto del esqueleto |
| **Naranjoso** | No | Patada | Tierna hasta que te ve. Se llama **Naranjoso** también en inglés ([D-067](../07-audit/decision-log.md#d-067)) |

Los valores de daño y vida de cada criatura están en el [health-plan](../06-production/health-plan.md#naranjoso-y-mímico) (fuente canónica).

### Reglas de los regeneradores ([D-064](../07-audit/decision-log.md#d-064))

- Cada individuo se rearma **entre 0 y 3 veces, al azar**: nunca sabés cuántas le quedan.
- Se los puede terminar antes: esqueleto → **llevarse el cráneo**; zombie → **terminar su proceso**.
- Solo la **primera muerte** da Energy ([R-44](../07-audit/game-breaking-risks.md#r-44)).
- Al rearmarse avisan (los huesos tiemblan) para que no sea injusto.

### Infecciones ([D-065](../07-audit/decision-log.md#d-065))

| Regla | Detalle |
|---|---|
| Tipos | Hay varias. Algunas son **temporales** (se van solas) |
| Curables | **Todas** se curan de alguna forma: santuario, antídoto u otra cura propia de cada tipo |
| Mortales | Si **no se tratan, matan**: unas rápido, otras muy lento |
| Zombie | Efecto base: NULL toma de a ratos un poco de tu código (tus `world.*` cuestan más Energy, o un control falla) |
| Morir | Reaparecés **sin infección** |

Salvaguardas (decididas, [D-068](../07-audit/decision-log.md#d-068)): la infección se ve siempre (ícono + etapa), avisa antes de la etapa mortal, y entre el contagio y la muerte siempre hay **una cura alcanzable** (el santuario anterior o un antídoto en el tramo).

## Situaciones de miedo

| Situación | Miedo humano | Concepto / mecánica |
|---|---|---|
| **Oscuridad** | Lo que no se ve | Salas sin luz; Energy para linterna; propiedades que solo se revelan inspeccionando |
| **Las paredes se cierran** | Claustrofobia | Un contenedor que **se achica** por CSS (`width` bajando): arreglar la regla antes de quedar aplastado (el mundo se pausa al editar, [D-007](../07-audit/decision-log.md#d-007)) |
| **El agua sube** | Ahogarse | Simulación de fluidos + reloj: abrir un desagüe, construir hacia arriba |
| **Persecución** | Ser perseguido | Un enemigo que no se puede vencer, solo **escapar** usando el entorno |
| **Te observan** | Ser vigilado | Ojos/cámaras que leen presentación ([D-011](../07-audit/decision-log.md#d-011)): cambiar tu color o esconderte detrás de capas (`z-index`) |
| **Perder el control** | Que tu cuerpo no responda | NULL **invierte o retrasa tus controles** un rato: lo arreglás inspeccionando el "script de input" |
| **La gravedad se da vuelta** | Realidad rota | NULL cambia reglas físicas de una sala; hay que restaurarlas |
| **Estar solo** | Aislamiento | Niveles de contención: NAVI no puede ayudar ([D-048](../07-audit/decision-log.md#d-048)) |
| **Una voz conocida que no es** | Lo inquietante (uncanny) | Suplantación de NAVI ([D-050](../07-audit/decision-log.md#d-050)) |
| **Olvidar** | Perder la memoria | NULL **deforma a la vista y por un rato** entradas de The Codex hasta que repares un nodo cercano; nunca las borra ni lo hace en un Mastery ([D-096](../07-audit/decision-log.md#d-096)) |
| **Cuenta regresiva** | Presión de tiempo | Un `setTimeout` visible que hay que cancelar (`clearTimeout`) |
| **Espejos** | El reflejo que no coincide | Salas espejadas donde la copia tiene una diferencia: encontrarla inspeccionando |

## Cómo NULL elige qué usar

- Por **mundo**: cada criatura aparece cuando el jugador ya tiene el concepto para vencerla (o justo para introducirlo).
- Por estrategias exitosas repetidas, nunca por la frecuencia con que el jugador muere. Tope por tramo y sin adaptación en Mastery ([D-071](../07-audit/decision-log.md#d-071), [D-115](../07-audit/decision-log.md#d-115)).

## Reparación y colaboración ([D-112](../07-audit/decision-log.md#d-112))

Solo las criaturas que exponen un comportamiento reparable admiten esta ruta. La colaboración se limita a la sala y a acciones autorizadas. No sigue al jugador, no completa un Mastery ni permite cobrar por reparar y derrotar al mismo individuo (R-55). El recuerdo de la decisión puede aparecer en el epílogo; la criatura activa no persiste al regenerar el tramo.

`PROPUESTA` para Naranjoso: en W1 se descubre la diferencia entre su clase y su patada. En W2 se aprende a evitar su mirada. En W3 se interpreta su respuesta al ver al jugador. Como alternativa a la hipótesis del guía, en W4 podría recuperar una antigua tarea de transporte de datos. La slice muestra solo W1.

`PROPUESTA` para [The Way Home](../04-content/quests/the-way-home.md): comparar cómo responde NULL al eliminar mediante una corriente, devolver la reacción de guía o evadir por cobertura. Solo la salida consolidada aporta evidencia según las [reglas de observación](null.md#observaciones-del-archivo). No se aplica a la primera compuerta ni decide el destino definitivo de Naranjoso.
