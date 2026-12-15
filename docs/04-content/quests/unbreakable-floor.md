# Unbreakable Floor

> Ubicación: **World 3** ([D-093](../../07-audit/decision-log.md)): usa HTML + CSS + JS + materiales.

> Estado: `PROPUESTA` (quest de referencia para la vertical slice) · Mundo: transversal / vertical slice · Conceptos: inspección, hacking, materiales, World API · Fuentes: [03 §10], [00 §12], [05 §10]

## Situación

El jugador encuentra una **pared o suelo de roca** que bloquea una ruta.

La misión **no** dice "cambiá `hardness` a cero". Plantea el **objetivo**: encontrar una manera de atravesar o superar el obstáculo.

## Objetivo verificable

El jugador llega al otro lado del obstáculo (p. ej. entra en la zona `ZONE_BEYOND_WALL`) respetando las reglas del escenario.

## Entidades

Al inspeccionar, el jugador descubre `STONE_WALL_042` con propiedades: `material`, `hardness`, `temperature`, `state`, `destructible` y `script`. **No todas se revelan de entrada**: algunas requieren una herramienta de inspección más avanzada.

Ver el JSON canónico en [entity-model](../../03-systems/entity-model.md#ejemplo-canónico).

Vertical slice [05 §10]: cámara/sector con la pared, **una terminal, agua, una fuente de calor y una máquina simple**.

## Rutas de solución

| Ruta | Conocimiento usado | Qué aprende el jugador |
|---|---|---|
| Corroer la roca | Ácido + reglas materiales | Resolver mediante simulación física. |
| Modificar dureza | JavaScript + World API | Alterar una propiedad física expuesta. |
| Cambiar presentación | CSS | **Que un cambio visual no necesariamente altera colisiones.** (ruta "fallida" pedagógica) |
| Construir una ruta | HTML + capacidades de estructura | Crear una alternativa en lugar de modificar el obstáculo. |
| Automatizar una máquina | JavaScript + eventos/loops | Usar un sistema existente para resolver el paso. |
| Pedir ayuda a NAVI | Tokens + validación | Delegar una acción y revisar el resultado. |

### Ejemplo de la ruta JS (API ficticia)

```js
const wall = world.getObject("STONE_WALL_042");
wall.setProperty("hardness", 0);
wall.setProperty("destructible", true);
```

Esta API es **ficticia**: no es nativa de JavaScript ni de HTML/CSS. Es una interfaz específica que el juego expone al jugador.

## Qué debe validar la slice [05 §10]

- Si el jugador entiende la diferencia entre **cambiar la apariencia** y **cambiar el comportamiento físico**.
- Si el feedback explica **por qué** una operación válida no produjo el resultado esperado.

## Notas de auditoría / huecos

- 🔴 **Requiere conocimientos de 3 mundos a la vez** (ácido, HTML, CSS, JS API, loops). Como primera experiencia (vertical slice) no respeta el orden World 1→3. — [C-10](../../07-audit/contradictions.md#c-10)
- ⚠️ La ruta JS solo funciona si `hardness` y `destructible` son escribibles. Si **todo** lo es, ninguna pared del juego vuelve a importar — [R-01](../../07-audit/game-breaking-risks.md#r-01). ¿Qué hace el jugador con `hardness: 0`? ¿Tiene una forma de "romper" (un ataque, un pico)? No hay verbo de daño definido — [G-16](../../07-audit/gaps.md#g-16).
- ⚠️ `setProperty("destructible", true)` contradice que `Destructible` sea una capacidad — [entity-model](../../03-systems/entity-model.md#notas-de-auditoría--pendientes).
- ⚠️ Ruta "Construir una ruta" con HTML presupone que estructuras HTML son sólidas — [C-02](../../07-audit/contradictions.md#c-02).
- ⚠️ La ruta "Automatizar una máquina" no especifica qué máquina hace qué (¿un taladro? ¿una grúa?).
- ⚠️ Agua y fuente de calor están en la slice pero **ninguna ruta las usa**. ¿Calor + agua = vapor que...? ¿Choque térmico rompe la roca (calentar y enfriar)? Excelente candidato a **ruta 7 emergente**.
- ⚠️ ¿De dónde saca el jugador el ácido?
- ⚠️ Protección: si el jugador inunda o bloquea la sala, ¿cómo se resetea? — [R-09](../../07-audit/game-breaking-risks.md#r-09)
