# Roadmap de prototipado

> Estado: `PROPUESTA` · Fuentes: [05 §13], [00 §17]

| # | Prototipo | Qué prueba |
|---|---|---|
| P1 | **Movimiento y mundo** | Explorar una zona y reconocer objetos. |
| P2 | **Inspección** | Seleccionar entidades y ver propiedades/capacidades. |
| P3 | **CSS-like** | Modificar presentación con resultados visibles. |
| P4 | **JavaScript API** | Cambiar un comportamiento o propiedad del mundo. |
| P5 | **Materiales** | Añadir unas pocas interacciones físicas composables. |
| P6 | **Quest abierta** | Una misión con soluciones alternativas y evaluación por resultado. |
| P7 | **Codex + NAVI** | Documentar aprendizaje y asistencia con revisión. |
| P8 | **Vertical slice** | Integrar todo en una experiencia breve. |

Siguientes pasos recomendados por la fuente [00 §17]: diseñar un prototipo de **una quest con al menos tres soluciones distintas** y construir **una vertical slice pequeña antes de producir muchos mundos**.

## Notas de auditoría

- ⚠️ **No hay prototipo HTML-like**, aunque el MVP incluye un subconjunto de HTML y World 1 es HTML — [C-09](../07-audit/contradictions.md#c-09). Propuesta: insertar "P2.5 — HTML-like: crear/agrupar nodos" o fusionarlo con P3 como "Document-like".
- ⚠️ P1 depende de decidir motor/plataforma — [Q-01](../07-audit/open-questions.md).
- ⚠️ P3 depende de resolver CSS vs. colisión — [Q-06](../07-audit/open-questions.md).
- ⚠️ P4 depende de la matriz de permisos — [Q-08](../07-audit/open-questions.md).
