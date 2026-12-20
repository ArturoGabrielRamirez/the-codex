# World API (JavaScript)

> Estado: `PROPUESTA` (borrador completo para revisar) · Resuelve [G-07](../07-audit/gaps.md#g-07) · Fuentes: [05 §6, §7], [03 §10] · Base: [D-009](../07-audit/decision-log.md#d-009), [D-010](../07-audit/decision-log.md#d-010), [D-012](../07-audit/decision-log.md#d-012), [D-029](../07-audit/decision-log.md#d-029), [D-084](../07-audit/decision-log.md#d-084)–[D-089](../07-audit/decision-log.md#d-089)

JavaScript modifica el mundo por **dos caras**:

| Cara | Qué toca | Sintaxis | ¿Funciona en un navegador? |
|---|---|---|---|
| **DOM real** | Estructura y presentación de la sala (el documento) | `document.getElementById`, `addEventListener`, `classList`, `style`… | Sí |
| **`world.*`** | Física, materiales, energía y lo propio del juego | `world.getObject(id).setProperty(...)` | ❌ Solo en THE CODEX |

Ambas usan **los mismos `id`**: el elemento `#wall-042` del DOM y `world.getObject("wall-042")` son el mismo objeto visto desde dos lados. El DOM cambia **cómo es y cómo se ve**; `world.*` cambia **de qué está hecho y cómo se comporta físicamente** ([D-004](../07-audit/decision-log.md#d-004)).

## Reglas generales

| Regla | Detalle |
|---|---|
| **Alcance** | Solo objetos de la **sala actual** ([R-04](../07-audit/game-breaking-risks.md#r-04)). Un `id` de otra sala → `RuntimeError` ("no existe en este documento") |
| **Protegidos** | Objetivos de quest y jugador: solo lectura ([D-086](../07-audit/decision-log.md#d-086)) |
| **Permisos** | Cada propiedad tiene ver/cambiar/rango/herramienta/costo ([property-permissions](../03-systems/property-permissions.md)) |
| **Costo** | Editar y previsualizar es gratis. Materializar interactivos, construir sólidos, clonar y cambiar la física usa [recursos](../03-systems/resources.md) según [D-088](../07-audit/decision-log.md#d-088), [D-100](../07-audit/decision-log.md#d-100), [D-102](../07-audit/decision-log.md#d-102) y [D-125](../07-audit/decision-log.md#d-125). El DOM y el editor aplican la misma regla. |
| **Resultado** | Toda llamada de `world.*` devuelve un `ResultState` ([D-084](../07-audit/decision-log.md#d-084)) |
| **Misma API para NAVI** | NAVI y NULL usan exactamente esta API ([05 §7]) |

## Eventos: siempre `addEventListener`

No hay un `obj.on(...)` propio: los eventos del mundo se escuchan con el método real, así lo aprendido sirve afuera.

| Evento | Cuándo | Mundo |
|---|---|---|
| `click` | El jugador interactúa con el objeto (`Interactable`) | W1 (listeners ya puestos) / W3 (propios) |
| `mouseenter` / `mouseleave` | El jugador se para encima o al lado (equivale a `:hover`, [D-077](../07-audit/decision-log.md#d-077)) | W3 |
| `signal` | Llega una señal por una conexión (cable, enlace) | W3 |
| `heat` / `cool` | La temperatura cruza un umbral del objeto | W3 |
| `wet` | Lo toca un líquido | W3 |
| `burn` / `break` | Empieza a arder / se rompe | W3 |
| `enter` / `leave` | Una entidad entra o sale del área del objeto | W3 |

El objeto `event` trae `event.type`, `event.target` y `event.detail` (p. ej. `detail.temperature`, `detail.source`).

## Referencia de `world.*`

### Lectura (gratis)

| Método | Devuelve | Notas |
|---|---|---|
| `world.getObject(id)` | `WorldObject` | `RuntimeError` si no está en la sala |
| `world.getObjects(selector)` | `WorldObject[]` | Mismos selectores que CSS. Tope de resultados (p. ej. 20) |
| `obj.id`, `obj.type`, `obj.state` | string | `state`: `idle`, `burning`, `frozen`, `broken`… |
| `obj.capabilities` | string[] | `["Solid", "Destructible", …]` |
| `obj.getProperty(name)` | valor o `undefined` | Lo que exige herramienta futura devuelve `undefined` y el Scanner lo muestra `???` ([D-090](../07-audit/decision-log.md#d-090)) |
| `obj.position` | `{ x, y }` | Solo lectura (para mover: `move`) |
| `world.room` | `{ id, width, height, flags }` | `flags`: `["night", "low-energy", …]` |
| `world.player` | `{ x, y, health, energy, infected }` | **Solo lectura** ([D-086](../07-audit/decision-log.md#d-086)) |
| `world.energy` | number | Energy disponible del jugador |

### Escritura física (cuesta Energy)

| Método | Qué hace | Requiere | Costo base |
|---|---|---|---|
| `obj.setProperty(name, value)` | Cambia una propiedad física dentro de su rango | Capacidad compatible + permiso | Según la propiedad (p. ej. 1 Energy cada 10 de `hardness`) |
| `obj.move(dx, dy)` | Desplaza un objeto | `Movable` | Según masa y distancia |
| `obj.activate()` | Dispara un mecanismo | `Interactable`, no `Protected` | Bajo (E8 si no tiene corriente) |
| `world.spawn(material, { x, y, amount })` | Genera un material o un objeto | Ese material en el inventario (unidades, o gotas en el frasco o la bolsa) | Usa el material más la Energy del elemento; sin el material no se genera ([D-181](../07-audit/decision-log.md#d-181)) |
| `obj.decompose()` | Desarma un objeto **coleccionable** en sus elementos esenciales | Objeto coleccionable | Bajo ([D-098](../07-audit/decision-log.md#d-098)) |
| `world.signal(id)` | Manda una señal por las conexiones de un objeto | `Conductive` o conexión | Bajo |

Reglas de `spawn` y fabricación ([D-098](../07-audit/decision-log.md#d-098)):
- Lo **derramado** (celdas: agua, arena, ceniza) queda en el mundo y se vuelve a juntar con el frasco o la bolsa; fuego, humo y vapor no se juntan ([D-181](../07-audit/decision-log.md#d-181)).
- Lo **fabricado** (objetos) se recupera **rompiéndolo** o **descomponiéndolo** en sus elementos esenciales.
- Fabricar sin límite está permitido: menos bloqueos a la experimentación.
- **Conservación** ([D-103](../07-audit/decision-log.md#d-103)): descomponer devuelve como máximo los materiales usados; nunca Energy ni Tokens.

### Tiempo (W4)

| Método | Qué hace |
|---|---|
| `world.wait(ms)` | Promesa que se resuelve tras `ms` de tiempo de juego (para `async`/`await`) |

### Root Access (W4, [D-076](../07-audit/decision-log.md#d-076))

| Método | Qué hace | Costo |
|---|---|---|
| `world.sudo(obj, name, value)` | Ignora el **rango** y el **permiso** de una propiedad, una vez, sobre un objeto no `Protected` | Energy alta + enfriamiento |
| `world.room.setRule(name, value)` | Cambia una regla de la sala (`gravity`, `timeScale`, `friction`) dentro de topes | Solo dentro de una ventana `sudo` |
| `world.null` | Acceso al código de NULL (solo en el enfrentamiento final) | — |

## Familias de propiedades y permisos por defecto

| Familia | Ejemplos | Ver | Cambiar | Cómo | Costo |
|---|---|---|---|---|---|
| **Identidad** | `id`, `type`, `material` | Scanner | ❌ | — | — |
| **Estructura** | hijos, atributos, texto | HTML Access | Sí | DOM (W1 editor, W3 JS) | Informativo gratis; interactivos (`button`, `a`, `input`) poca Energy; sólido o de material según material ([D-099](../07-audit/decision-log.md#d-099), [D-100](../07-audit/decision-log.md#d-100), [D-102](../07-audit/decision-log.md#d-102)) |
| **Presentación** | color, tamaño de layout, posición de layout, visibilidad | CSS Override | Sí, con topes | CSS / `element.style` | Gratis |
| **Física** | `hardness`, `mass`, `friction`, `conductivity`, `flammable` | Avanzada | Sí, con rango | `setProperty` (JS Injection) | Energy |
| **Termodinámica** | `temperature` | Scanner | ❌ por código (solo con calor/frío reales) | — | — |
| **Capacidades** | `Solid`, `Destructible`… | Scanner | ❌ (lo que el objeto **es**) | — | — |
| **Protegido** | objetivos de quest, jugador, objetos `Protected` | Sí | ❌ | — | — |

Cada tipo de entidad puede ajustar esta tabla (p. ej. los jefes exponen solo sus puntos débiles).

## Cómo se descubre la API

1. **Inspeccionando scripts que ya existen** en el mundo (los de los mecanismos, [D-008](../07-audit/decision-log.md#d-008), y los de NULL).
2. **NAVI** introduce cada método nuevo en la fase Introduction.
3. **The Codex** guarda cada método aprendido con ejemplo, y marca 🌐 real o 🎮 del juego ([D-009](../07-audit/decision-log.md#d-009)).
4. **Autocompletado** solo de lo que ya aprendiste.

## Tipos (para implementar)

```ts
type ResultState =
  | "SyntaxError" | "Denied" | "Valid" | "Applied" | "Deployed"
  | "NoEffect" | "Unsupported" | "RuntimeError" | "Overloaded" | "UnexpectedBehavior";

interface WorldResult {
  state: ResultState;
  target?: string;          // id afectado
  applied?: unknown;        // valor final (puede ser el tope del rango)
  sideEffects?: string[];   // ids afectados además del objetivo → UnexpectedBehavior
  energyCost: number;
  message: string;          // texto para NAVI / Codex
}

interface WorldObject {
  readonly id: string;
  readonly type: string;
  readonly state: string;
  readonly capabilities: string[];
  readonly position: { x: number; y: number };
  getProperty(name: string): unknown;
  setProperty(name: string, value: unknown): WorldResult;
  move(dx: number, dy: number): WorldResult;
  activate(): WorldResult;
}
```
