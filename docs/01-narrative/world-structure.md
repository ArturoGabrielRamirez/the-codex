# Estructura de mundos y progresión

> `FIRME` estructura de campaña ([D-008](../07-audit/decision-log.md#d-008), [D-010](../07-audit/decision-log.md#d-010), [D-123](../07-audit/decision-log.md#d-123), [D-124](../07-audit/decision-log.md#d-124)). Ambientación y encuentros concretos: `PROPUESTA`.

Cinco grandes etapas. **No es obligatorio** que cada etapa sea un mundo lineal y aislado: puede haber zonas de transición, regresos a lugares anteriores y desafíos que combinen conocimientos. Al desbloquear una herramienta, el jugador debería poder volver a zonas anteriores y descubrir nuevas aplicaciones.

| Etapa | Identidad | Aprendizaje y función | Cambio en la fantasía del jugador |
|---|---|---|---|
| **World 0 — The Awakening** | Despertar y exploración | Movimiento, salto, observación, interacción básica. El mundo parece inerte; el jugador todavía no puede programarlo. | — |
| **World 1 — HTML: The Structure** | Estructura | Crear, agrupar, anidar y conectar elementos. Estructura de documentos y nodos. | "Puedo crear y conectar partes del mundo." |
| **World 2 — CSS: The Appearance** | Presentación | Modificar apariencia, dimensiones, espaciado, posición y organización visual. | "Puedo transformar cómo se organiza y se ve el mundo." |
| **World 3 — JavaScript: The Logic** | Comportamiento | Variables, tipos, operadores, eventos, condiciones, bucles, funciones, arrays, objetos y automatización. | "Puedo hacer que las cosas reaccionen y automatizar sistemas." |
| **World 4 — The Synthesis** | Integración | Combinar estructura, presentación y comportamiento para construir sistemas completos. | "Puedo construir soluciones completas y combinar capas." |

## World 0 — The Awakening (prólogo) [01 §3]

No exige programación. Enseña a explorar, reconocer patrones, interactuar con elementos simples y despertar curiosidad por lo que todavía no se puede modificar.

**Ambientación**: estructuras incompletas, luces que parpadean, mecanismos detenidos y restos de interfaces. NAVI aparece como una **señal fragmentada**, sin revelar todo lo que sabe.

**Objetivos de diseño del prólogo:**

1. Enseñar movimiento horizontal, salto, lectura del espacio y observación.
2. Presentar el **primer objeto que responde** a una interacción.
3. Mostrar que el entorno tiene **capas visibles y ocultas**.
4. Introducir **The Codex** como objeto que registra hallazgos.
5. Cerrar con el descubrimiento de que **el mundo está construido por reglas modificables**.

## Jefe por mundo

Ver [bosses.md](bosses.md): The Broken Architect (HTML), The Shapeshifter (CSS), The Executor (JS), NULL (Síntesis).

## Backtracking y elementos dormidos ([D-008](../07-audit/decision-log.md#d-008))

- Volver a mundos anteriores es **parte central** del diseño, no opcional.
- Cada mundo siembra **elementos dormidos**: parecen decorativos pero esconden propiedades, eventos o estructura que solo se leen/modifican con herramientas posteriores.
- Ejemplos a desarrollar: el botón de *Missing Button* cuyo listener se reescribe en World 3; un cartel con texto del mismo color que el fondo (se lee con CSS); una estatua `Scriptable` sin script asignado (se activa con JS).
- Cada elemento dormido documenta: mundo donde aparece, herramienta que lo despierta, recompensa (sin romper [R-17](../07-audit/game-breaking-risks.md#r-17)).

Propuesta de mapa: [world-map.md](world-map.md).

## Ritmo y regreso

[D-124](../07-audit/decision-log.md#d-124): W0 es breve y de solo lectura. Objetivos de prueba desde el inicio: Scanner antes de 5 min, HTML visible antes de 10 min y primer cambio en W1 a los 10–15 min. No hay límite de tiempo ni penalidad por explorar. La reparación del santuario cierra W0 y entrega la N ([D-123](../07-audit/decision-log.md#d-123)).

[D-095](../07-audit/decision-log.md#d-095), [D-113](../07-audit/decision-log.md#d-113) y [D-126](../07-audit/decision-log.md#d-126): la primera marca `???` apunta a un nodo fijo; los [atajos](world-map.md) permiten volver sin repetir tramos completos. Ver [duraciones de prueba](../03-systems/runs-and-death.md).
