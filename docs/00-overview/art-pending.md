# Arte pendiente

Lista de lo que falta **dibujar o modelar**, para que se vaya dibujando mientras el código usa **placeholders** ([D-189](../07-audit/decision-log.md#d-189)). Estado: `PROPUESTA` salvo lo que cite una decisión. Reglas de escala, paleta y cantidad de cuadros: [art-style-guide](art-style-guide.md) (jugador ~24–32 px de alto; contorno de 1 px; solo rotar en múltiplos de 90°). Formato: PNG con fondo transparente, una hoja por estado, celdas de tamaño fijo, nombre `entidad_estado.png`.

Cómo leerla: **Hoy** es lo que existe en `crates/codex_world/assets/`; **Falta** es lo que se pide; **Mientras tanto** es el placeholder que usa el código.

## Jugador

Hoy: parado y ciclo de caminar de 4 cuadros (`player.png`, provisorio, 20×32 px).

| Falta | Cuadros sugeridos | Para qué | Mientras tanto | Fuente |
|---|---|---|---|---|
| **Patada simple** | 4–6 | `F` | Destello delante del jugador | [D-015](../07-audit/decision-log.md#d-015), [D-189](../07-audit/decision-log.md#d-189) |
| **Cargando la patada** (mantener `F`) | 2–4 en bucle | Se ve que se está cargando | El mismo cuadro parado, con una barrita | [D-189](../07-audit/decision-log.md#d-189) |
| **Patada cargada** | 4–8 | Suelta lo cargado; empuja más | El destello, más grande | [D-189](../07-audit/decision-log.md#d-189) |
| **Empujar** (caminar contra algo) | 4–6 en bucle | Empujar cajas | El ciclo de caminar | [D-189](../07-audit/decision-log.md#d-189) |
| **Agarrar** y **llevar** (objeto delante) | 2–4 + bucle de caminar cargando | `E` | El ciclo de caminar | [D-189](../07-audit/decision-log.md#d-189) |
| **Soltar** | 2–3 | `E` otra vez | Sin animación | [D-185](../07-audit/decision-log.md#d-185) |
| **Arrojar** | 3–5 | Más adelante | — | [I-51](../07-audit/ideas.md#i-51) |
| Saltar y caer | 1–3 cada uno | Hoy no hay | El cuadro parado | [art-style-guide](art-style-guide.md) |
| Golpe recibido, muerte, descansar | 2–4 / 4–8 / 4–6 | Ya previstos | — | [art-style-guide](art-style-guide.md), [D-104](../07-audit/decision-log.md#d-104) |

## NAVI

Hoy: en el globo, una cara de píxeles de 8×8 armada por código (`crates/codex_navi/src/portrait.rs`).

| Falta | Cuadros sugeridos | Para qué | Mientras tanto | Fuente |
|---|---|---|---|---|
| **Retrato** en cinco estados, de incompleto a completo | 1 por estado | Se completa con cada letra del nombre | La cara armada por código | [D-198](../07-audit/decision-log.md#d-198), [D-069](../07-audit/decision-log.md#d-069) |

## Esqueleto

Hoy: parado, caminar, desarmarse (`crumbling`), pila de huesos, despertar, lanzar hueso y el hueso en vuelo.

**Ya copiadas del pack original** (`Sprite Pack 6/3 - Skeleton`, CC0; en `crates/codex_world/assets/skeleton/`). **Conectadas:** `jumping` (en el aire), `landed` (2: aterriza), `hurt` (2: golpe recibido en los primeros 0,3 s), `twitching` (4: reposo inquieto, cada 6 s), `standing_wakeup` (3: se sobresalta al verte) y `limping` (6: camina cojeando con 2 huesos o menos). **Sin conectar:** `preparing_jump` (3: se agacha; espera a que el Esqueleto salte) e `inactive` (1: dormido en la sala). **Provisorio:** el hueso suelto en el suelo usa el mismo dibujo del hueso que vuela, sin uno propio acostado. Con las tres del salto alcanza para cuando el Esqueleto salte ([Q-183](../07-audit/open-questions.md#q-183)); el Hada y el Pingüino del pack están copiados en `assets/fairy/` y `assets/penguin/` (9 y 16 hojas), sin conectar: ver [I-54](../07-audit/ideas.md#i-54). Naranjoso: `Blink` y `Roll_Stop` siguen sin conectar ([I-47](../07-audit/ideas.md#i-47)).

| Falta | Cuadros sugeridos | Para qué | Mientras tanto | Fuente |
|---|---|---|---|---|
| **Golpe de patada** (se desarma) | 2–4 | Desarmarse al patearlo | Usa el desarmarse de pisarlo | [D-189](../07-audit/decision-log.md#d-189) |
| **Cabeza sola** (calavera) | 1 + 4–6 rodando | Si la patada cargada la saca de la pila | — | [Q-188](../07-audit/open-questions.md#q-188) |
| **Pila sin cabeza** | 1 | Lo que queda al rodar la cabeza fuera | La pila de siempre | [D-190](../07-audit/decision-log.md#d-190), [Q-185](../07-audit/open-questions.md#q-185) |
| **Humo violeta oscuro** | 6–8 | La cabeza (o el Esqueleto) pierde el «hechizo» y se disipa | Un destello violeta | [D-190](../07-audit/decision-log.md#d-190) |
| **Manotazo** (golpe de cerca) | 4–8 | Solo si se decide un golpe cuerpo a cuerpo | — | [I-48](../07-audit/ideas.md#i-48) |

## Grietas de los objetos que se rompen

`PROVISORIO` ([D-200](../07-audit/decision-log.md#d-200)): lo que se rompe a patadas (el `div` de madera, la caja grande, el bloque débil) hoy **se oscurece** a medida que recibe golpes. Falta el dibujo de las **grietas**: un cuadro por golpe recibido (uno antes de romperse en el `div`, dos en la caja grande) y los trozos que saltan al romperse.

## Hada

Ya copiada del pack original (`crates/codex_world/assets/fairy/`, CC0): vuelo parada y avanzando, carga de magia, disparo, proyectil normal y cargado, estela de chispas, golpe recibido (1 cuadro) y parada en el suelo. **No trae muerte** ([D-193](../07-audit/decision-log.md#d-193)).

| Falta | Cuadros sugeridos | Para qué | Mientras tanto |
|---|---|---|---|
| **Teletransporte** (desaparece y aparece) | 4–6 cada uno | Descansa y vuelve a otro lado | La estela de chispas |
| **Caída al cansarse** | 2–3 | Baja a retomar fuerzas | La parada en el suelo |
| **Liberación** (vuelve a la nube) | 5–8 | Al eliminarla | Su golpe (`hurt`) **desintegrándose**, que Arturo edita del pack; sirve de golpe y de muerte hasta que se mejore uno aparte |
| **Estela de chispas común** | 5 | Se reutiliza en lo eléctrico, lo mágico y similares ([D-193](../07-audit/decision-log.md#d-193)) | La del Hada |

## Naranjoso

Hoy: parado, caminar, saltar, caer, golpe recibido (`hurt`), patada, rodar, empezar a rodar, **frenar al terminar de rodar** (`roll_stop`, 3 cuadros) y **parpadear** quieto y sin ver a nadie (`blink`, 2 cuadros). Falta lo de [D-178](../07-audit/decision-log.md#d-178) más:

| Falta | Cuadros sugeridos | Para qué | Mientras tanto | Fuente |
|---|---|---|---|---|
| **Muerte** | 4–8 | Si se lo elimina a patadas. Resuelta con el pack original (`Sprite Pack 6/4 - Orange`, CC0): «Squished» (2 cuadros) ya está en `assets/naranjoso/` y conectada; «Smacked» sirve al salir despedido por una patada. Quedan copiadas sin usar «Blink» (parpadeo, 2 cuadros) y «Roll_Stop» (frenar al rodar, 3 cuadros) | Su dibujo aplastado medio segundo | [D-189](../07-audit/decision-log.md#d-189), [Q-190](../07-audit/open-questions.md#q-190) |
| **Rodando, golpeado** (recibe la patada y sigue) | 2–4 | Patearlo mientras rueda | El cuadro de golpe recibido | [D-189](../07-audit/decision-log.md#d-189) |
| **Aplastado** | 2–4 | Pisotón | — | [I-50](../07-audit/ideas.md#i-50) |
| **Marca de NULL** (ojos negros con pupila de rojo error) | el mismo juego de hojas, con ojos distintos | El Naranjoso **hostil** la lleva y **desaparece al calmarlo** ([D-204](../07-audit/decision-log.md#d-204)) | Ojos normales para el calmado y un tinte rojo en el hostil | [D-203](../07-audit/decision-log.md#d-203) |

## Objetos

Hoy: la caja de madera (`crate.png`, 32×32).

| Falta | Para qué | Mientras tanto | Fuente |
|---|---|---|---|
| **Caja liviana / pesada / inmóvil** (tres aspectos, o uno con marca) | Que se lea qué se empuja fácil, qué cuesta y qué no se mueve | Rectángulos de colores | [D-189](../07-audit/decision-log.md#d-189), [Q-189](../07-audit/open-questions.md#q-189) |
| **Brasero** y **cristal núcleo** | Cosas para empujar en el santuario | Rectángulos | [slice-plan](../06-production/slice-plan.md) (A-PUSH, A-SANC) |
| **Caja rota** (astillas) y **unidad suelta** de madera y de piedra | Lo que suelta al romperse | Rectángulos | [D-181](../07-audit/decision-log.md#d-181) |
| **Frasco** y **bolsa** (vacío y con nivel) | Equipar, tirar y agarrar | Rectángulos de colores | [D-184](../07-audit/decision-log.md#d-184), [D-185](../07-audit/decision-log.md#d-185) |
| **Efectos**: destello de patada, polvo al empujar, impacto | Que se sienta | Un destello simple | [D-189](../07-audit/decision-log.md#d-189) |

## Orden sugerido

1. Patada simple y cargada del jugador, y empujar: son lo que se prueba primero.
2. Agarrar y llevar.
3. Cabeza del Esqueleto y muerte de Naranjoso.
4. Arrojar y lo que pida la física de [I-51](../07-audit/ideas.md#i-51).
