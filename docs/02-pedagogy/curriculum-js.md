# Currículo JavaScript — The Logic

> Estado: `PROPUESTA` · Fuentes: [02 §6], [00 §6, §12]

**JavaScript introduce comportamiento, estado, eventos y automatización.** El jugador aprende a describir **qué** debe ocurrir, **bajo qué condiciones** y **en qué orden**.

Para modificar el mundo físico, el juego ofrece **APIs explícitas** ([world-api](../05-technical/world-api.md)), que son ficticias y propias del juego.

## Conceptos

| Concepto | Aprendizaje | Aplicación jugable | Quest semilla |
|---|---|---|---|
| Variables | Guardar y actualizar valores. | Administrar energía o recursos. | Energy Core |
| Tipos y operadores | Representar datos y operar con ellos. | Calcular carga, cantidad o compatibilidad. | Energy Core |
| Eventos | Responder a acciones o sucesos. | Activar mecanismos al interactuar. | Reactive Button |
| Condicionales | Elegir caminos según una condición. | Abrir una puerta si se cumple un requisito. | Intelligent Gate |
| Loops | Repetir instrucciones. | Activar una secuencia de plataformas. | Repeating Machine |
| Arrays | Representar colecciones ordenadas. | Inventario o lista de componentes. | Inventory |
| Funciones | Agrupar comportamiento reutilizable. | Acciones de guardianes o máquinas. | Guardian |
| Objetos | Agrupar datos y comportamiento relacionado. | Describir entidades del mundo. | — |
| DOM | Consultar y modificar la estructura del documento. | Manipular elementos del entorno representado. | — |
| Timers / async | Coordinar acciones diferidas o asíncronas. | Procesos que tardan, señales o máquinas remotas. | — |

## Aplicación al diseño

El DOM controla estructura y presentación. Las operaciones físicas se exponen por `world.*` y se marcan como propias del juego ([D-004](../07-audit/decision-log.md#d-004), [D-009](../07-audit/decision-log.md#d-009)). Los eventos se escuchan con `addEventListener`. Timers y scripts quedan sujetos al presupuesto y la sala ([D-075](../07-audit/decision-log.md#d-075), [D-085](../07-audit/decision-log.md#d-085)).

Ver [niveles del currículo](philosophy.md) para separar los esenciales de las opciones y los secretos ([D-118](../07-audit/decision-log.md#d-118)).
