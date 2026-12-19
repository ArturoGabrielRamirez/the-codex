# Flujo de trabajo del arte

> Estado: `PROPUESTA` · Complementa la [guía de estilo](../00-overview/art-style-guide.md) y el [plan del equipo](team-plan.md#arte-con-ia)

Cómo se hacen y se pulen los sprites con dos personas, sin pagar nada por ahora. El dueño del arte es Arturo ([D-107](../07-audit/decision-log.md#d-107)).

## Herramientas

| Herramienta | Para qué | Costo | Estado |
|---|---|---|---|
| **LibreSprite** (escritorio, v1.3) | Retocar a mano, animar con cuadros y exportar hojas de sprites | Gratis, GPL-2.0 | Recomendada |
| **LibreSprite online** (`libresprite.github.io/online`, v1.2-dev) | Probar sin instalar | Gratis | Sirve para pruebas; ver límites abajo |
| **Piskel** (`piskelapp.com/p/create/sprite`) | Herramienta de pruebas: Claude carga y dibuja un sprite por código en la página, y Arturo lo ve y lo retoca al instante | Gratis, sin cuenta; licencia sin revisar | Para pruebas; ver límites abajo |
| **Claude Code** | Genera los cuadros base por código, los integra al juego y los prueba junto a la caja | — | En uso |
| Aseprite | Lo mismo que LibreSprite, con más funciones | De pago (o compilar para uso personal, según su [EULA](https://github.com/aseprite/aseprite/blob/main/EULA.txt)) | No hace falta ahora |
| Servidores MCP y generadores con IA | Generar sprites sin base | Créditos | Se decide al empezar la fase 3 ([roadmap](prototype-roadmap.md)) |

**Límites de la versión online** (probados el 2026-12-18): corre en el navegador, sin cuentas ni edición compartida, así que no sirve para trabajar a la vez. Se maneja con el mouse. Su consola de scripts existe, pero no se le puede escribir de forma fiable desde una herramienta automática. Para trabajar en conjunto se usa git, no el navegador.

**Piskel** (probado el 2026-12-18): editor de 32×32 por defecto, con cuadros, capas y paletas. Expone su API de JavaScript (`pskl`) en la página: pintar un píxel por código y leerlo de vuelta funcionó. Sin verificar: exportar un PNG desde la página, cargar `codex-palette.gpl` y si el proyecto sobrevive a recargar la pestaña (hay que exportar y guardar el PNG seguido). Revisar su licencia antes de depender de él.

## Reparto del trabajo

1. **Claude genera la base** de un sprite o de una animación por código (PNG o hoja de sprites) con la paleta de la guía, y la prueba en el juego.
2. **Arturo la pule a mano** en LibreSprite: cara, manos, proporciones y detalles.
3. **El PNG final** se guarda en `crates/codex_world/assets/` y se sube por PR a `dev`.

Los archivos binarios no se pueden fusionar en git: **una persona edita un sprite a la vez**. Para no pisarse, el sprite lo toma quien lo retoca y avisa antes.

## Mini guía de LibreSprite (escritorio)

No la probé paso a paso en la versión 1.3: los nombres de menús pueden variar.

1. **Instalar:** descargar el instalador de Windows desde la [página de versiones](https://github.com/LibreSprite/LibreSprite/releases/latest).
2. **Paleta:** abrir [codex-palette.gpl](../00-overview/codex-palette.gpl) desde las opciones del editor de paleta. Así solo se usan colores del juego.
3. **Abrir el sprite actual:** `File > Open` y elegir `crates/codex_world/assets/player.png`. La hoja trae 5 cuadros de 20×32 px; para ver cada uno por separado, usar `Sprite > Import Sprite Sheet` con celdas de 20×32.
4. **Dibujar:** lápiz de 1 px (`B`) con el modo de píxel perfecto si lo ofrece, zoom grande, borrador (`E`), deshacer con `Ctrl+Z`.
5. **Animar:** un cuadro por pose en la línea de tiempo, con la vista de cebolla (onion skin) para ver el cuadro anterior en tenue. Un ciclo de caminar usa 4 cuadros.
6. **Exportar:** `File > Export Sprite Sheet`, en una fila horizontal con celdas de 20×32, y guardar como PNG con el mismo nombre.
7. **Probar en el juego**, junto a la caja y a escala real. Es el chequeo que más importa.

Reglas de estilo para dibujar: ver la [guía de estilo](../00-overview/art-style-guide.md) (contorno de 1 px, tres tonos por material, luz arriba a la izquierda, colores solo de la paleta).

## Nombres y ubicación

- PNG en `crates/codex_world/assets/`, nombrados `entidad_estado.png` (por ejemplo `naranjoso_idle.png`) o, si es una hoja, `entidad.png` con los cuadros en fila.
- Si se guarda el archivo de trabajo (`.ase` o `.aseprite`), va junto al PNG y se nombra igual.

## Licencias

- Bases CC0 (por ejemplo Naranjoso, de `Sprite Pack 6`): se pueden modificar y usar.
- Packs con otra licencia: solo inspiración, hasta leer sus términos ([guía de estilo](../00-overview/art-style-guide.md#cuando-no-hay-assets)).
- Lo generado con IA se declara en Steam ([team-plan](team-plan.md#arte-con-ia)).
