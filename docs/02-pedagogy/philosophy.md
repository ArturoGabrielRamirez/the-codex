# Filosofía pedagógica y escalera de interacción con código

> Estado: `FIRME` (aprendizaje progresivo, experimentación) / `PROPUESTA` (escalera) · Fuentes: [02 §1, §2], [00 §1, §16], [05 §8]

## Filosofía

La programación se enseña como **una herramienta para pensar y construir**. El jugador no debe sentir que abandona el juego para completar una lección.

```
Problema del mundo ──► crea la necesidad de aprender
Concepto aprendido ──► amplía las acciones posibles
Desafío posterior  ──► comprueba que el jugador puede transferirlo
```

### Dos extremos a evitar

1. Dar código completo antes de que el jugador entienda.
2. Exigir escritura libre demasiado pronto (el código como **barrera de sintaxis**, [00 §16]).

La interfaz comienza con **selección y ensamblado** de elementos, avanza hacia **completar fragmentos** y termina en **escritura más abierta**.

## Escalera de interacción con código

| Etapa | Nombre | Qué hace el jugador |
|---|---|---|
| **A** | Reconocer | Identificar etiquetas, propiedades o fragmentos correctos entre opciones. |
| **B** | Ordenar | Ordenar instrucciones o relacionar selector y propiedad. |
| **C** | Completar | Rellenar valores o completar líneas parcialmente escritas. |
| **D** | Modificar | Editar código existente para producir un resultado. |
| **E** | Construir | Escribir una solución con documentación y pistas opcionales. |
| **F** | Transferir | Aplicar conceptos conocidos en un contexto nuevo, sin pasos guiados. |

## Tres niveles de currículo ([D-118](../07-audit/decision-log.md#d-118))

`FIRME`: la campaña siempre ofrece un camino con conceptos esenciales. Los avanzados habilitan otras estrategias. Los secretos recompensan la exploración. Descubrirlos no es requisito para los Mastery. La [gramática disponible](../05-technical/editor-grammar.md) no es una lista de exámenes. La escalera A–F se aplica por concepto.

`PROPUESTA` de distribución para diseñar las misiones:

| Mundo | Esenciales | Avanzados | Ejemplo de secreto |
|---|---|---|---|
| HTML | Árbol, atributos, `id`, `class`, botones y enlaces | Listas, formularios y semántica | Reconstruir una imagen a partir de un recurso descubierto. |
| CSS | Selectores, cascada, dimensiones, visibilidad y flex | Grid, variables y animación | Revelar un mensaje al combinar capas y filtros. |
| JS | Variables, condiciones, eventos, funciones, bucles, arrays y objetos | Métodos de colecciones, temporizadores y excepciones | Reactivar la estatua de un mundo previo. |
| Síntesis | Integración de estructura, presentación y comportamiento | Automatización asíncrona y `:has()` | Coordinar sensores de un archivo oculto. |

Para cada plantilla registrar el mínimo requerido y una salida manual. Un concepto opcional puede mejorar una solución, nunca convertirse en el único camino de campaña.
