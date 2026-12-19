# Sistema de interacción universal y estados de resultado

> Estado: `FIRME` (separación de lenguajes, inspección universal) / `PROPUESTA` (resto) · Fuentes: [00 §6, §7], [03 §2, §7, §8], [05 §1, §5]

## Principio

El jugador puede **intentar aplicar cualquier conocimiento aprendido sobre cualquier objeto al que tenga acceso**. No existe una lista cerrada de acciones por objeto ni una "solución oficial única". El resultado depende de:

1. si la **propiedad existe**;
2. si el objeto tiene la **capacidad** correspondiente;
3. qué **subsistema** interpreta la modificación.

Cada intervención se evalúa por las **reglas reales del motor**.

### La libertad está acotada por

- la sintaxis aprendida;
- las APIs expuestas;
- las propiedades disponibles;
- las capacidades del objeto;
- las reglas de cada subsistema.

Aun así, el número de combinaciones es amplio y produce resultados emergentes.

## Reglas

1. Todo objeto **accesible** puede inspeccionarse.
2. Todo objeto puede **recibir intentos** de modificación mediante herramientas aprendidas.
3. No todas las propiedades son compatibles con todos los objetos.
4. Una instrucción sintácticamente válida puede **no producir un efecto útil**.
5. El motor diferencia **validez, aplicación, compatibilidad y resultado**.
6. Las quests evalúan el **estado/resultado**, no una implementación única.
7. Las soluciones alternativas se aceptan cuando respetan las reglas del mundo y el objetivo.

## Las cuatro preguntas del motor

| # | Pregunta | Responsable |
|---|---|---|
| 1 | ¿El código es **válido**? | Parser |
| 2 | ¿La operación fue **aceptada**? | Runtime / permisos |
| 3 | ¿El objeto **soporta** la operación? | Capability Resolver |
| 4 | ¿El resultado **ayuda a cumplir el objetivo**? | Quest evaluator |

## Separación de lenguajes (FIRME — [D-004](../07-audit/decision-log.md#d-004))

La ficción traduce conceptos a acciones del mundo, pero **no debe enseñar una equivalencia falsa**.

| Tecnología | Qué representa técnicamente | Traducción jugable |
|---|---|---|
| **HTML** | Estructura y significado del contenido: nodos, elementos, atributos y relaciones. | Crear, agrupar, anidar, duplicar y conectar estructuras. |
| **CSS** | Presentación y layout de elementos renderizados. | Cambiar colores, tamaños visuales, espaciado, posición, visibilidad y organización. |
| **JavaScript** | Lógica y comportamiento: eventos, estado, cálculos y llamadas a APIs. | Activar mecanismos, automatizar procesos y modificar propiedades del mundo mediante APIs del juego. |
| **Física / materiales** | (Capa del juego, no un lenguaje web) | Reacciones de materiales; solo alterable por simulación o por World API (JS). |

### Ejemplos canónicos

- `background-color: red` sobre una roca: si tiene `Renderer`, cambia el color visible. Si no expone esa propiedad o el renderer no la interpreta → `Unsupported` o `NoEffect`.
- `display: flex` sobre una roca: la sintaxis es válida, pero **no** la convierte en contenedor de layout si no tiene capacidad `LayoutContainer`. Tampoco la convierte "mágicamente" en un contenedor físico.
- CSS puede cambiar la presentación; **no** reduce por sí mismo la dureza. JavaScript puede cambiar la dureza **si el juego expone una API** que lo permita.

[D-011](../07-audit/decision-log.md#d-011): las plataformas `LayoutBound` siguen la geometría de layout y no los cambios puramente visuales. Ver [efectos de CSS](css-world-effects.md).

## Estados de resultado

> `FIRME` [D-084](../07-audit/decision-log.md#d-084), [D-085](../07-audit/decision-log.md#d-085) — 10 estados

| Estado | Cuándo | Ejemplo | Código |
|---|---|---|---|
| **Syntax error** | El código está mal escrito; no se ejecuta. Nunca genera bugs ([D-041](../07-audit/decision-log.md#d-041)) | Falta un paréntesis | `SyntaxError` |
| **Denied** | Sin permiso, sin nivel de acceso o sin Energy suficiente | Cambiar la dureza sin Energy | `Denied` |
| **Valid** | La sintaxis y la operación son válidas | — | `Valid` |
| **Applied** | El cambio ocurrió **ya** en un objeto o sistema | La puerta se abrió | `Applied` |
| **Deployed** | Quedó instalado un script o listener que **actuará después**, cuando pase su evento | `gate.on("activate", …)`: no pasa nada hasta que alguien active la compuerta | `Deployed` |
| **No effect** | Válida, pero sin cambio perceptible o útil | Cambiar el color de algo oculto | `NoEffect` |
| **Unsupported** | El objeto no tiene esa propiedad o capacidad | "Derretir" algo que no reacciona al calor | `Unsupported` |
| **Runtime error** | Falló durante la ejecución | `gate-07` no existe | `RuntimeError` |
| **Overloaded** | Excedió el presupuesto de ejecución; se corta sin colgar el juego y la máquina "se sobrecalienta" | Un `while (true)` sin salida | `Overloaded` |
| **Unexpected behavior** | Funcionó, pero por la simulación afectó a entidades **además de su objetivo directo** (efecto colateral). El motor lo detecta sin conocer la intención del jugador | Derretiste la pared y se inundó la sala | `UnexpectedBehavior` |

Por qué hace falta `Deployed`: sin él, registrar un listener devolvería `NoEffect` (no cambió nada visible), y el jugador creería que su código no sirvió, cuando en realidad quedó esperando su evento.

Un script con varias operaciones devuelve **un resultado por operación** y un resumen.


## Feedback

> Niveles ([D-084](../07-audit/decision-log.md#d-084)): (1) **mundo**: ícono + sonido, inmediato; (2) **NAVI**: una frase corta; (3) **Codex**: la explicación completa. El jugador elige cuánto detalle ver; los primeros mundos muestran más.

La capa de feedback explica **qué se aceptó, qué cambió, qué no tuvo efecto y qué falló, y por qué**, sin convertir el juego en una consola excesivamente técnica [00 §17]. Debe poder entenderse **sin leer documentación externa** [05 §11].

Riesgo: un feedback demasiado explícito revela la solución — [R-16](../07-audit/game-breaking-risks.md#r-16).
