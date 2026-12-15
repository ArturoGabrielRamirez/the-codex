# Auditoría de diseño

Esta carpeta registra todo lo que **impide** que la documentación sea una especificación completa y consistente.

| Archivo | Prefijo | Qué contiene |
|---|---|---|
| [contradictions.md](contradictions.md) | `C-xx` | Afirmaciones de las fuentes que se contradicen entre sí o con un principio firme. |
| [game-breaking-risks.md](game-breaking-risks.md) | `R-xx` | Mecánicas que, tal como están, permiten **romper** el juego (exploits, softlocks, estrategias dominantes, colapso pedagógico). |
| [gaps.md](gaps.md) | `G-xx` | Sistemas o definiciones que no existen y se necesitan para construir. |
| [open-questions.md](open-questions.md) | `Q-xx` | Preguntas para el diseñador, priorizadas. Cada `C`, `R` y `G` se resuelve contestando una o más `Q`. |
| [decision-log.md](decision-log.md) | `D-xxx` | Decisiones tomadas (inmutables; una decisión nueva puede reemplazar a otra). |
| [ideas.md](ideas.md) | `I-xx` | Ideas guardadas para re-explorar, sin decidir. |

## Severidad

- 🔴 **Bloqueante** — no se puede programar el sistema afectado sin resolverlo.
- 🟠 **Alta** — rompe el juego o la pedagogía si se ignora, pero se puede prototipar alrededor.
- 🟡 **Media** — inconsistencia o hueco de contenido.

## Flujo de resolución

1. Se responde una `Q-xx`.
2. Se crea `D-xxx` en el decision log con la respuesta, alternativas descartadas y motivo.
3. Se actualizan los documentos afectados (estado `PENDIENTE` → `FIRME`).
4. Se marcan las `C`/`R`/`G` relacionadas como **Resuelta → D-xxx**.

## Estado actual (2026-12-15, vertical slice en especificación)

| Tipo | Total | Abiertos (incluye parciales y borradores) |
|---|---|---|
| Contradicciones | 23 | 1 |
| Riesgos | 53 | 3 |
| Huecos | 20 | 10 |
| Preguntas | 93 | 3 (+ 2 en ideas, Q-16 parcial) |
| Decisiones | 108 | — |
| Ideas guardadas | 4 | — |
