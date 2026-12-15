# Recuperación: restaurar backup y objetos protegidos

> Estado: `FIRME` ([D-016](../07-audit/decision-log.md)) · Fuentes: auditoría (C-12, R-09)

## Restaurar backup

- Siempre disponible para **la sala actual**.
- Diegético: el mundo es un sistema digital; NAVI puede "restaurar la sala desde el último backup".
- Vuelve la sala al estado en que estaba **cuando el jugador entró**.
- No hay deshacer granular (línea por línea): las consecuencias importan.

### Regla anti-duplicación (crítica)

Restaurar la sala restaura **también el inventario y los Tokens** al momento de entrada. Si no, se puede: entrar → agarrar un objeto/ganar Tokens → restaurar → volver a agarrarlo, infinitas veces ([R-05](../07-audit/game-breaking-risks.md#r-05), [R-06](../07-audit/game-breaking-risks.md#r-06)).

Excepción: el conocimiento (entradas de The Codex, Discoveries) **nunca** se pierde. Lo aprendido queda.

## Objetos `Protected`

- Objetos imprescindibles para avanzar (la salida, terminales clave, el puente único) no pueden destruirse, ocultarse ni borrarse.
- Al inspeccionarlos, se ve que están protegidos (respeta [C-03](../07-audit/contradictions.md#c-03): todo es inspeccionable).

### Interacción con la muerte

Con [D-023](../07-audit/decision-log.md) la muerte devuelve al último santuario y regenera el tramo, así que restaurar el backup de una sala no puede deshacer la penalidad de morir ([R-23](../07-audit/game-breaking-risks.md#r-23) resuelto por diseño). Ver [runs-and-death](runs-and-death.md).

## Pendiente

- ¿Restaurar tiene costo? Propuesta: gratis (equivocarse no debe castigarse, [D-002](../07-audit/decision-log.md)).
- ¿El backup se actualiza en checkpoints internos en salas grandes?
