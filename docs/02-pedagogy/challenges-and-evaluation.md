# Tipos de desafío, evaluación y mastery

> Estado: `FIRME` (soluciones múltiples, evaluación por resultado) / `PROPUESTA` (resto) · Fuentes: [02 §7, §8, §10], [00 §7, §16], [03 §12]

## Tipos de desafío

| Tipo | Descripción |
|---|---|
| **Environmental** | Resolver un problema directamente en el mundo. |
| **Coding** | Completar o escribir código para obtener un resultado. |
| **Logic** | Predecir resultados, ordenar instrucciones, encontrar errores o razonar sobre condiciones. |
| **Exploration** | Descubrir propiedades, relaciones o materiales ocultos. |
| **Mastery** | Aplicar un conocimiento anterior en una situación nueva. |

## Evaluación sin soluciones únicas

1. Las quests definen un **estado objetivo o condición verificable**, no una secuencia obligatoria de líneas de código.
2. Ejemplo: si la misión es atravesar una roca, se evalúa **si el jugador consiguió pasar** y si la solución **respeta las reglas del escenario**. Vale corrosión, API de comportamiento, ruta alternativa, estructura construida o una combinación.
3. Se distingue el **objetivo principal** de las **consecuencias colaterales**. Una solución puede funcionar pero consumir recursos, activar una alarma o alterar otra parte del escenario. **No es necesariamente un fallo**: es una consecuencia que el jugador aprende a gestionar.
4. Las soluciones alternativas **se aceptan** cuando respetan las reglas del mundo y el objetivo.
5. Ante exploits: **evaluar el objetivo y preservar consecuencias**, en lugar de bloquear toda solución no prevista [03 §12].

> Riesgo declarado [00 §16]: si solo existe una solución aceptada, el sistema contradice su promesa ("libertad falsa").

## Mastery y transferencia

Completar una quest **no** significa automáticamente dominar un concepto. La maestría se infiere de la capacidad de:

- reutilizarlo;
- explicar su efecto;
- detectar **cuándo no aplica**;
- resolver un desafío nuevo con **menor asistencia**.

No debe ser un examen escolar: la comprobación se integra en el mundo (un mecanismo nuevo, una variación de condiciones o una combinación de conceptos).

## Medición del dominio

> `FIRME` [D-083](../07-audit/decision-log.md)

Cada concepto tiene un **nivel de dominio interno** (el jugador no ve números). Suman todos los desafíos que usan ese concepto:

| Fuente | Peso |
|---|---|
| Retos chicos dentro de los niveles (puertas, mecanismos, quizzes) | Muy bajo, de a poco |
| Salas con monstruos resueltas **usando el concepto** | Bajo |
| Fase Challenge | Medio |
| Mastery de fin de mundo | Alto |
| Usar el concepto **por iniciativa propia** en otro contexto | El más alto |

- Las salas **solo de plataformas** no miden conceptos de programación.
- Repetir el mismo reto suma cada vez menos ([D-028](../07-audit/decision-log.md)): no se puede inflar repitiendo.
- **Usos**: NAVI da menos ayuda en lo que dominás y más en lo que te cuesta; el Codex marca el concepto como dominado; los quizzes de repaso eligen lo más flojo; **pesa en parte en el final**.
- **Para el final** cuenta el dominio **alcanzado al terminar**, no los intentos ni las pistas usadas: quien aprendió despacio y con ayuda llega igual ([R-38](../07-audit/game-breaking-risks.md#r-38)).
- Nunca bloquea el avance.

## Notas de auditoría

- ✅ **Resuelto por [D-017](../07-audit/decision-log.md)**: quests abiertas en general; el Mastery de fin de mundo tiene un estado objetivo que solo el concepto del mundo puede producir.
- ~~Tensión resultado vs. demostración~~ — si cualquier ruta es válida, un jugador puede completar todo World 3 usando ácido y nunca escribir un `if`. Pero la fuente también exige que la ayuda "no regale conocimientos críticos que el jugador necesita demostrar para progresar". Ver [C-04](../07-audit/contradictions.md#c-04), [R-10](../07-audit/game-breaking-risks.md#r-10), [Q-12](../07-audit/open-questions.md).
- ⚠️ "¿Respeta las reglas del escenario?" no está definido operativamente. Si el motor permite algo, ¿no lo respeta por definición? Debe aclararse qué solución sería "inválida" aunque el motor la haya permitido.
- ⚠️ El modelo de datos de mastery (qué se mide, dónde se guarda) no existe — [G-13](../07-audit/gaps.md#g-13).
