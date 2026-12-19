# Visión del juego

> Estado: `FIRME` (pilares y modalidad, [D-129](../07-audit/decision-log.md#d-129)) / `PROPUESTA` (resto) · Fuentes: [00 §0, §1, §2], [01 §1], cierre de [00]

## Qué es THE CODEX

Videojuego de **aventura, exploración y plataformas 2D** que enseña **HTML, CSS y JavaScript** mediante la intervención directa sobre un mundo digital vivo, fragmentado, corrupto e incompleto.

**Un solo jugador controla al protagonista.** Todas las rutas se pueden resolver en solitario. NAVI es una compañera guionada, no un segundo jugador ([D-006](../07-audit/decision-log.md#d-006)). La motivación inmediata es sobrevivir, explorar o recuperar algo. Aprender cómo funciona el entorno cambia las opciones disponibles ([D-129](../07-audit/decision-log.md#d-129)).

La programación **no** aparece como ejercicios externos al juego: es la forma de comprender, alterar y reconstruir el entorno. El jugador no recibe poderes arbitrarios: descubre cómo está construido el entorno y aprende a usar sus propias reglas.

El mundo está compuesto por estructuras, objetos, máquinas, criaturas y fenómenos que obedecen reglas. Algunas reglas son físicas o materiales; otras corresponden a estructura, presentación y comportamiento digital. El jugador aprende a distinguirlas y combinarlas.

## Frase de diseño

> **El mundo no te da poderes. Te enseña cómo funciona.**

[D-109](../07-audit/decision-log.md#d-109): diseñar primero una aventura que también quiera jugar alguien que ya programa. La exploración plantea preguntas, el código amplía las acciones y la simulación muestra consecuencias. La historia les da sentido. Las plataformas y la regeneración aportan tensión sin desplazar la experimentación.

Todo se puede inspeccionar. Solo se modifica lo que permiten las herramientas, las capacidades y los permisos del objeto ([D-090](../07-audit/decision-log.md#d-090)). El Scanner indica lo que todavía no se entiende.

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

## Alcance

Cinco mundos, PC primero, español e inglés, desafíos accesibles desde los 15 años y público principal de 20–40 ([D-014](../07-audit/decision-log.md#d-014), [D-060](../07-audit/decision-log.md#d-060)). El objetivo de campaña sigue en 16–23 h, sujeto a pruebas ([D-031](../07-audit/decision-log.md#d-031), [D-124](../07-audit/decision-log.md#d-124)). El primer hito es únicamente la [vertical slice](../06-production/vertical-slice-spec.md), no la campaña ni el MVP ([D-128](../07-audit/decision-log.md#d-128)).
