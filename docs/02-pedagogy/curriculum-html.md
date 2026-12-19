# Currículo HTML — The Structure

> Estado: `PROPUESTA` · Fuentes: [02 §4], [00 §6, §12]

**HTML enseña estructura y significado**, no estética ni lógica. El jugador aprende que:

- los elementos forman un **árbol**;
- pueden **contener** otros elementos;
- los **atributos** aportan información;
- los **enlaces** conectan recursos o documentos.

**Traducción jugable** [00 §6]: crear, agrupar, anidar, duplicar y conectar estructuras.

## Conceptos

| Concepto | Conocimiento real | Idea de quest / aplicación | Quest semilla |
|---|---|---|---|
| `button` | Control interactivo que representa una acción. | Crear un botón que active un mecanismo. | Missing Button |
| `a` | Enlace a otro recurso o ubicación. | Reconectar dos zonas mediante un vínculo. | Broken Connection |
| `img` | Inserta una imagen como contenido. | Revelar una imagen o recuerdo que aporta una pista. | Forgotten Memories |
| `h1` / `p` | Jerarquía de encabezados y párrafos. | Reconstruir mensajes, señales e instrucciones. | — |
| `div` | Contenedor genérico sin semántica propia. | Agrupar objetos y comprender la jerarquía. | Container |
| `input` | Control para introducir datos. | Ingresar un código en una terminal. | — |
| `label` | Etiqueta asociada a un control. | Mostrar qué dato espera un terminal. | — |
| `ul` / `ol` / `li` | Colecciones sin orden o con orden significativo. | Agrupar piezas o indicar una secuencia. | — |
| `form` | Agrupa controles para enviar datos. | Completar y enviar un protocolo. | — |
| `section` | Agrupa contenido temáticamente. | Organizar zonas o módulos de una estructura. | — |

## Aplicación al diseño

El mecanismo aporta la lógica preexistente ([D-008](../07-audit/decision-log.md#d-008)). El texto es gratuito; el objeto interactivo cuesta Energy al crearlo. Los sólidos heredan del contenedor o consumen el material indicado ([D-100](../07-audit/decision-log.md#d-100), [D-102](../07-audit/decision-log.md#d-102), [D-125](../07-audit/decision-log.md#d-125)). `id` y `class` se presentan antes de los selectores. Usar `ol` para secuencias y `ul` para conjuntos.

Ver [niveles del currículo](philosophy.md) para separar los esenciales de las opciones y los secretos ([D-118](../07-audit/decision-log.md#d-118)).
