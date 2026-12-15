# Especificación de la vertical slice

> Estado: `PROPUESTA` para revisar · Base: [D-081](../07-audit/decision-log.md), [D-082](../07-audit/decision-log.md), [D-093](../07-audit/decision-log.md) · Preguntas: [Q-85](../07-audit/open-questions.md)–[Q-88](../07-audit/open-questions.md)

Dos pantallas: **el final de World 0** y **la primera sala de World 1**. Objetivo: responder **"¿esto es divertido y se entiende?"** antes de construir mundos completos ([mvp-and-vertical-slice](mvp-and-vertical-slice.md)).

Este documento junta todo lo necesario para construirla: controles, mapa, soluciones, diálogos, y el recorte exacto de los borradores técnicos.

## Qué tiene que probar

| # | Pregunta | Cómo se observa |
|---|---|---|
| V-1 | ¿Moverse, saltar y patear se siente bien? | El jugador explora sin frustrarse en la pantalla 1 |
| V-2 | ¿Se entiende que el mundo tiene **capas ocultas**? | Usa el Scanner por su cuenta antes de que NAVI se lo pida dos veces |
| V-3 | ¿Escribir HTML **cambia el mundo** de forma visible? | Reacción del jugador al aparecer su primer botón |
| V-4 | ¿Hay **varias soluciones** reales? | De cada 5 jugadores, aparecen al menos 3 rutas distintas para la pared |
| V-5 | ¿El feedback explica **por qué** algo no funcionó? | Con el botón de `id` equivocado, el jugador entiende el error sin ayuda externa |
| V-6 | ¿Distingue **estructura** de **cosa física**? | Entiende por qué un `<div>` suelto no es plataforma y uno de madera sí ([D-100](../07-audit/decision-log.md)) |
| V-7 | ¿El tono funciona? | NAVI cae simpática; Naranjoso da risa y después nervios |

> La fuente pedía que la slice pruebe "apariencia vs. comportamiento físico" [05 §10]. Sin CSS (llega en World 2) eso no se puede probar acá: V-6 lo reemplaza con "estructura vs. cosa física", la misma lección en versión HTML.

## Controles (propuesta, [Q-85](../07-audit/open-questions.md))

PC primero ([D-014](../07-audit/decision-log.md)): teclado + mouse y joystick.

| Acción | Teclado + mouse | Joystick |
|---|---|---|
| Moverse | `A` / `D` (o flechas) | Stick izquierdo |
| Saltar | `Espacio` | `A` / ✕ |
| Interactuar / agarrar / soltar | `E` | `X` / ▢ |
| Patadita (mantener = patada cargada, cuesta Energy) | `F` | `B` / ◯ |
| **Hacker Mode** (pausa el mundo, [D-007](../07-audit/decision-log.md)) | `Tab` | `Y` / △ |
| Seleccionar objeto en Hacker Mode | Mouse (clic) | Stick + `A` |
| Abrir editor sobre lo seleccionado | `Enter` | `A` |
| Ejecutar código | `Ctrl + Enter` | Botón en pantalla |
| Salir del editor / del Hacker Mode | `Esc` | `B` |
| Inventario | `I` | `Select` |
| Hablar con NAVI (pedir pista) | `Q` | `LB` |
| Restaurar backup de sala ([D-016](../07-audit/decision-log.md)) | Mantener `R` 1 segundo (dentro de Hacker Mode) | Mantener `RB` |
| The Codex | `C` | `Start` → Codex |

Reglas:
- Con el **editor abierto**, todas las teclas escriben: ningún atajo del juego funciona salvo `Esc` y `Ctrl+Enter`.
- Restaurar backup pide **mantener** la tecla, para que no se active por accidente.
- Con joystick, el editor de la slice usa **bloques** (elegir de una lista), no tipeo: alcanza para probar sin teclado virtual.

## Interfaz en pantalla

| Elemento | Dónde | Notas |
|---|---|---|
| Vida | Arriba a la izquierda | Corazones |
| Energy | Debajo de la vida | Barra con marca del **valor base** |
| NAVI | Abajo, globo de diálogo | Nombre `_ _ _ _` ([D-058](../07-audit/decision-log.md)) |
| Resultado de código | Sobre el objeto afectado + línea en consola | 3 niveles: ícono y sonido, frase de NAVI, Codex ([D-084](../07-audit/decision-log.md)) |
| Inventario | Panel al apretar `I` | Slots por categoría ([D-020](../07-audit/decision-log.md)) |

## Pantalla 1 — Final de World 0: "El despertar"

Duración objetivo: 8–12 minutos.

```
 [inicio]──► zona de salto ──► sala del cofre ──► pasillo oscuro ──► SANTUARIO ──► (a pantalla 2)
   │ pantalla se                 Mímico + cofre       primer objeto        reparar con
   │ enciende, NAVI              real                 que responde         el Scanner
```

