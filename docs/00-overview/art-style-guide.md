# Guía de estilo de arte

> Estado: `FIRME` en estilo, paleta y proceso ([D-135](../07-audit/decision-log.md#d-135)) · `PROPUESTA` en las reglas de detalle marcadas · Complementa [art-direction](art-direction.md)

Sirve para que todo el arte (a mano, de un pack o generado con IA, [D-105](../07-audit/decision-log.md#d-105)) se vea como **un solo juego**. La base es la escena S0 que ya corre: sprites y fondo tienen que parecer hechos en la misma sesión.

## Resolución y escala

| Dato | Valor | Fuente |
|---|---|---|
| Canvas nativo | **320×180 px**, ampliado **×3** a 960×540 | `chamber.png` y `codex_world/src/lib.rs` |
| Filtro | `nearest` (sin suavizado) | `ImageSampler::nearest()` |
| Caja de madera | 32×32 px nativos (96 px en pantalla) | `crate.png` |
| Jugador | **~24–32 px nativos de alto**, similar a la caja | [D-135](../07-audit/decision-log.md#d-135) |
| Criaturas | Entre 16 y 32 px según el bicho; nunca más altas que el jugador salvo jefes | `PROPUESTA` |

La caja de colisión actual del jugador (12×22 nativos) es provisoria y se ajusta al sprite final. La resolución base es 320×180 ([D-136](../07-audit/decision-log.md#d-136)); la proporción celda/sprite queda abierta ([Q-16](../07-audit/open-questions.md#q-16)).

**Regla de oro:** un píxel de sprite es un píxel de fondo. Prohibido escalar un sprite a otro factor, rotarlo en ángulos que no sean múltiplos de 90° o usar semitransparencia en los bordes.

## Paleta

Sacada de `chamber.png` (58 colores) y `crate.png` (19 colores). La escena usa una **paleta fría y oscura con un solo acento cálido**.

| Rol | Colores | Uso |
|---|---|---|
| Base oscura | `#0b1223` `#101d33` `#0c1224` `#0e1c2e` | Fondos, sombras profundas |
| Medios fríos | `#152e41` `#1c404f` `#184456` `#20344a` | Piedra, ruinas, volumen |
| Contorno | `#221d30` `#25192c` | Línea de 1 px alrededor de personajes y objetos. **Nunca negro puro** |
| Acento del mundo | `#b8e3cb` (menta) y el turquesa del portal | Partículas, brillos, lo que está "vivo" |
| Acento cálido | `#9d4834` `#c6703b` `#ee9d53` `#ffcd80` | **Solo lo interactuable o importante**: caja, jugador, Naranjoso |
| Hackeado | Verde menta, violeta y magenta ([art-direction](art-direction.md)) | Hacker Mode y overlays; no se mezcla con el acento cálido |

Reglas:
- Un sprite usa **entre 12 y 20 colores** (la caja usa 19). Todos salen de esta tabla; si falta un tono, se agrega acá primero.
- El **jugador y los objetos con los que se interactúa llevan algo cálido**; el fondo y el ambiente no. Así se lee de un vistazo qué se puede tocar.
- `PROPUESTA`: confirmar los hex finales en Aseprite, con una paleta `.gpl` compartida en el repositorio.

## Contorno, volumen y luz

- Contorno oscuro de **1 px**, del color de la tabla. Los personajes se separan del fondo por el contorno y por el acento cálido, no por brillo.
- Volumen por **bloques de color** (2 o 3 tonos por material), sin degradados lisos ni antialiasing. Dithering solo en el fondo, no en personajes.
- Luz **localizada**: puntos de brillo menta y turquesa; el fondo se mantiene oscuro ([art-direction](art-direction.md)).
- Siluetas legibles a 24–32 px: cabeza, extremidades y arma reconocibles sin detalle fino. `PROPUESTA`

## Estados de animación

Todo personaje con comportamiento necesita, como mínimo (`PROPUESTA`):

| Estado | Frames | Nota |
|---|---|---|
| Idle | 4–6 | Siempre en bucle |
| Caminar / correr | 6–8 | |
| Saltar y caer | 1–3 cada uno | Solo jugador y criaturas que saltan |
| Golpe recibido | 2–4 | |
| Muerte | 4–8 | Más no se justifica: los packs llegan a 16, pero cada frame cuesta |
| Ataque | 4–8 | Solo enemigos |
| Descansar | 4–6 | Jugador en el santuario ([D-104](../07-audit/decision-log.md#d-104)). Ningún pack de referencia lo trae |

Formato: PNG con fondo transparente, una hoja por estado, celdas de tamaño fijo, nombre `entidad_estado.png` (por ejemplo `naranjoso_idle.png`).

## Referencias

La carpeta de descargas de Arturo tiene los packs; **no se copian al repositorio**. La licencia decide qué se puede hacer con cada uno.

| Referencia | Para qué sirve | Licencia verificada |
|---|---|---|
| **Ghost Warrior 3** (Luiz Melo) | Paleta oscura con acentos de color, tamaño de set de animaciones, muerte larga. Mide 33×59: es mayor que nuestra escala, se usa de **ánimo y paleta**, no de tamaño | CC0 en su página |
| **Satyr** (Lucky Loops) | Mood de metroidvania, paleta violeta oscura, set de movimiento (idle, run, dash, salto, daño, muerte) | No verificada: solo inspiración |
| **Stringstar Fields** (Trixelized) | Ambiente, capas de fondo, luz | No verificada: solo inspiración |
| **Sprite Pack 6** (GrafxKid) | Naranjoso (`4 - Orange`) y un esqueleto, ambos de 32×32 | **CC0** |
| **Monsters Creatures Fantasy**, Ghost Warrior 2, Fantasy Zombie, Fantasy Creatures 2 (Luiz Melo) | Criaturas y enemigos | CC0 en sus páginas |
| **Pixel Crawler Free Pack** (Anokolisa) | Personajes, NPCs, tiles | Uso comercial y modificación permitidos; **no se vende como producto final** (Terms.txt) |
| **32rogues** (Seth Boyles) | — | **No se usa**: su licencia prohíbe el uso "en conjunto con proyectos de IA generativa", y el plan es generar con IA ([D-105](../07-audit/decision-log.md#d-105)) |

Los packs de esqueletos (frulica, kbpixelart, ggoolmool, kaktusyakorniy), Clembod y el HUD de Humble Pixel quedan como **inspiración**; hay que leer su licencia antes de tocarlos.

## Cuando no hay assets

Orden de preferencia (`PROPUESTA`):

1. **Usar un asset CC0 tal cual** si encaja. Ejemplo: Naranjoso sale de `Sprite Pack 6/4 - Orange` (32×32, CC0): ya trae Idle, Walking, Hurt, Kick, Squished y Rolling. Falta la **mordida** ([D-059](../07-audit/decision-log.md#d-059)), que se dibuja.
2. **Editar o redibujar sobre una base CC0**: CC0 y Pixel Crawler permiten modificar. Se pasa a la paleta de esta guía y se dibujan a mano los frames que falten. Es lo más seguro para mantener el estilo.
   - **Si la licencia no alcanza** (pack pago o sin licencia clara): se toma solo como **inspiración** y se dibuja un diseño propio con el mismo ánimo. Se imita el estilo (paleta, proporciones, tipo de contorno), nunca los frames: no se calca ni se parte de la imagen. Quedan muchas criaturas sin diseñar, así que no hace falta copiar ninguna.
3. **Generar con IA** lo que no tenga base (Mímico, NAVI, el jugador). La guía va en el prompt, y el resultado **siempre se corrige**: se ajusta a la paleta, se limpia a mano a la grilla de píxeles y se prueba en la escena junto a la caja. Steam pide declarar el contenido de IA ([team-plan](../06-production/team-plan.md#arte-con-ia)).
4. **Placeholder** (rectángulo de color) si el arte todavía no es necesario para validar.

Para generar:
- Describir con palabras: tamaño nativo, paleta (los hex), contorno de 1 px, bloques de color, vista de lado, fondo transparente.
- **No** subir al generador packs de terceros como imagen de referencia, salvo los CC0. Los propios sprites aprobados del juego sí sirven de ancla de estilo.
- Los generadores suelen fallar en la grilla de píxeles y la paleta: contar siempre con el paso de limpieza.

## Pendiente

- Confirmar la paleta final. Hay una primera versión en [codex-palette.gpl](codex-palette.gpl), que se carga en LibreSprite o Aseprite.
- Paleta de personajes para dibujar por capas y partir de una base: [codex-character-palette.gpl](codex-character-palette.gpl). Contorno gris (`#4a4e63`) y no negro, para que no se pierda sobre los fondos oscuros. Propuesta, sin validar a ojo en el juego.
- Sprite provisional del jugador probado junto a la caja en S0 (20×32 px, 12 colores de la paleta, sombreado de tres tonos como la caja; el pelo colorado lleva el acento cálido): tiene parado y ciclo de caminar (4 cuadros); falta pulirlo y animar saltar, golpe recibido y muerte.
- Identidad visual de NAVI y NULL ([art-direction](art-direction.md)).
- Cómo se ve el menú de Hacker Mode si pasa a ser un libro o una tableta ([I-05](../07-audit/ideas.md#i-05)). El HUD de Humble Pixel (pergamino crema y verde) sirve de inspiración.
- Licencias de Satyr, Stringstar Fields y los packs de esqueletos, si se quiere usarlos como base.
