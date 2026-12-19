# Scanner: selección por cercanía y contorno (S3, primera pieza)

> Estado: aprobado como [D-137](../../07-audit/decision-log.md#d-137); ejecutado; superado por [D-141](../../07-audit/decision-log.md#d-141), [D-142](../../07-audit/decision-log.md#d-142) y [D-144](../../07-audit/decision-log.md#d-144) · Origen: conversación del 2026-12-18 con Horacio · Fuentes: [prototype-roadmap](../../06-production/prototype-roadmap.md) (fila S3), [hacker-mode](../../03-systems/hacker-mode.md), [D-007, [D-012](../../07-audit/decision-log.md#d-012)](../../07-audit/decision-log.md), [art-style-guide](../../00-overview/art-style-guide.md)

## Intención

S3 pide que el jugador pueda **elegir qué objeto inspeccionar** y verlo **resaltado con un contorno**. Hoy la marca `Inspected` está fija en la caja de madera (`codex_world`, `lib.rs`), así que el Hacker Mode siempre muestra el mismo objeto. Sin esto no hay forma de apuntar al botón creado, al panel de luz ni a un `id` incorrecto, que es el criterio de aceptación de S3.

Esta es **la primera pieza de S3**. La segunda (parser de `button` y `div`, emisión de `ControlPressed`) tendrá su propio diseño.

## Qué hace

- **Jugando (modo cerrado):** el `Inspectable` más cercano al jugador dentro de `SCAN_RADIUS` lleva la marca `Inspected` y se dibuja con contorno menta. Si no hay ninguno, nadie la lleva.
- **`Tab` con objeto en el radio:** abre el Hacker Mode sobre ese objeto, como hoy.
- **`Tab` sin objeto en el radio:** ~~no abre nada~~ — **sustituido por [D-141](../../07-audit/decision-log.md#d-141): abre igual**, para poder escribir con el editor. La pista de pantalla dice "nada que inspeccionar aquí    [TAB] Escribir" en lugar de `<id> [TAB] Inspeccionar`.
- **Con el panel abierto:** `↓` y `↑` pasan al objeto siguiente o anterior ([D-142](../../07-audit/decision-log.md#d-142); `←`/`→` mueven el cursor de la línea) de los que estaban en el radio al abrir, ordenados por distancia (empate: por `id`). Al llegar al final se da la vuelta. El contorno sigue a la selección. El jugador no se mueve porque el mundo está pausado, así que la lista solo cambia cuando el jugador crea un elemento: ese pasa a ser el seleccionado y queda primero ([D-146](../../07-audit/decision-log.md#d-146)).
- **`Esc`** cierra, como hoy.

```
 jugando, cerca de la caja          Tab → panel abierto, ↑ ↓ cambia
 ┌────────────┐                      ┌────────────┐
 │▓▓▓▓▓▓▓▓▓▓▓▓│ contorno menta       │▓▓▓▓▓▓▓▓▓▓▓▓│  ┌ id: light-panel ┐
 │▓  caja    ▓│                      │▓  panel   ▓│  │ material: ...   │
 └────────────┘                      └────────────┘  └─────────────────┘
 WOOD_BOX_001   [TAB] Inspeccionar
```

## Metas, no metas y anti-metas

**Metas:** que el jugador vea qué abriría `Tab` antes de pulsarlo; que solo se use el teclado; que el alcance respete R-04 ([D-012](../../07-audit/decision-log.md#d-012)); que el contorno salga de un solo lugar para poder reutilizarlo después.

**No metas (esta pieza):** línea de visión; selección con mouse; contorno por silueta con shader; cambio de estilo del mundo entero ([I-20](../../07-audit/ideas.md#i-20)); que el Scanner revele el panel de luz (pendiente que depende de esta pieza, ver [roadmap](../../06-production/prototype-roadmap.md#pendientes-del-panel-de-luz)); parser HTML y `ControlPressed`.

**Anti-metas:** un `Tab` que pause el juego sin mostrar nada; que el contorno tape o confunda el color de acento cálido de lo interactuable; que seleccionar fuera del radio sea posible por algún camino.

## Restricciones

- Solo cambia `codex_hack` (frente de Horacio). `codex_core` conserva `Inspectable` e `Inspected` sin cambios. `codex_world` no se toca.
- El panel ya sigue a `Inspected`; no se rediseña.
- `Tab` solo abre y `Esc` solo cierra; con el panel abierto, `Tab` sigue siendo una tecla más (no se rompe el contrato actual de `next_mode`).
- La línea de entrada solo consume caracteres y `Backspace`, y desde [D-142](../../07-audit/decision-log.md#d-142) también las flechas ←/→, `Inicio`, `Fin` y `Supr`; `↑`/`↓` quedan para cambiar de objeto.

## Enfoques considerados

**Cómo se elige el objeto.** (1) Cercanía automática con cambio por flechas. (2) Cursor libre con mouse. (3) Retículo movido con teclado. **Elegido: 1**, porque es solo teclado, respeta R-04 sin trabajo extra y no obliga a decidir un esquema de entrada nuevo. El contorno es independiente del método, así que se puede cambiar después.

**Cómo se dibuja el contorno.** (1) Rectángulo con gizmos. (2) Sprite hijo más grande detrás del objeto, teñido de menta. (3) Shader por silueta. **Elegido: 2**, porque respeta la escala ×3 y el filtro `nearest`, no necesita assets y los objetos de S3 son cajas y paneles, donde la silueta rectangular no se nota. Si más adelante hace falta el shader, solo cambia la función que dibuja.

## Llamadas que hice yo (a revisar)

- El contorno se muestra **también mientras juegas**, no solo con el panel abierto.
- Flechas con **vuelta al llegar al final** (no se detienen en los extremos).
- `SCAN_RADIUS` provisional de **280 px de mundo**: con el jugador en su posición inicial entran el panel de luz (≈90 px) y la caja (≈250 px). Es un número a afinar jugando, no una regla.
- Contorno de **3 px en pantalla** (1 px del canvas de 320×180, como la [guía de estilo](../../00-overview/art-style-guide.md)), color menta de la paleta "hackeado".
- Si hay dos objetos a igual distancia, gana el de menor `id`.

## Lo que queda para quien lo construya

- Cómo calcular el tamaño del sprite hijo con objetos de escala ×3 (la caja) y escala ×1 con `custom_size` (el panel).
- El orden en Z del contorno respecto del objeto y del velo oscuro.
- Cómo se marca y se desmarca el contorno al mover `Inspected` (observadores, `Added`/`RemovedComponents` o una comparación por frame).
- Cómo hacer que `next_mode` sepa si hay objeto sin romper sus pruebas actuales.
- Pruebas: la función pura de elección (más cercano, fuera del radio, empate, vuelta) y las de ECS (mover la marca, contorno, `Tab` sin objeto, que desde [D-141](../../07-audit/decision-log.md#d-141) abre).

## Registro posterior

Al aprobarse: registrar la decisión como `D-xxx` en el [decision log](../../07-audit/decision-log.md) y marcar `SCAN_RADIUS` como valor provisional.