| Zona | Qué pasa | Enseña |
|---|---|---|
| **Inicio** | Una pantalla vieja se enciende. Mensaje entrecortado de una IA sin nombre. El programador "entra" | Premisa ([D-046](../07-audit/decision-log.md)) |
| **Zona de salto** | Plataformas rotas, huecos, un bloque débil que se rompe con patadas | V-1: movimiento, salto, patada |
| **Sala del cofre** | Dos cofres iguales. NAVI da el **Scanner**. Uno es un **Mímico**: el Scanner muestra `class="chest"` pero `type: mimic`. El real tiene **3 tablones de madera** y un **frasco** vacío | Inspeccionar antes de tocar; capas ocultas (V-2) |
| **Pasillo oscuro** | Un panel apagado: al inspeccionarlo, aparece su HTML (solo lectura) y una luz se enciende al tocarlo | Primer objeto que responde; primer vistazo a la sintaxis |
| **Santuario** | Roto. Para repararlo hay que **inspeccionar 3 cristales** y empujar a su lugar el que tiene `role: "core"` | Mini-desafío de activación ([D-030](../07-audit/decision-log.md)) usando solo el Scanner |

Al activar el santuario: se guarda, recarga Energy hasta la base ([D-104](../07-audit/decision-log.md)), y NAVI dice que "puede darte un poco más de acceso": se desbloquea **HTML Access**.

## Pantalla 2 — Primera sala de World 1: "La compuerta"

Duración objetivo: 10–20 minutos.

```
 SANTUARIO ──► terminal (quiz opcional) ──► Naranjoso ──► estanque ──► PARED + COMPUERTA ──► salida
                                              patrulla      agua         4 soluciones
```

### Elementos

