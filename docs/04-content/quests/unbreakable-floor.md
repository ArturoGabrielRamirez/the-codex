# Unbreakable Floor

> Ubicación: **World 3** ([D-093](../../07-audit/decision-log.md#d-093)): usa HTML + CSS + JS + materiales.

> Estado: `PROPUESTA` de campaña, fuera de la slice ([D-093](../../07-audit/decision-log.md#d-093)). Fuentes: [03 §10], [00 §12], [05 §10].

## Situación

El jugador encuentra una **pared o suelo de roca** que bloquea una ruta.

La misión **no** dice "cambiá `hardness` a cero". Plantea el **objetivo**: encontrar una manera de atravesar o superar el obstáculo.

## Objetivo verificable

El jugador llega al otro lado del obstáculo (p. ej. entra en la zona `ZONE_BEYOND_WALL`) respetando las reglas del escenario.

## Entidades y rutas de solución

`STONE_WALL_042` es una pared de piedra con capacidad fija `Destructible`. La inspección avanzada muestra `hardness` y su rango editable 20–100 en esta plantilla. El jugador puede:

- Usar el ácido de un frasco de vidrio encontrado en la sala. La corrosión actúa por simulación, no por escritura de propiedades.
- Reducir la dureza a 20 mediante la World API y activar una máquina capaz de romper piezas de esa dureza. Una patada básica solo rompe dureza ≤10. La capacidad `Destructible` no se asigna desde JS ([D-012](../../07-audit/decision-log.md#d-012)).
- Construir en un andamio con recursos locales y ajustar con CSS el layout de las plataformas compatibles para pasar por arriba ([D-011](../../07-audit/decision-log.md#d-011), [D-100](../../07-audit/decision-log.md#d-100)).

```js
const wall = world.getObject("STONE_WALL_042");
wall.setProperty("hardness", 20);
```

`world.*` solo existe en el juego. Cambiar el color de la piedra no reduce su dureza. Cada ruta manual debe poder completarse sin Tokens. Mantener la salida protegida y el [backup](../../03-systems/recovery.md) disponible; comprobar que el jugador reconoce por qué una modificación visual no abre el paso.
