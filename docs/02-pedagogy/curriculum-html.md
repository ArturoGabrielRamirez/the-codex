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
| `ul` / `li` | Lista no ordenada y sus ítems. | Ordenar componentes de un mecanismo. | — |
| `form` | Agrupa controles para enviar datos. | Completar y enviar un protocolo. | — |
| `section` | Agrupa contenido temáticamente. | Organizar zonas o módulos de una estructura. | — |

## Notas de auditoría

- ✅ `button` y comportamiento ([D-008](../07-audit/decision-log.md)): el mecanismo **ya tiene un listener** esperando un botón con cierto `id`/`class`; el jugador aporta solo la estructura. En World 3 puede volver y **reescribir ese listener**.
- ✅ Elementos **dormidos** ([D-008](../07-audit/decision-log.md)): World 1 debe sembrar objetos aparentemente decorativos que se despiertan con CSS/JS más adelante. Pendiente: catálogo por zona.
- ⚠️ `ul` "ordenar componentes": `ul` es lista **no ordenada**; para orden semántico corresponde `ol`. Mejor usar `ol` para "secuencias" y `ul` para "conjuntos".
- ⚠️ "Duplicar estructuras" es un vector de duplicación de recursos — [R-05](../07-audit/game-breaking-risks.md#r-05).
- ⚠️ ¿Un `div` creado por el jugador es sólido? Ver [C-02](../07-audit/contradictions.md#c-02).
- Faltan atributos explícitos en el currículo (`id`, `class`, `href`, `src`, `alt`, `type`, `for`) aunque son prerrequisito de CSS (selectores) y JS (`getElementById`). Propuesta: incluir `id`/`class` en World 1.
