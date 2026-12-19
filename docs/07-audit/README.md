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

## Estado actual (2026-12-19)

| Tipo | Total | Sin cerrar |
|---|---|---|
| Contradicciones | 54 | 15 de C-24 a C-54 ([auditoría del timeline](contradictions.md#auditoría-del-timeline-de-la-slice--2026-12-19) y [auditoría completa](contradictions.md#auditoría-completa-de-docs--2026-12-19)); C-24 a C-29, C-32 a C-36, C-40, C-43 y C-51 a C-53 resueltas |
| Riesgos | 56 | 2 parciales: R-07, R-14 |
| Huecos | 20 | 9, incluidos borradores y parciales |
| Preguntas | 148 | Q-118–Q-120, Q-124–Q-126, Q-132, Q-134, Q-135 y Q-144–Q-147 abiertas, Q-16 y Q-28 parciales, Q-65 en ideas |
| Decisiones | 161 | D-158 reservada para SIGN_01 (rama `feat/sign-01`) |
| Ideas registradas | 39 | 37 guardadas; I-02 e I-33 resueltas |

Las [20 decisiones de cierre](open-questions.md#cierre-conceptual--2026-12-17) se complementan con [cuatro aclaraciones](open-questions.md#aclaraciones-del-cierre). No acreditan pruebas de juego. Las notas originales de cada riesgo describen el problema detectado entonces. Para implementar prevalecen las decisiones posteriores y la [especificación vigente](../06-production/vertical-slice-spec.md).
