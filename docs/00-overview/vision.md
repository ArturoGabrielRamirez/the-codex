# Visión del juego

> Estado: `FIRME` (pilares) / `PROPUESTA` (resto) · Fuentes: [00 §0, §1, §2], [01 §1], cierre de [00]

## Qué es THE CODEX

Videojuego de **aventura, exploración y plataformas 2D** que enseña **HTML, CSS y JavaScript** mediante la intervención directa sobre un mundo digital vivo, fragmentado, corrupto e incompleto.

La programación **no** aparece como ejercicios externos al juego: es la forma de comprender, alterar y reconstruir el entorno. El jugador no recibe poderes arbitrarios: descubre cómo está construido el entorno y aprende a usar sus propias reglas.

El mundo está compuesto por estructuras, objetos, máquinas, criaturas y fenómenos que obedecen reglas. Algunas reglas son físicas o materiales; otras corresponden a estructura, presentación y comportamiento digital. El jugador aprende a distinguirlas y combinarlas.

## Frase de diseño

> **"Everything can be inspected. Everything can be modified. Not everything will react."**

⚠️ La frase promete más de lo que el sistema permite (objetos no accesibles, Root Access, propiedades ocultas). Ver [C-03](../07-audit/contradictions.md#c-03).

## Objetivo pedagógico

No es memorizar sintaxis aislada. Es desarrollar un **modelo mental**:

1. Observar un problema.
2. Formular una hipótesis.
3. Probar una intervención.
4. Leer el resultado.
5. Corregir.
6. Descubrir posibilidades nuevas.

## Promesa doble [01 §1]

La premisa sostiene dos deseos a la vez:

- **Lúdico**: explorar, superar obstáculos, descubrir secretos.
- **Intelectual**: entender cómo funcionan las cosas.

Cada concepto nuevo debe abrir posibilidades que antes no existían.

## Fantasía del jugador [00 §2]

Pasar de ser alguien que apenas puede desplazarse por un mundo incomprensible a ser un **creador** capaz de entender sus reglas y modificar sistemas complejos. La progresión se siente en **lo que el jugador puede hacer**, no en una barra de experiencia.

## Pilares

| Pilar | Descripción |
|---|---|
| Exploración | Recorrer espacios, encontrar rutas, secretos, materiales, terminales y estructuras dañadas. |
| Programación | Aprender conceptos reales y usarlos sobre el entorno. |
| Simulación emergente | Combinar materiales y reglas para producir efectos no guionados. |
| Hacking | Inspeccionar propiedades, conexiones y scripts; intervenir sistemas accesibles. |
| Narrativa | Descubrir el conflicto entre NAVI y NULL y el origen del estado del mundo. |

## Principios firmes [00 §0]

Estos son los únicos elementos marcados como **firmes** en la fuente:

1. **Aprendizaje progresivo.**
2. **Experimentación.**
3. **Soluciones múltiples.**
4. **Separación técnicamente correcta entre HTML / CSS / JS** (ver [universal-interaction](../03-systems/universal-interaction.md)).
5. **Un mundo donde cualquier objeto puede inspeccionarse.**

Registrados como decisiones `D-001`…`D-005` en el [decision log](../07-audit/decision-log.md).

## Síntesis del concepto [cierre de 00]

THE CODEX funciona mejor como un **sandbox sistémico con progresión pedagógica**: el juego enseña un lenguaje, pero el jugador termina usando ese conocimiento de formas que el diseñador no necesita haber previsto una por una.

| Elemento | Rol |
|---|---|
| La aventura | Da contexto y motivación |
| The Codex | Da memoria |
| La simulación | Da consecuencias |
| El hacking | Da agencia |
| NAVI y NULL | Convierten la relación con la automatización en parte del conflicto |

## Decisiones pendientes declaradas en la fuente [00 §0]

Plataforma final · motor · alcance de la simulación · gramática exacta del editor · estructura narrativa completa · balance económico de Tokens. Ver [open-questions](../07-audit/open-questions.md).
