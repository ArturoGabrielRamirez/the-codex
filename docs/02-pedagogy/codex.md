# The Codex — memoria de aprendizaje

> Estado: `PROPUESTA` · Fuentes: [00 §4], [02 §9], [01 §3], [05 §9]

The Codex es un **objeto/documento central del juego** y el **registro de conocimiento del jugador**. No es solo una enciclopedia desbloqueable: es una **herramienta que el jugador consulta** cuando necesita recordar sintaxis, comprender una propiedad o revisar un descubrimiento.

Se introduce en World 0 como el objeto que registra hallazgos.

> **Implementado (mínimo):** [D-155](../07-audit/decision-log.md#d-155). Un menú `C` con entradas de tres clases (Habilidad, Concepto y Hallazgo): las tres habilidades del personaje (Hacker Mode, Scanner y Escribir código) están desde el inicio y el resto se desbloquea al descubrirlo, contenido real de HTML, el concepto «Mecanismos que esperan» del grupo MUNDO ([D-173](../07-audit/decision-log.md#d-173)), una entrada por cada resultado que falla (`SyntaxError`, `Denied`, `Unsupported` y `NoEffect`, también en MUNDO, [D-200](../07-audit/decision-log.md#d-200)) y un aviso de 2 s. Quedan fuera las habilidades que se ganan jugando, Quests, References, Recetas, búsqueda, notas, guardado en disco y [G-18](../07-audit/gaps.md#g-18). Crate `codex_book`; contenido en `crates/codex_book/content/`.

## Secciones

| Sección | Contenido |
|---|---|
| **Skills** | Capacidades jugables o herramientas que habilitan nuevas clases de intervención. |
| **Knowledge** | Conceptos, explicaciones, sintaxis, ejemplos y advertencias. |
| **Discoveries** | Interacciones emergentes descubiertas por el jugador, incluidas combinaciones físicas o digitales. |
| **Quests** | Objetivos, pistas, progreso y aprendizajes relacionados. |
| **References** | Relaciones entre conceptos (p. ej. una propiedad CSS y el mecanismo del mundo que la interpreta). |

El Codex tiene además una pestaña **Inventario**, aparte de las entradas: `C` abre en las entradas e `I` directo en el inventario. Con el Codex abierto, la tecla de la pestaña actual lo cierra, la de la otra cambia de pestaña, y `←`/`→` también cambian. Los ítems se recorren con `↑`/`↓`; sobre el elegido, `Enter` equipa el frasco o la bolsa, o guarda el de la mano, y `G` tira una unidad o el recipiente entero al mundo ([D-184](../07-audit/decision-log.md#d-184), [D-185](../07-audit/decision-log.md#d-185)).

## Estructura de una entrada de Knowledge

Cada entrada debería incluir:

1. Nombre
2. Explicación breve
3. Explicación extendida
4. Sintaxis
5. Ejemplo mínimo
6. Ejemplo contextual (in-world)
7. Errores frecuentes
8. Conceptos relacionados
9. Quests donde aparece

Esquema tentativo para código (no decidido):

```ts
interface CodexKnowledgeEntry {
  id: string;                 // "css.width"
  language: "html" | "css" | "js" | "world";
  name: string;
  summary: string;
  details: string;
  syntax: string;
  minimalExample: string;
  contextualExample: string;
  commonMistakes: string[];
  related: string[];          // ids de otras entradas
  quests: string[];           // ids de quests
  unlockedAt?: Timestamp;
}
```

## Recetas ([D-075](../07-audit/decision-log.md#d-075))

Sección donde el jugador guarda fragmentos de su propio código para reutilizarlos. Se pegan en el editor y hay que adaptarlos a cada sala. **No se pueden pegar en los Mastery** ([D-080](../07-audit/decision-log.md#d-080)).

## Requisitos

- **Búsqueda** por lenguaje, concepto, propiedad, objeto o quest.
- Los **descubrimientos emergentes** se registran como conocimiento del jugador, **aunque no estuvieran previstos** como lección formal.

## Pendiente

- ¿Cómo se **detecta automáticamente** un descubrimiento emergente no previsto? (Si no fue previsto, el juego no sabe que es interesante.) Propuesta: registrar toda **primera ocurrencia** de una regla de interacción (par material×material, propiedad×capacidad) usando el historial causal. — [G-18](../07-audit/gaps.md#g-18)
- ¿El jugador puede escribir notas propias en The Codex?
- ¿The Codex es diegético (un libro/objeto que puede perderse, corromperse o ser atacado por NULL) o solo UI?
