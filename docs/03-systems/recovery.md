# Recuperación: restaurar backup y objetos protegidos

> Estado: `FIRME` ([D-016](../07-audit/decision-log.md#d-016)) · Fuentes: auditoría (C-12, R-09)

## Restaurar backup

- Siempre disponible para **la sala actual**.
- Diegético: el mundo es un sistema digital; NAVI puede "restaurar la sala desde el último backup".
- Vuelve la sala al estado en que estaba **cuando el jugador entró**.
- No hay deshacer granular (línea por línea): las consecuencias importan.

### Qué se restaura ([D-016](../07-audit/decision-log.md#d-016), [D-110](../07-audit/decision-log.md#d-110), [D-117](../07-audit/decision-log.md#d-117))

Restaurar es gratuito. El punto de partida es la sala al entrar, con el inventario y la Energy de entonces. Si se confirma un hito permanente dentro de la sala, se conserva también su costo: el backup no devuelve los materiales comprometidos ni habilita cobrar la recompensa de nuevo.

| Estado | Al restaurar |
|---|---|
| Posiciones, peligros, construcciones temporales y existencias locales | Vuelven juntas al estado de entrada. No se conserva un objeto recogido si vuelve a aparecer en su origen. |
| Codex, conocimientos, marcas de retorno, memorias, santuarios, hitos regionales y atajos | Se conservan. Los elementos restaurados reflejan el estado confirmado. |
| Tokens y premios únicos | Se conservan el saldo y los cobros, gastos y reintegros confirmados. Ninguna transacción se aplica dos veces. |
| Pacto con NULL, zona tomada, recuperación y marca residual | Se conserva el último estado confirmado, incluso si el pacto fue posterior al ingreso (RP-9). |

Ejemplo: entrar con 3 Tokens, pagar 1 por una pista y restaurar deja 2. Si NAVI reconoce un error de esa misma intervención, el reintegro deja 3. Volver a restaurar o revisar la respuesta no entrega un cuarto Token (R-54).

## Objetos `Protected`

- Objetos imprescindibles para avanzar (la salida, terminales clave, el puente único) no pueden destruirse, ocultarse ni borrarse.
- Al inspeccionarlos, se ve que están protegidos (respeta [C-03](../07-audit/contradictions.md#c-03): todo es inspeccionable).

### Interacción con la muerte

Con [D-023](../07-audit/decision-log.md#d-023) la muerte devuelve al último santuario y regenera el tramo, así que restaurar el backup de una sala no puede deshacer la penalidad de morir ([R-23](../07-audit/game-breaking-risks.md#r-23) resuelto por diseño). Ver [runs-and-death](runs-and-death.md).