| Elemento | Detalle |
|---|---|
| **Compuerta** | Mecanismo con un listener ya escrito que espera un `<button id="gate-btn">` ([D-008](../07-audit/decision-log.md)). Su script es **inspeccionable** (solo lectura) |
| **Pared** | Al costado de la compuerta: una parte de **piedra** (`hardness` 60), una barrera de **madera mojada** por una gotera, y un **bloque débil** escondido en la base (`hardness` 5, se ve con el Scanner) |
| **Gotera** | Mantiene mojada la madera: mojada no arde ([materials-matrix](../03-systems/materials-matrix.md)) |
| **Brasero** | Fuente de calor `Movable` (se empuja) |
| **Andamio** | Contenedor junto a la pared: lo que se construye adentro es sólido ([D-100](../07-audit/decision-log.md)) |
| **Estanque** | Agua profunda (barra de aire) |
| **Terminal** | Quiz opcional sobre `button`: +2 Energy, una vez ([D-019](../07-audit/decision-log.md)) |
| **Bayas de datos** | Comida: +1 Energy cada una, 3 en total ([D-025](../07-audit/decision-log.md)) |
| **Naranjoso** | Patrulla entre la terminal y el estanque ([bestiary](../01-narrative/bestiary.md#criaturas-disfrazadas)) |

### Las 4 soluciones de la pared (V-4)

| # | Ruta | Pasos | Concepto | Costo |
|---|---|---|---|---|
| S1 | **HTML: el botón que falta** | Inspeccionar la compuerta, leer su listener, escribir `<button id="gate-btn">Abrir</button>`, apretarlo | `button`, `id` | 1 Energy ([D-102](../07-audit/decision-log.md)) |
| S2 | **Materiales: fuego** | Cortar la gotera (taparla con un tablón o empujar algo encima), esperar que la madera se seque, empujar el brasero hasta la barrera: arde (y el humo tapa la vista de Naranjoso) | Agua apaga / madera arde | 0 |
| S3 | **Física: patadas** | Encontrar con el Scanner el bloque débil de la base y romperlo con varias patadas (o una cargada) para pasar por abajo | Inspección + patada | 0–1 Energy |
| S4 | **HTML + material: escalera** | Dentro del andamio, escribir `<div data-material="wood">` varias veces para apilar escalones con los tablones del cofre y saltar la pared | `div`, anidar, material | Los 3 tablones |

Error didáctico (V-5): si el jugador escribe `<button id="gatebtn">`, el botón **aparece** (`Applied`), pero al apretarlo no pasa nada (`NoEffect`). NAVI: *"Lindo botón. La compuerta igual está esperando a alguien que se llame distinto. ¿Leíste lo que espera?"*.

Lección estructural (V-6): un `<div>` escrito **fuera** del andamio aparece como un contorno sin cuerpo: el jugador lo atraviesa. NAVI: *"Eso es estructura. Para pararte arriba necesita estar hecho de algo… o apoyado en algo."*

### Naranjoso

- Quieta y tierna hasta que **te ve** (cono de visión). Entonces te sigue y muerde (1 corazón).
- Cómo evitarla: esconderte detrás de objetos, el **humo** de la ruta S2, o atraerla al **estanque**: flota y se la lleva la corriente (vuelve al rato a su patrulla).
- La patada solo la empuja un poco ([D-015](../07-audit/decision-log.md)).
- Inspeccionarla: `class="friendly"` pero su script dice `bite` ([bestiary](../01-narrative/bestiary.md)).

### Muerte en la slice

- Pantalla 1, antes del santuario: reaparece en el inicio. Después: en el santuario ([D-043](../07-audit/decision-log.md)).
- Pierde lo que no sea conocimiento ni llaves ([D-026](../07-audit/decision-log.md)); la pantalla 2 se regenera **solo en la posición de Naranjoso, bayas y gotera** (la slice usa una plantilla fija: la generación procedural queda fuera).

## Diálogos de NAVI (borrador)

Tono: curiosa, amistosa, ingeniosa, a veces sarcástica. Todavía **sin nombre** y con la señal entrecortada.

| Momento | Línea |
|---|---|
| Pantalla se enciende | *"¿H-hola? ¿Hay alguien… del otro lado? No sé bien quién soy. Sé que esto se está rompiendo. Y sé que vos podés arreglarlo."* |
| Primer salto | *"Bien. Tenés piernas. Es un comienzo."* |
| Da el Scanner | *"Probá mirar las cosas… por dentro. Todo acá tiene una forma de estar hecho."* |
| Junto a los cofres | *"Dos cofres iguales. En este mundo, 'igual' casi nunca significa igual."* |
| Si el Mímico muerde | *"Ok. Lección aprendida: mirar antes de tocar. La aprendimos los dos."* |
| Santuario reparado | *"Puedo darte un poco más de acceso. No preguntes cómo; yo tampoco me acuerdo."* |
| Ve la compuerta | *"Alguien escribió lo que esta compuerta necesita. Está ahí, a la vista. ¿Lo leemos?"* |
| Primer botón creado | *"¡Escribiste algo y el mundo te hizo caso! …Me emocioné un poco, perdón."* |
| Ve a Naranjoso | *"Ay, qué tiernita. …¿Por qué me mira así?"* |
| Pista nivel 1 (gratis) | *"No todo tiene que pasar por la puerta."* |
| Pista nivel 2 (1 Token) | *"La madera arde. Salvo cuando está mojada."* |
| Al salir | *"Eso fue… increíble. Creo que me acordé de algo. Una letra, quizás. Sigamos."* |

Tokens en la slice (propuesta): el jugador empieza con 3; la pista nivel 1 es gratis y la nivel 2 cuesta 1 ([tokens-and-assistance](../03-systems/tokens-and-assistance.md)).

## Recorte técnico

### Lo que la slice usa de cada borrador

| Borrador | Recorte |
|---|---|
| [editor-grammar](../05-technical/editor-grammar.md) | HTML: `button`, `div`, `p`, `span`; atributos `id`, `class`, `data-material`. Modo bloques + escritura libre. **Sin CSS ni JS** |
| [world-api](../05-technical/world-api.md) | Solo internamente: el listener de la compuerta, la detección de visión de Naranjoso y los resultados de estado. El jugador no escribe JS |
| [materials-matrix](../03-systems/materials-matrix.md) | Piedra, madera, bloque débil, agua, fuego, humo |
| Estados de resultado | `SyntaxError`, `Denied`, `Applied`, `NoEffect`, `Unsupported` |
| Energy | Base 10; botón 1; patada cargada 1; escaneo de área 1 (E1, E2, E3, [D-032](../07-audit/decision-log.md)) |

### Sistemas que hay que construir

| Sistema | Spike que lo valida |
|---|---|
| Control del jugador (moverse, saltar, patear, empujar, agarrar) | S0 |
| Grilla de celdas: agua, fuego, humo | S1 |
| Objetos rígidos con propiedades y capacidades | S1 |
| Hacker Mode + Scanner + pausa | S0 / S3 |
| Parser HTML (subconjunto) → objetos del mundo; `div` con/sin material | **S3** |
| Listener pre-escrito de la compuerta | S3 |
| Energy, vida, inventario mínimo (tablones, frasco) | S0 |
| Mímico y Naranjoso (cono de visión, seguir, morder, flotar) | S0 |
| Santuario, muerte y reaparición, backup de sala | S0 |
| Diálogo de NAVI + pistas | S0 |

**La slice no necesita el sandbox de JavaScript (spike S2).** Es el más riesgoso, y queda para después de validar lo divertido, como estaba previsto ([engine-evaluation](../05-technical/engine-evaluation.md)).

### Fuera de la slice

CSS, JavaScript del jugador, generación procedural, hub, NULL (aparece solo como un glitch al final de la pantalla 2), virus, esqueleto y zombie, Tokens más allá de las pistas, Memory, Fragmentos, letras de NAVI (solo se insinúan), inglés.

## Preguntas abiertas

- Controles — [Q-85](../07-audit/open-questions.md)
- Diálogos y tono de NAVI — [Q-86](../07-audit/open-questions.md)
- Arte: estilo y resolución para la slice — [Q-87](../07-audit/open-questions.md) (referencias: las da **Arturo**), [Q-16](../07-audit/open-questions.md)
- ✅ Amnesia de NAVI: solo de identidad — [D-108](../07-audit/decision-log.md)
