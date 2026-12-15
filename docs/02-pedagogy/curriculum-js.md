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

## Notas de auditoría

- ⚠️ **Dos APIs para lo mismo**: "DOM" (`document.getElementById`, estándar real) y "World API" (`world.getObject`, ficticia). Hay que decidir si son la misma cosa con dos caras o dos sistemas distintos, y cuál se enseña primero. Enseñar el DOM real es más transferible al mundo real. Ver [G-01](../07-audit/gaps.md#g-01) y [Q-04](../07-audit/open-questions.md).
- ⚠️ Loops + timers = automatización persistente: riesgo de bots que farmean o resuelven todo — [R-07](../07-audit/game-breaking-risks.md#r-07).
- ⚠️ Loops infinitos (`while(true)`) — [R-14](../07-audit/game-breaking-risks.md#r-14).
- Faltan conceptos: `addEventListener` explícito, `return`, scope, `null`/`undefined` (¡gran oportunidad narrativa con **NULL**!), errores/excepciones y depuración (`console.log` como herramienta de inspección), comparación `==` vs `===`.
