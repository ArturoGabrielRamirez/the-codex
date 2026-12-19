# Permisos de propiedades (qué se puede cambiar por código)

> Estado: `PROPUESTA` — explica [Q-08](../07-audit/open-questions.md#q-08) · Mitiga [R-01](../07-audit/game-breaking-risks.md#r-01)–[R-04](../07-audit/game-breaking-risks.md#r-04)

## La idea en simple

Cuando el jugador escribe código, **no puede cambiar cualquier cosa de cualquier objeto**. Cada propiedad de cada objeto trae una "etiqueta" que dice:

1. **¿Se puede ver?** (lectura)
2. **¿Se puede cambiar?** (escritura)
3. **¿Entre qué valores?** (rango)
4. **¿Qué herramienta hace falta?** (nivel de acceso: CSS Override, JS Injection, Root…)
5. **¿Cuánto cuesta cambiarla?** (Energy)

Es lo mismo que pasa en un navegador real: desde una página podés cambiar el color de un botón, pero no podés leer las contraseñas guardadas ni tocar otra pestaña. El navegador tiene permisos; el juego también.

## Por qué hace falta

Sin permisos, el ejemplo de la documentación (`wall.setProperty("hardness", 0)`) se generaliza a:

```js
world.getObject("PLAYER").setProperty("gravity", 0);   // volar por todo el juego
world.getObject("BOSS_EXECUTOR").setProperty("health", 0); // jefe derrotado en 1 línea
world.getObject("GATE_07").setProperty("open", true);  // la quest "Intelligent Gate" no existe
```

Todas son válidas y el juego queda roto.

## Ejemplo: la pared de *Unbreakable Floor*

| Propiedad | Ver | Cambiar | Rango | Herramienta | Costo |
|---|---|---|---|---|---|
| `id` | Sí (Scanner) | ❌ | — | — | — |
| `material` | Sí (Scanner) | ❌ | — | — | — |
| `color` (presentación) | Sí | Sí | cualquier color | CSS Override | 0 |
| `hardness` | 🔒 inspección avanzada | Sí | 20–100 | JS Injection | 1 Energy cada 10 puntos |
| `temperature` | Sí (Scanner) | ❌ por código (solo por calor/frío reales) | — | — | — |
| capacidad `Destructible` | Sí | ❌ (es lo que el objeto *es*) | — | — | — |

Resultado: el jugador puede bajar la dureza hasta 20 (no a 0), y eso **combina** con otra ruta (romperla con una máquina, o acelerar el ácido). La pared sigue importando.

## Reglas generales propuestas

| Regla | Qué evita |
|---|---|
| El **jugador** está sellado: nada suyo se escribe por código | [R-03](../07-audit/game-breaking-risks.md#r-03) |
| Las **condiciones de victoria** se calculan, nunca se asignan (la puerta se abre *porque* se cumplió la condición, no porque alguien puso `open = true`) | [R-02](../07-audit/game-breaking-risks.md#r-02) |
| Los **jefes** exponen solo sus "puntos débiles" diseñados | [R-01](../07-audit/game-breaking-risks.md#r-01) |
| El código solo alcanza objetos de **la sala actual** | [R-04](../07-audit/game-breaking-risks.md#r-04) |
| Las capacidades (lo que un objeto **es**) no se cambian; las propiedades (sus **valores**) sí, con límites | Incoherencias del modelo |
| Escribir propiedades físicas **cuesta Energy** | Spam de cambios, estrategia dominante [R-10](../07-audit/game-breaking-risks.md#r-10) |
| Objetos críticos para avanzar están marcados `Protected` | Softlocks [R-09](../07-audit/game-breaking-risks.md#r-09) |

## Reglas firmes anti-exploit

| Regla | Decisión |
|---|---|
| **Objetivos de quest y jugador** | `Protected`: el código los puede leer, nunca escribir. El jugador mejora con objetos y progreso ([D-086](../07-audit/decision-log.md#d-086)) |
| **Clonar elementos** | Copia estructura y estilo, nunca contenido ni recursos; cuesta Energy según el tamaño ([D-088](../07-audit/decision-log.md#d-088)) |

## Cómo se ve para el jugador

Cuando intenta algo no permitido, el feedback lo dice en lenguaje del mundo, sin regalar la solución ([R-16](../07-audit/game-breaking-risks.md#r-16)):

```
> wall.setProperty("hardness", 0)
⚠ Aplicado parcialmente: hardness = 20 (mínimo permitido por la estructura).
```

```
> player.setProperty("gravity", 0)
✖ Denegado: no podés reescribirte a vos mismo.
```

## Para el código

Cada definición de tipo de entidad declara su tabla de permisos (formato tentativo):

```ts
interface PropertyRule {
  read: AccessLevel;           // "scanner" | "advanced" | "html" | "css" | "js" | "root" | "never"
  write: AccessLevel;
  range?: [number, number] | string[];
  energyCost?: (from: unknown, to: unknown) => number;
}
```
