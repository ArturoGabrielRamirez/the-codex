# Virus

> Estado: `FIRME` en estructura ([D-037](../07-audit/decision-log.md#d-037)) · Tipos concretos `PROPUESTA`

Los virus son la principal amenaza "viva" del mundo digital, ligada a NULL y a la corrupción. Hay **dos familias**:

> Las criaturas inspiradas en miedos humanos que diseña NULL están en [bestiary](../01-narrative/bestiary.md).

## 1. Virus físicos (básicos)

- Tienen **cuerpo**: caminan, saltan, persiguen al jugador como enemigos típicos de plataformero.
- Se matan con la **patadita**, con materiales (fuego, ácido, agua electrificada) o con código.
- Son los más fáciles; aparecen desde los primeros mundos.
- No reaparecen dentro de una run ([D-024](../07-audit/decision-log.md#d-024)).

## 2. Virus de red (avanzados)

- **Viven en las conexiones**: viajan por cables, nodos y enlaces.
- Corrompen nodos, alteran scripts, cambian condiciones de puertas, inyectan reglas CSS (son el brazo de NULL).
- Se combaten **leyendo y reparando**: inspeccionar qué cambiaron, cortar la conexión, purgar con Energy + antivirus (X5), reescribir el script.

## Tipos propuestos (semilla)

| Tipo | Familia | Mundo | Qué hace | Cómo se vence |
|---|---|---|---|---|
| **Glitchling** | Físico | W0–W1 | Bicho que camina y empuja al jugador | Patadas, caídas, materiales |
| **Tag Eater** | Físico → red | W1 | Se come elementos HTML (desaparecen nodos de plataformas) | Reconstruir los nodos; matarlo antes de que llegue |
| **Style Leech** | Red | W2 | Inyecta reglas CSS con más especificidad (cambia tamaños/colores) | Superar su especificidad, borrar su regla |
| **Loop Worm** | Red | W3 | Mete loops en máquinas (se activan sin parar) | Leer el script, agregar condición de corte |
| **Event Hijacker** | Red | W3 | Reasigna listeners (el botón abre otra puerta) | Inspeccionar y reasignar el evento |
| **Mutator** | Red | W4 | Combina los anteriores y muta al ser atacado | Síntesis de conceptos |

## Relación con otros sistemas

- **Energy**: los virus físicos dan Energy al derrotarlos ([D-019](../07-audit/decision-log.md#d-019)), excepto los generados por bugs ([R-32](../07-audit/game-breaking-risks.md#r-32)).
- **Corrupción**: los virus de red suben el nivel de corrupción de la zona.
- **Bugs de compilación**: posible fuente de virus físicos — propuesta en [null](../01-narrative/null.md#bugs-de-compilación).
