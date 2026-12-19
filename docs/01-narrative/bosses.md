# Jefes y antagonismo sistémico

> `FIRME` estructura de las pruebas ([D-017](../07-audit/decision-log.md#d-017), [D-036](../07-audit/decision-log.md#d-036), [D-043](../07-audit/decision-log.md#d-043), [D-080](../07-audit/decision-log.md#d-080), [D-123](../07-audit/decision-log.md#d-123)). Encuentros concretos: `PROPUESTA` a partir de [01 §6].

## Una prueba por mundo

| Mundo | Prueba | Al completarla por primera vez |
|---|---|---|
| W0 | Inspeccionar los cristales y devolver el núcleo al primer santuario. Reintento local, sin programación. | N y acceso a HTML. |
| W1 | The Broken Architect es el Mastery de HTML. | A y acceso a CSS. |
| W2 | The Shapeshifter es el Mastery de CSS. | V y acceso a JS. |
| W3 | The Executor es el Mastery de JS. | I, [confrontación](story.md) y Root al entrar en W4. |
| W4 | Resolver la síntesis de las tres capas **sin Root**. | Acceso al enfrentamiento separado con NULL. |

Hay un santuario antes de cada prueba y de NULL, salvo W0, donde se repara el propio santuario ([D-123](../07-audit/decision-log.md#d-123)). El jugador observa, pausa para editar y luego ejecuta y sobrevive ([D-007](../07-audit/decision-log.md#d-007)). NAVI solo da pistas durante el Mastery; no se pegan recetas, no hay Root ni intervención adaptativa. No se repite la evaluación tras vencer al jefe. Se verifica un estado derivado del escenario, no una secuencia de líneas ni un valor editable de vida ([D-086](../07-audit/decision-log.md#d-086)).

## Cómo se gana cada encuentro

- **The Broken Architect:** sus salas se desprenden y se reagrupan. Identificar padres e hijos, reparar conexiones y dejar cada módulo esencial bajo el contenedor que lo alimenta. Vale cualquier árbol compatible que mantenga comunicados los módulos.
- **The Shapeshifter:** recuperar la vista del escenario y descubrir qué regla gana en la cascada. La prueba se supera si las plataformas `LayoutBound` conservan una ruta transitable en dos configuraciones. Cambiar solo la imagen no alcanza ([D-011](../07-audit/decision-log.md#d-011)).
- **The Executor:** observar el ciclo de una fábrica y reorganizar la respuesta a sus señales. La máquina debe procesar una entrada válida y detenerse al faltar un componente, aun si las señales llegan en otro orden.
- **Síntesis:** construir el panel de *Energy Reactor*, distribuir los controles y lograr que respondan a dos estados de carga. No requiere contenidos opcionales.
- **NULL:** combina las tres capas y ofrece restaurar el sistema sin intervención humana. Root permite depurar únicamente las partes expuestas, no asignar la victoria. Las intervenciones posibles dependen de lo restaurado, la corrupción y los conocimientos adquiridos. Ver [finales](endings.md).
