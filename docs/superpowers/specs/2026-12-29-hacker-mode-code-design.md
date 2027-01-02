# Hacker Mode, etapa 3: objetos hechos de código (diseño)

> Estado: aprobado por Horacio ([D-206](../../07-audit/decision-log.md#d-206)) · [plan](../plans/2026-12-29-hacker-mode-code.md) · Frente B · Rama `feat/hacker-mode-visual` · Continúa la [etapa 2](2026-12-29-hacker-mode-card-design.md) · Fuentes: [encargo](../../00-overview/hacker-mode-options/brief-ia.md), [D-206](../../07-audit/decision-log.md#d-206)

## Intención

Que al abrir el modo se vea que **las cosas están hechas del código que se lee**, sin dejar de reconocer qué es cada una.

Valen los acuerdos de las tres etapas de la [etapa 1](2026-12-29-hacker-mode-console-design.md#acuerdos-para-las-tres-etapas). Es presentación: costos, resultados, alcance, pausa, creación y teclas quedan igual.

## Alcance

**Entra:** los objetos dibujados con letras, la demora al abrir, el borde del elegido, el fondo violeta y la lluvia de caracteres.

**No entra:** el recuadro punteado del lugar donde aparecerá un elemento (el encargo lo da como opcional).

## El objeto hecho de código

- **Qué se convierte:** todo lo visible en pantalla, cerca o lejos: objetos, enemigos y materiales (estos en su propio color). El jugador nunca ([D-086](../../07-audit/decision-log.md#d-086)); lo oculto, el fondo y los velos tampoco. Lo no escaneado no muestra su HTML.
- **Letras:** las de su propio HTML, repetidas fila tras fila; sin HTML, las de su `id`. Celdas de 5×8; 7×10 si el objeto mide más de 200 px de alto.
- **Dibujo:** el color de cada objeto se vuelve verde. Lo muy claro y lo muy oscuro del original queda **sólido** (ojos, boca, herrajes); en el resto se ven las letras. El relleno es más claro que en la prueba, para que las letras se lean y la boca de Naranjoso contraste.
- **Borde:** 2 px siguiendo la silueta, verde `95,220,145`. El elegido va en menta `148,255,218`, con las letras también más claras. Con el modo abierto reemplaza al rectángulo del Scanner; con el modo cerrado, el contorno actual no cambia.
- **Elementos sin material** (huecos): conservan su marco, sin relleno. Que se vea a través es lo que significan.
- El oscurecimiento por daño y el velo de la sala a oscuras siguen valiendo sobre el dibujo nuevo.
- Los destellos de `/scan` y del pulso no cambian.

## Al abrir y al cerrar

Los objetos se ven normales **0,3 s** y después pasan a código. El fondo cambia al instante. Al cerrar, todo vuelve en el acto. Un elemento creado con el modo abierto aparece ya en código.

## Fondo

Un tinte violeta oscuro sobre el fondo de la sala y una lluvia tenue de caracteres. Van **detrás** de materiales, objetos y jugador, así no compiten con nada que haya que leer. La lluvia se mueve con el tiempo real: se ve aunque el mundo esté en pausa.

## Enfoques considerados

| Enfoque | A favor | En contra |
|---|---|---|
| **A. Una imagen por objeto, puesta encima (recomendado)** | Es lo que se probó; se arma al abrir, se prueba sin ventana y no toca el sprite original | Hay que rehacerla si el objeto cambia de cuadro |
| B. Un shader sobre cada sprite | Sigue la animación solo | Shader propio, con atlas y espejado; difícil de probar |
| C. Una entidad de texto por letra | Sin imágenes | El encargo lo descarta: serían miles de entidades |

## Lo que mostró la prueba

Sobre caja, cofre, Naranjoso y compuerta:

- Solo con letras, la caja es un bloque de texto y Naranjoso pierde la cara.
- Con los rasgos sólidos, la caja y Naranjoso se reconocen.
- Estirar el contraste o dejar el dibujo de fondo no alcanza.
- La compuerta es una barra lisa: se la reconoce por forma y lugar. Queda así.

No se probaron el esqueleto, el hada, el pingüino ni la animación.

## Partes

| Archivo en `codex_hack` | Qué hace |
|---|---|
| `src/code.rs` (nuevo) | Del dibujo y el texto a la imagen. Puro |
| `src/code_view.rs` (nuevo) | Pone y quita las imágenes, con la demora |
| `src/backdrop.rs` (nuevo) | Tinte y lluvia |
| `src/scanner.rs` | No dibuja su contorno sobre lo que ya tiene borde de silueta |
| `assets/glyphs-5x8.png` y `glyphs-7x10.png` (nuevos) | Tiras de caracteres, generadas una vez desde JetBrains Mono |

Sin dependencias nuevas.

## Pruebas

- **Imagen:** fuera de la silueta es transparente; hay borde; lo muy claro y lo muy oscuro queda sólido; el elegido usa menta; atlas, espejado y color liso.
- **Qué se convierte:** nunca el jugador, lo oculto, lo no escaneado ni lo lejano.
- **Momento:** nada antes de 0,3 s; al cerrar no queda nada; se rehace al cambiar de elegido, de cuadro o de HTML.
- **Fondo:** solo con el modo abierto, detrás de los objetos, y se mueve en pausa.

## Terminado significa

- `cargo fmt --check`, `cargo clippy` y `cargo test` pasan en todo el workspace.
- Capturas a 960×540 y en pantalla completa de la sala, la zona del esqueleto y la sala a oscuras, comparadas con las referencias. **Cada objeto se reconoce sin leer su nombre**, incluidos los que la prueba no cubrió; si uno no, se muestra antes de cerrar la etapa.
- Se actualizan [hacker-mode](../../03-systems/hacker-mode.md) y el CHANGELOG.
