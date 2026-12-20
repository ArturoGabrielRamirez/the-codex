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

## Protocolo de la primera prueba (D-124–D-128)

`PROPUESTA` para la [slice](vertical-slice-spec.md). No extrapolar resultados de HTML a CSS o JS. Las preguntas generales anteriores también sirven para futuras etapas.

**Antes de invitar jugadores:** probar cada ruta de la pared sin Tokens, con y sin la madera del cofre, y tras morir. Verificar que un `id` incorrecto se puede corregir sin nuevo cobro, que el backup no duplica la madera ni lo recogido con el frasco o la bolsa ni pistas pagas y que el santuario recupera Energy desde cero. Probar recoger y derramar cada material de la slice (agua, arena, ceniza, madera, piedra), romper un `div` de madera y recuperar su madera, y comprobar que la reserva no repone lo gastado ([D-181](../07-audit/decision-log.md#d-181)). La N, la práctica completada y cualquier marca vista deben sobrevivir al reintento. Probar teclado y mando.

**Sesión:** al menos cinco personas con distintos conocimientos previos. Consigna: «Encontrá cómo llegar al otro lado». No sugerir rutas ni señalar `???`. Observar el primer recorrido. Solo después, si faltó observar V-5 o V-6, ofrecer un botón mal conectado o contrastar dos `div`. Anotar por separado cualquier prueba inducida.

| Registro por sesión | Evidencia |
|---|---|
| V-1, V-2, V-8 | Dispositivo, dificultades de movimiento, primera inspección autónoma y minutos hasta Scanner, lectura, creación y luz. |
| V-3, V-5, V-6 | Qué esperaba que ocurriera, qué cambió al crear y al pulsar, cómo explicó el error y la solidez. |
| V-4 | Primer intento, ruta de salida, variantes propias, intervención de NAVI. No contar la práctica como ruta. |
| V-7, V-9 | Qué recuerda de NAVI y Naranjoso, si vio la inscripción, si entendió que puede volver. |
| V-10 | Muertes, restauraciones, pérdidas percibidas y estrategia tras reintentar. Distinguir una decisión nueva de un simple cambio de cifras ([D-127](../07-audit/decision-log.md#d-127)). |

**Revisión:** ninguna salida puede omitir la primera creación ni quedar bloqueada. Buscar al menos tres rutas espontáneas distintas entre cinco jugadores (V-4). Si una domina, revisar costos y legibilidad antes de añadir contenido. Si crear y pulsar se confunden o morir desalienta probar, ajustar el panel o los reintentos y repetir. Registrar también qué no se pudo observar. No iniciar el MVP automáticamente.
