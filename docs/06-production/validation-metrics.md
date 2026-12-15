# Métricas cualitativas de validación

> Estado: `PROPUESTA` · Fuentes: [05 §11], [00 §16]

## Preguntas a observar en playtests

1. ¿El jugador intenta **soluciones propias** no sugeridas?
2. ¿Puede **explicar** por qué una propiedad tuvo o no tuvo efecto?
3. ¿**Distingue** entre presentación, estructura, comportamiento y física?
4. ¿**Recuerda** conceptos al volver a un contexto diferente?
5. ¿Usa NAVI como **apoyo** y no como sustituto automático?
6. ¿Encuentra al menos **una solución alternativa** que el diseñador no presentó como principal?
7. ¿Entiende el **feedback sin leer documentación externa**?

## Criterios de calidad (riesgos de diseño a vigilar) [00 §16]

| Riesgo | Criterio de calidad |
|---|---|
| Libertad aparente falsa | Si solo existe una solución aceptada, el sistema contradice su promesa. |
| Simulación impredecible | Reglas consistentes; el feedback permite entender causas. |
| Barrera de sintaxis temprana | Complejidad por capas, con herramientas de apoyo. |
| NAVI resuelve todo | Preservar agencia y necesidad de comprensión. |
| La ficción enseña conceptos incorrectos | Separar estructura, presentación, lógica y física. |
| MVP que simula demasiado | Priorizar un sistema pequeño pero composable. |

## Pendiente

- Telemetría a registrar para medir estas preguntas (intentos por quest, estados de resultado recibidos, uso de NAVI por fase, rutas de solución elegidas).
