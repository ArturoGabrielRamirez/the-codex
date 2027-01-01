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

## Estado actual

| Tipo | Total | Sin cerrar |
|---|---|---|
| Contradicciones | 54 | 5: C-37, C-38, C-41, C-42 y C-45 abiertas; las otras 49, resueltas |
| Riesgos | 56 | 2 parciales: R-07, R-14 |
| Huecos | 20 | 9, incluidos borradores y parciales |
| Preguntas | 213 | Q-118–Q-120, Q-124, Q-125, Q-132, Q-134, Q-135, Q-144, [Q-177](open-questions.md#q-177), [Q-180](open-questions.md#q-180), [Q-181](open-questions.md#q-181), [Q-186](open-questions.md#q-186), [Q-191](open-questions.md#q-191) y [Q-193](open-questions.md#q-193) (parcial) y [Q-199](open-questions.md#q-199) a [Q-213](open-questions.md#q-213) (combate, criaturas, Hacker Mode, proyectiles y primeras etiquetas; Q-199, Q-200, Q-203, Q-209 y Q-212 parciales) abiertas, salvo [Q-210](open-questions.md#q-210), resuelta; Q-16, Q-28 y Q-146 parciales; Q-65 en ideas |
| Decisiones | 206 | la última es [D-206](decision-log.md#d-206) |
| Ideas registradas | 67 | 59 guardadas, con I-35 parcial (B0 a B3 hechos, B4 parcial y B5 pendiente) e I-16 e I-42 parciales; I-02, I-18, I-19, I-22, I-25, I-33, I-49 e I-56 cerradas |

Las [20 decisiones de cierre](open-questions.md#cierre-conceptual--2026-12-17) se complementan con [cuatro aclaraciones](open-questions.md#aclaraciones-del-cierre). No acreditan pruebas de juego. Las notas originales de cada riesgo describen el problema detectado entonces. Para implementar prevalecen las decisiones posteriores y la [especificación vigente](../06-production/vertical-slice-spec.md).
