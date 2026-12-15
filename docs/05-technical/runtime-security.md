# Seguridad y límites del runtime

> Estado: `FIRME` como requisitos · Fuentes: [05 §7, §12]

## Requisitos

1. **No ejecutar código arbitrario** con acceso al sistema operativo o a recursos fuera del juego.
2. Exponer **APIs explícitas** y **permisos por etapa** de progresión.
3. **Validar tipos, rangos y estados** antes de aplicar cambios.
4. **Limitar ciclos, memoria y operaciones costosas.**
5. **Registrar efectos** y ofrecer **reversión** cuando sea coherente con el diseño.
6. **Tratar el código del jugador como entrada no confiable.**

## Riesgos de implementación declarados [05 §12]

- Construir un intérprete completo de HTML/CSS/JS puede ser demasiado costoso → empezar con un **subconjunto** y ampliar.
- Permitir combinaciones generales requiere un **modelo de capacidades sólido** y **pruebas de compatibilidad**.
- La simulación emergente puede ser costosa → activar solo regiones relevantes.
- La libertad total puede trivializar desafíos → diseñar **objetivos y consecuencias**, no bloquear creatividad.
- La IA puede generar soluciones que el runtime no soporta → NAVI opera dentro de la misma API y recibe feedback real del motor.

## Pendiente

- ¿Intérprete propio (AST → operaciones) o motor JS real aislado (p. ej. un intérprete JS embebido / QuickJS / Web Worker)? Depende de [Q-01](../07-audit/open-questions.md) y [Q-02](../07-audit/open-questions.md).
- Presupuesto concreto: instrucciones por tick, profundidad de recursión, timers activos máximos, entidades afectadas por operación — [R-14](../07-audit/game-breaking-risks.md#r-14), [R-04](../07-audit/game-breaking-risks.md#r-04).
- ✅ Al exceder el presupuesto: estado `Overloaded`, corte sin colgar, sobrecalentamiento diegético ([D-085](../07-audit/decision-log.md)). Falta fijar los números del presupuesto.
- Política de **reversión** — [C-12](../07-audit/contradictions.md#c-12), [Q-11](../07-audit/open-questions.md).
