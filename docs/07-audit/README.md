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
| Contradicciones | 54 | 10: C-37, C-38, C-39, C-41, C-42, C-44, C-45, C-49 abiertas; C-46, C-47, C-48, C-50 y C-54 resueltas en esta auditoría |
| Riesgos | 56 | 2 parciales: R-07, R-14 |
| Huecos | 20 | 9, incluidos borradores y parciales |
| Preguntas | 148 | Q-118–Q-120, Q-124–Q-126, Q-132, Q-134, Q-135, Q-144 y Q-146 abiertas; Q-16 y Q-28 parciales; Q-65 en ideas. Q-145 y Q-147 resueltas en esta auditoría |
| Decisiones | 165 | [D-158](../07-audit/decision-log.md#d-158) reservada para SIGN_01 (rama `feat/sign-01`); [D-163](../07-audit/decision-log.md#d-163), [D-164](../07-audit/decision-log.md#d-164) y [D-165](../07-audit/decision-log.md#d-165) nuevas |
| Ideas registradas | 39 | 32 guardadas; I-02, I-18, I-19, I-22, I-25, I-33 e I-35 cerradas |

Las [20 decisiones de cierre](open-questions.md#cierre-conceptual--2026-12-17) se complementan con [cuatro aclaraciones](open-questions.md#aclaraciones-del-cierre). No acreditan pruebas de juego. Las notas originales de cada riesgo describen el problema detectado entonces. Para implementar prevalecen las decisiones posteriores y la [especificación vigente](../06-production/vertical-slice-spec.md).
