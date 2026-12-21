# Costos con material y nivel del recipiente en el HUD: diseño

> Estado: diseño aprobado por Horacio (2026-12-21), sin ejecutar · Frente B, Horacio · Rama `feat/material-costs-hud` · Piezas: B-REC (nivel en el HUD), B-ED8 (costos con material), S3-WOOD (`div` de piedra) del [slice-plan](../../06-production/slice-plan.md) · Fuentes: [D-139](../../07-audit/decision-log.md#d-139), [D-181](../../07-audit/decision-log.md#d-181), [D-183](../../07-audit/decision-log.md#d-183), [D-184](../../07-audit/decision-log.md#d-184), [D-185](../../07-audit/decision-log.md#d-185), [vertical-slice-spec](../../06-production/vertical-slice-spec.md#interfaz-en-pantalla), [editor-grammar](../../05-technical/editor-grammar.md), [hand-contract](../../05-technical/hand-contract.md)

## Intención

Hacer jugable la economía de materiales de [D-181](../../07-audit/decision-log.md#d-181): juntar agua o arena, ver cuánto queda, gastarla al crear y quedarse sin material. Hoy el editor cobra solo la Energy y el nivel del recipiente no se ve en ningún lado; con este cambio fabricar transforma material que el jugador tiene, y el jugador ve qué tiene mientras junta.

## Objetivos

1. **HUD:** barra de Energy debajo de los corazones, con la marca del valor base, y a su derecha el ícono del recipiente en la mano con su nivel ([vertical-slice-spec](../../06-production/vertical-slice-spec.md#interfaz-en-pantalla), [D-184](../../07-audit/decision-log.md#d-184)).
2. **Costos con material:** el editor descuenta la unidad o las gotas además de la Energy y rechaza sin material ([D-181](../../07-audit/decision-log.md#d-181)).
3. **Piedra:** el editor acepta `data-material="stone"` ([D-183](../../07-audit/decision-log.md#d-183)).

## No objetivos

- **`data-material="ash"`:** la ceniza todavía no existe en la simulación (`codex_sim` no tiene la celda y `PourMaterial` solo tiene agua y arena). Queda pendiente en B-ED8 hasta que el frente A sume la ceniza ([D-182](../../07-audit/decision-log.md#d-182)).
- Metal y vidrio: después de la slice.
- Romper el `div` y recuperar su material (A-DROP, frente A).
- Slots por categoría del inventario (A-INV, frente A).
- Arte: todo con placeholders ([team-plan](../../06-production/team-plan.md#arte-con-ia)).

## Anti-objetivos

- Que el material se cree o se pierda al fabricar: lo que se derrama sale del recipiente y queda en el mundo ([D-181](../../07-audit/decision-log.md#d-181), [R-50](../../07-audit/game-breaking-risks.md#r-50)).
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
- La Energy se cobra al aplicar, como hoy; las gotas, al llegar `MaterialPoured`.
- **Las unidades** (madera, piedra) salen de `Inventory::take_unit`.
- Si falta Energy y también material, el mensaje es el de la Energy, como hoy.
- El rechazo de un material desconocido nombra los habilitados: `water`, `sand`, `wood` o `stone`.

### Piedra

- `<div data-material="stone">` crea un objeto rígido de piedra igual que el de madera: sólido, se pisa y se apila. Gris liso hasta que haya tile.
- **Se hunde:** `Material::Stone` no tiene `hollow_density`. El editor usa una densidad propia para el material sin densidad definida, mayor que la del agua (provisorio: 2,5), así el `PhysicalBody` se hunde. La tabla `Material` de `codex_core` no cambia.
- No arde ni se rompe a patadas ([D-183](../../07-audit/decision-log.md#d-183)). En la slice no se recupera; si encierra al jugador, la muerte devuelve la sala.

### Tensión que queda a la vista

El recipiente en la mano junta solo lo que llega a su caja, al costado del jugador y a la altura de los pies ([D-184](../../07-audit/decision-log.md#d-184)). El `div` derrama justo adelante, a la misma altura. Lo derramado que se esparce hacia el jugador puede volver a entrar al mismo recipiente. **Se deja así** (decisión de Horacio, 2026-12-21): el jugador aprende a alejarse o a guardar el recipiente. Se revisa en el playtest; si molesta, una salida es que el recipiente deje de juntar unos segundos después de derramar.

## Para quien lo construya

- `decide` necesita saber qué hay en la mano y en el inventario: pasarle una vista simple (las unidades disponibles y el `fill` de la mano), no componentes de Bevy, así sigue siendo una función pura con tests.
- El cobro de unidades va junto al de la Energy en `apply_code` (`take_unit` del `Inventory` del jugador). Las gotas se restan del `Container` en `Hand::Equipped` en un sistema que lee `MaterialPoured`.
- Dónde va exactamente el HUD, sus tamaños y si la barra comparte el nodo de los corazones (de `codex_world`) o es un nodo propio de `codex_hack` alineado debajo: a criterio de quien lo construya.
- Tests: los de la sección de reglas (cada fila de la tabla, el derrame parcial, el recipiente con otro material, la mano vacía) y el HUD siguiendo a la Energy y al recipiente.

## Documentos que cambian al ejecutarlo

[editor-grammar](../../05-technical/editor-grammar.md) (costos y `stone` ya no «todavía»), [hand-contract](../../05-technical/hand-contract.md) (el nivel en el HUD, el tope de `SpawnMaterial` y `MaterialPoured`), [slice-plan](../../06-production/slice-plan.md) (B-REC, B-ED8, S3-WOOD), [D-184](../../07-audit/decision-log.md#d-184) (tensión de derramar con el recipiente en la mano) y el [CHANGELOG](../../../CHANGELOG.md).
