# Jefes y antagonismo sistémico

> Estado: `PROPUESTA` · Fuentes: [01 §6]

Los jefes **no son solamente enemigos con barras de vida**. Cada uno expresa una **forma de desorden** en el dominio de programación correspondiente.

| Jefe | Dominio | Comportamiento conceptual |
|---|---|---|
| **The Broken Architect** | HTML | Estructuras incompletas, nodos desconectados y jerarquías rotas. |
| **The Shapeshifter** | CSS | Cambia dimensiones, capas, posiciones y organización visual. |
| **The Executor** | JavaScript | Controla máquinas, secuencias y eventos del entorno. |
| **NULL** | Síntesis | Combina estructura, apariencia y lógica para reescribir las reglas del escenario. |

## Pendiente / problemas

- **No existe sistema de combate, salud, daño ni muerte** del jugador. Sin eso, un jefe no tiene cómo amenazar. — [C-13](../07-audit/contradictions.md#c-13), [G-04](../07-audit/gaps.md#g-04)
- **The Shapeshifter (CSS)** amenaza cambiando dimensiones/posiciones. Si CSS no afecta colisiones (regla firme), sus cambios no pueden afectar físicamente al jugador. Depende de cómo se resuelva [C-01](../07-audit/contradictions.md#c-01).
- ¿Cómo se "derrota" a un jefe? Por [D-007](../07-audit/decision-log.md) el mundo se pausa al editar: los jefes son **puzzles de preparación** (observar el patrón → pausar y escribir/ajustar código → ejecutar y sobrevivir/plataformear).
- ¿El jugador puede hackear al jefe directamente (`boss.setProperty("health", 0)`)? — [R-01](../07-audit/game-breaking-risks.md#r-01)
