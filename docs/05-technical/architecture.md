# Arquitectura del motor

> Estado: `PROPUESTA` · Fuentes: [00 §13], [05 §1, §3, §4, §5]

## Objetivo técnico

**No** simular un navegador completo ni ejecutar código arbitrario con acceso irrestricto al juego. Construir un entorno educativo con:

- una **gramática de programación reconocible**;
- un **modelo de objetos**;
- una **API de mundo controlada**.

La arquitectura soporta la promesa de **interacción universal**: el jugador intenta operaciones generales y el motor decide cómo interpretarlas según tipo de objeto, capacidades y subsistema. Así se evita escribir una solución especial por objeto.

## Capas

| Capa | Responsabilidad | Nombre en [00 §13] |
|---|---|---|
| **World State** | Estado **autoritativo** de entidades, materiales, conexiones y sistemas. | — |
| **Object / Component Model** | Identidad, propiedades, capacidades y módulos funcionales. | Object Model |
| **Code Input** | Editor, comandos guiados, herramientas de inspección, acciones de NAVI. | Input Layer |
| **Parser** | Análisis sintáctico, resolución de referencias/selectores, identificación de operaciones, detección de errores. | Parser / Interpreter |
| **Sandbox Runtime** | Ejecución limitada de instrucciones permitidas. | Parser / Interpreter |
| **Capability Resolver** | Determina si el objeto soporta la operación (capacidades, permisos, tipos). | Capability System |
| **Domain Systems** | HTML-like structure, CSS-like presentation, JS behavior, physics, materials, events, rendering, layout. | World Systems |
| **Feedback & Discovery** | Diagnósticos, historial de cambios, registro de descubrimientos. | Feedback Layer |

```
 ┌─────────────┐   ┌────────┐   ┌─────────┐   ┌────────────┐   ┌──────────────┐
 │ Code Input  │──►│ Parser │──►│ Sandbox │──►│ Capability │──►│ Domain       │
 │ editor/NAVI │   │        │   │ Runtime │   │ Resolver   │   │ Systems      │
 └─────────────┘   └────────┘   └─────────┘   └────────────┘   └──────┬───────┘
        ▲                                                             │
        │            ┌────────────────────┐    ┌─────────────┐        │
        └────────────│ Feedback &         │◄───│ World State │◄───────┘
                     │ Discovery          │    │ (autoritat.)│
                     └────────────────────┘    └─────────────┘
```

## Flujo de ejecución

1. El jugador selecciona un objeto o escribe una instrucción.
2. El **parser** valida la sintaxis y construye una representación de la operación.
3. El **runtime** resuelve el objetivo: selector, ID o referencia.
4. Se identifica el **dominio** de la operación: estructura, presentación, comportamiento o física.
5. El **resolver** consulta capacidades, permisos y tipos.
6. La operación **se aplica** si corresponde.
7. Los **sistemas afectados** actualizan el estado.
8. La capa de **feedback** informa qué ocurrió y por qué (estado de resultado: ver [universal-interaction](../03-systems/universal-interaction.md#estados-de-resultado)).

### Ejemplo: CSS sobre una roca

- `background-color: red` → ¿la roca tiene representación visual compatible? Con `Renderer`: cambia el color. Si no expone la propiedad o el renderer no la interpreta: `Unsupported` o `NoEffect`.
- `display: flex` → no convierte automáticamente la roca en contenedor si no tiene la capacidad. Sintaxis válida, efecto no aplicado.

## Pendiente

- **Motor y plataforma** — [Q-01](../07-audit/open-questions.md)
- **Mundo como documento** (cómo un selector CSS resuelve entidades) — [G-01](../07-audit/gaps.md#g-01), [Q-04](../07-audit/open-questions.md)
- Serialización del modelo de objetos [00 §17]
- Guardado y persistencia — [G-05](../07-audit/gaps.md#g-05)
- Historial causal (log de eventos para feedback y Discoveries) — [G-19](../07-audit/gaps.md#g-19)
