# Modelo de entidad: propiedades, capacidades y componentes

> Estado: `PROPUESTA` (los nombres pueden cambiar; la separación propiedades/capacidades/componentes es el punto importante) · Fuentes: [03 §5, §6], [05 §2], [00 §13]

Una entidad **no es solo un sprite**: puede tener representación visual, forma física, propiedades de material, comportamiento y capacidades. Expone una identidad y un conjunto de características consultables.

## Campos

| Campo | Propósito | Ejemplo |
|---|---|---|
| `id` | Identificador estable. | `STONE_WALL_042` |
| `type` | Clase o tipo de entidad. | `stone_wall` |
| `properties` | Valores consultables/modificables (tipados). | `hardness`, `temperature`, `state` |
| `capabilities` | Sistemas con los que puede interactuar (contratos con interfaces explícitas). | `Renderable`, `Solid`, `Destructible` |
| `components` | Módulos funcionales adjuntos. | `PhysicsBody`, `Renderer`, `Script` |
| `connections` | Relaciones con otras entidades. | node links, power links |
| `state` | Estado actual del objeto. | `active`, `frozen`, `burning` |

## Ejemplo canónico

```json
{
  "id": "STONE_WALL_042",
  "type": "stone_wall",
  "properties": {
    "material": "stone",
    "hardness": 80,
    "temperature": 18,
    "state": "solid",
    "destructible": false
  },
  "capabilities": ["Renderable", "Solid", "TemperatureSensitive", "MaterialReactive"],
  "components": ["Renderer", "PhysicsBody", "MaterialComponent"]
}
```

## Capacidades

Las capacidades son **contratos** que declaran qué puede hacer un objeto dentro del motor. Evitan programar una solución especial por objeto y permiten que las herramientas se apliquen de forma general.

| Capability | Significado |
|---|---|
| `Renderable` | Tiene representación visual y responde a propiedades de presentación. |
| `Solid` | Participa en colisiones o bloquea el paso. |
| `Destructible` | Puede recibir daño o ser eliminado mediante reglas compatibles. |
| `TemperatureSensitive` | Responde a cambios de temperatura. |
| `MaterialReactive` | Participa en interacciones químicas o materiales. |
| `Interactable` (Clickable) | Puede recibir interacciones del jugador. |
| `LayoutContainer` | Puede organizar elementos hijos. |
| `Scriptable` | Tiene comportamiento controlado por scripts. |
| `Movable` | Puede cambiar su posición física. |
| `Conductive` | Transmite electricidad o señales. |

## Notas de auditoría / pendientes

- ⚠️ **Redundancias a resolver**:
  - `state` aparece como **campo** de entidad (`active`, `frozen`, `burning`) y como **propiedad** (`"state": "solid"`). Son dos cosas distintas (estado de comportamiento vs. estado de la materia). Propuesta: `properties.phase` (solid/liquid/gas) y `state` como conjunto de flags.
  - `destructible` es **propiedad** (`false`) y también **capacidad** (`Destructible`). ¿Cuál manda? Si una roca tiene `destructible: false` pero capacidad `Destructible`, ¿qué significa `setProperty("destructible", true)` sobre un objeto sin la capacidad? Ver [Q-08](../07-audit/open-questions.md).
  - `Solid` (capacidad) vs. `state: "solid"` (propiedad): nombres que colisionan.
- ⚠️ Falta en el modelo: **permisos por propiedad** (lectura, escritura, rango válido, nivel de acceso requerido, costo) — crítico para [R-01](../07-audit/game-breaking-risks.md#r-01).
- ⚠️ Falta: visibilidad de propiedades por herramienta (algunas requieren inspección avanzada [03 §10]).
- ⚠️ Falta: relación entidad ↔ nodo del "documento" (tag, `class`, padre/hijos) — [G-01](../07-audit/gaps.md#g-01).
- ⚠️ Falta: flag de **objeto crítico/protegido** para evitar softlocks — [R-09](../07-audit/game-breaking-risks.md#r-09).
- ⚠️ El jugador también es una entidad. ¿Qué propiedades suyas son accesibles? — [R-03](../07-audit/game-breaking-risks.md#r-03).
- Serialización de objetos, componentes, propiedades y capacidades: `PENDIENTE` [00 §17].
