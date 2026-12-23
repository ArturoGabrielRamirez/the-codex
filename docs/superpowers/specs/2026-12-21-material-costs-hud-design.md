# Costos con material, volcar el recipiente y nivel en el HUD: diseño

> Estado: ejecutado en la rama (2026-12-21), pendiente de PR a `dev` · decisiones en [D-194](../../07-audit/decision-log.md#d-194) · Frente B, Horacio · Rama `feat/material-costs-hud` · Piezas: B-REC (nivel en el HUD, volcar y altura del recipiente), B-ED8 (costos con material), S3-WOOD (`div` de piedra) del [slice-plan](../../06-production/slice-plan.md) · Fuentes: [D-139](../../07-audit/decision-log.md#d-139), [D-181](../../07-audit/decision-log.md#d-181), [D-183](../../07-audit/decision-log.md#d-183), [D-184](../../07-audit/decision-log.md#d-184), [D-185](../../07-audit/decision-log.md#d-185), [I-56](../../07-audit/ideas.md#i-56), [vertical-slice-spec](../../06-production/vertical-slice-spec.md#interfaz-en-pantalla), [editor-grammar](../../05-technical/editor-grammar.md), [hand-contract](../../05-technical/hand-contract.md)

## Intención

Hacer jugable la economía de materiales de [D-181](../../07-audit/decision-log.md#d-181): juntar agua o arena, ver cuánto queda, gastarla al crear o volcándola, y quedarse sin material. Hoy el editor cobra solo la Energy y el nivel del recipiente no se ve en ningún lado; con este cambio fabricar transforma material que el jugador tiene, y el jugador ve qué tiene mientras junta.

## Objetivos

1. **HUD:** barra de Energy debajo de los corazones, con la marca del valor base, y a su derecha el ícono del recipiente en la mano con su nivel ([vertical-slice-spec](../../06-production/vertical-slice-spec.md#interfaz-en-pantalla), [D-184](../../07-audit/decision-log.md#d-184)).
2. **Costos con material:** el editor descuenta la unidad o las gotas además de la Energy y rechaza sin material ([D-181](../../07-audit/decision-log.md#d-181)).
3. **Piedra:** el editor acepta `data-material="stone"` ([D-183](../../07-audit/decision-log.md#d-183)).
4. **Volcar:** mantener el click izquierdo vuelca el recipiente de la mano hacia el cursor, sin HTML ni Energy ([I-56](../../07-audit/ideas.md#i-56)); la tecla de la primera versión, `V`, la reemplaza el click ([D-196](../../07-audit/decision-log.md#d-196)).
5. **Altura del recipiente:** el recipiente en la mano se sostiene a media altura del cuerpo, para juntar y para volcar.

## No objetivos

- **`data-material="ash"`:** la ceniza todavía no existe en la simulación (`codex_sim` no tiene la celda y `PourMaterial` solo tiene agua y arena). Queda pendiente en B-ED8 hasta que el frente A sume la ceniza ([D-182](../../07-audit/decision-log.md#d-182)).
- Metal y vidrio: después de la slice.
- Romper el `div` y recuperar su material (A-DROP, frente A).
- Slots por categoría del inventario (A-INV, frente A).
- Arte: todo con placeholders ([team-plan](../../06-production/team-plan.md#arte-con-ia)).

## Anti-objetivos

- Que el material se cree o se pierda al fabricar o al volcar: lo que se derrama sale del recipiente y queda en el mundo ([D-181](../../07-audit/decision-log.md#d-181), [R-50](../../07-audit/game-breaking-risks.md#r-50)).
- Que el editor cobre algo y después no cree nada por falta de material: se valida todo antes de cobrar.

## Enfoques

- **Elegido: todo en `codex_hack`, HUD con `bevy_ui`.** `codex_hack` ya es dueño de la Energy, el editor y la mano; los corazones del HUD ya son UI. La única excepción es el derrame: `SpawnMaterial` suma un tope y el mundo responde con `MaterialPoured` (ver Reglas), así se conserva el material exacto.
- Descartado para el derrame: solo tope, sin respuesta del mundo. Es más chico, pero lo que no entra en una caja medio ocupada se pierde ([R-50](../../07-audit/game-breaking-risks.md#r-50)).
- Descartado: mover la Energy a `codex_core`. Nadie fuera de `codex_hack` la lee; el reinicio y el santuario se comunican por mensajes.
- Descartado: dibujar el HUD como sprites en el mundo. Se movería con la cámara.
- Descartado: el nivel del recipiente en el panel del Hacker Mode, junto a `energy:`. El panel pausa el mundo, y el recipiente solo junta con el mundo andando: no se vería mientras importa.

## Reglas

### HUD

- **Barra de Energy** debajo de los corazones: un segmento ámbar por punto. Después del décimo segmento va la **marca del valor base**. Si la Energy pasa la base, la barra crece hacia la derecha. Sigue a la Energy en cada cambio (cobrar, descansar, morir).
- **Ícono del recipiente** a la derecha de la barra: un rectángulo del color del frasco o de la bolsa (los de `held_color`) y una barra vertical que se llena del color del material, de 0 a 100 % de `CONTAINER_DROPS`.
- Se ve con `Hand::Equipped(container)` y también con `Hand::Grabbed(entity)` si esa entidad tiene `Container` (A-PUSH), porque junta igual. Con la mano vacía, o agarrando algo que no es recipiente, el ícono no se ve.

### Editor

El orden sigue siendo **validar, cobrar, crear** (`decide` en `editor.rs`). La validación del material entra antes de cobrar: si falta material o Energy no se cobra nada y el resultado es `Denied` con un mensaje.

| Línea | Cuesta | Sin material |
|---|---|---|
| `<div data-material="wood">` | 3 de Energy y 1 madera del inventario | `Denied`: «No tenés madera.» |
| `<div data-material="stone">` | 3 de Energy y 1 piedra del inventario | `Denied`: «No tenés piedra.» |
| `<div data-material="water">` | 3 de Energy y hasta 256 gotas de agua del recipiente **en la mano** | `Denied`: «Necesitás agua en el frasco.» |
| `<div data-material="sand">` | 3 de Energy y hasta 256 gotas de arena del recipiente **en la mano** | `Denied`: «Necesitás arena en la bolsa.» |

- **Las gotas salen solo del recipiente en la mano** (`Hand::Equipped`), y solo si su `fill` es de ese material. El inventario no paga gotas. Decisión de Horacio en el brainstorming (2026-12-21).
- **Con menos de 256 gotas** se derrama lo que haya y se cobran igual los 3 de Energy ([D-181](../../07-audit/decision-log.md#d-181)). La zona que se llena es la misma caja de 48×48 px; derrama menos celdas. Si el recipiente queda en 0 gotas, queda vacío (`fill: None`), y entonces puede juntar otro material.
- **Conservación exacta: el mundo confirma cuánto derramó.** `SpawnMaterial` suma un **tope de gotas** (`max_drops: u16`): el mundo llena como mucho esa cantidad de celdas libres de la caja. El tope es lo que tiene el recipiente, como máximo 256. El mundo responde con un mensaje nuevo, `MaterialPoured { material, drops }`, con las celdas que de verdad llenó, y **solo eso** se descuenta del recipiente en la mano. Si la caja está medio ocupada, lo que no entró se queda en el recipiente. Es el mismo ida y vuelta que juntar (`CollectMaterial` → `MaterialCollected`). Decisión de Horacio (2026-12-21). Cambia el contrato de `codex_core` y toca `pour.rs` del mundo: lo revisa Arturo en el PR ([D-185](../../07-audit/decision-log.md#d-185)).
- La Energy se cobra al aplicar, como hoy; las gotas del `div`, al llegar `MaterialPoured`, y las de volcar, al enviar el pedido (el chorro ya es material en vuelo).
- **Las unidades** (madera, piedra) salen de `Inventory::take_unit`.
- Si falta Energy y también material, el mensaje es el de la Energy, como hoy.
- El rechazo de un material desconocido nombra los habilitados: `water`, `sand`, `wood` o `stone`.

### Piedra

- `<div data-material="stone">` crea un objeto rígido de piedra igual que el de madera: sólido, se pisa y se apila. Gris liso hasta que haya tile.
- **Se hunde:** `Material::Stone` no tiene `hollow_density`. El editor usa una densidad propia para el material sin densidad definida, mayor que la del agua (provisorio: 2,5), así el `PhysicalBody` se hunde. La tabla `Material` de `codex_core` no cambia.
- No arde ni se rompe a patadas ([D-183](../../07-audit/decision-log.md#d-183)). En la slice no se recupera; si encierra al jugador, la muerte devuelve la sala.

### Altura del recipiente

- El recipiente en la mano se sostiene a **media altura del cuerpo**, al costado hacia donde mira el jugador: la caja de 12×18 px queda centrada en la altura del centro del jugador, no colgando de los pies. Vale para juntar, para volcar y para el rectángulo que lo muestra en el mundo. Decisión de Horacio (2026-12-21). Cambia lo que hoy hace el código (`HAND_LIFT` en `hand.rs`) y ajusta [D-184](../../07-audit/decision-log.md#d-184).
- **Juntar pasa a ser un gesto:** para llenar el frasco el agua tiene que llegar a la cintura; un charco bajo o la arena al ras del piso no se juntan. Esto también resuelve la tensión de D-184 («con el frasco equipado junto al estanque se puede vaciar sin buscarlo»).

### Volcar

- **Mantener el click izquierdo** vuelca el recipiente de la mano (`Hand::Equipped`): sale un chorro de unas **150 gotas por segundo** (provisorio, igual que juntar) desde la base de la caja del recipiente, apuntado al cursor con la misma velocidad ([D-196](../../07-audit/decision-log.md#d-196)). Al soltar el click se corta. Decisión de Horacio (2026-12-21), [I-56](../../07-audit/ideas.md#i-56).
- Vale para el frasco (agua) y la bolsa (arena). Con la mano vacía o el recipiente vacío, el click no hace nada.
- **Gratis:** no cuesta Energy ni pasa por el editor.
- Solo con el mundo andando (`Simulation::Running`): con el Codex o el Hacker Mode abiertos no se vuelca.
- **Mientras se mantiene el click, el recipiente no junta** (propuesta de Claude, aceptada al diseñar): volcado no tiene sentido que junte, y parado en el agua se anularía con lo que entra. Al soltar el click, vuelve a juntar como siempre; lo volcado que quede a su altura puede volver a entrar, **y está permitido**.
- **Conservación:** cada cuadro pide un `SpawnMaterial` con tope = lo que corresponde a ese cuadro (sin pasar lo que tiene). Las gotas de volcar se descuentan al enviar el pedido, porque el chorro ya es material en vuelo; las del `div`, al llegar `MaterialPoured`. Con el chorro, las gotas que no encuentran lugar esperan en el aire: ninguna se pierde.
- **Le quita parte del sentido al `div` de agua, y está bien:** el `div` con material da el material con forma cuadrada y a distancia; volcar lo deja caer donde estás. El jugador descubre la diferencia solo (Horacio, [I-56](../../07-audit/ideas.md#i-56)).
- **El recipiente se inclina** unos 20° con la boca hacia adelante y abajo mientras vuelca, y vuelve a quedar derecho al soltar el click (Horacio, 2026-12-21).
- **El chorro sale con impulso y curva** (Horacio, 2026-12-21). La grilla no tiene velocidad: cada celda solo cae o se desparrama. Por eso lo volcado sale como **gotas en vuelo**, cuerpos chiquitos con velocidad y gravedad (900 px/s², la del hueso del Esqueleto), con la magnitud de (120, 40) px/s, apuntado al cursor desde la boca del recipiente (unos 126 px/s), con una variación leve por gota para que el chorro se abra. Al tocar una celda ocupada, un sólido o el borde de la grilla, cada gota se vuelve una celda en el último lugar libre de su camino o, si está ocupado, en el primero libre hacia arriba: ninguna se pierde. En pausa quedan quietas; al morir se van con la sala.
- Contrato: `SpawnMaterial` suma `velocity: Vec2`. Con `Vec2::ZERO` (el `div`) llena la caja como siempre; con velocidad, el mundo larga gotas en vuelo y responde enseguida con todas las lanzadas, porque cada una termina en la grilla. Las gotas viven en `codex_world` (`stream.rs`), porque el material lo mueve el mundo ([D-004](../../07-audit/decision-log.md#d-004)); las escribe Horacio en el cambio común y las revisa Arturo.
- Descartados para el chorro: poner las celdas ya sobre una curva fija (se ve como una cortina que nace en el aire) y darle velocidad a las celdas de `codex_sim` (cambia la simulación entera, fuera de la slice).
- Teclas de prueba: `F10` guarda una bolsa vacía y `F12` tira una piedra (`F11` es pantalla completa).
- Joystick: queda para B-CTRL.

## Para quien lo construya

- `decide` necesita saber qué hay en la mano y en el inventario: pasarle una vista simple (las unidades disponibles y el `fill` de la mano), no componentes de Bevy, así sigue siendo una función pura con tests.
- El cobro de unidades va junto al de la Energy en `apply_code` (`take_unit` del `Inventory` del jugador). Las gotas se restan del `Container` en `Hand::Equipped` en un sistema que lee `MaterialPoured`.
- Dónde va exactamente el HUD, sus tamaños y si la barra comparte el nodo de los corazones (de `codex_world`) o es un nodo propio de `codex_hack` alineado debajo: a criterio de quien lo construya.
- Tests: los de la sección de reglas (cada fila de la tabla, el derrame parcial, el recipiente con otro material, la mano vacía), volcar (chorro mientras se mantiene el click, apuntado al cursor, se corta al soltar, no junta mientras vuelca, en pausa no vuelca), la caja del recipiente a media altura y el HUD siguiendo a la Energy y al recipiente.
- `MaterialPoured` lo responden por igual el `div` y volcar: el sistema que descuenta no distingue de dónde vino el pedido.

## Documentos que cambian al ejecutarlo

[editor-grammar](../../05-technical/editor-grammar.md) (costos y `stone` ya no «todavía»), [hand-contract](../../05-technical/hand-contract.md) (el nivel en el HUD, el tope de `SpawnMaterial`, `MaterialPoured`, volcar y la altura del recipiente), [slice-plan](../../06-production/slice-plan.md) (B-REC, B-ED8, S3-WOOD), [player](../../03-systems/player.md) (volcar con `V`), una decisión nueva D-194 (volcar y altura del recipiente, que ajusta [D-184](../../07-audit/decision-log.md#d-184) y cierra [I-56](../../07-audit/ideas.md#i-56)) y el [CHANGELOG](../../../CHANGELOG.md).
