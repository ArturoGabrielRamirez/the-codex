# Runs, muerte y generación de niveles

> Estado: `FIRME` ([D-023](../07-audit/decision-log.md)–[D-028](../07-audit/decision-log.md), [D-030](../07-audit/decision-log.md)–[D-034](../07-audit/decision-log.md))

## Idea

THE CODEX es un **roguelite con progresión pedagógica**: morir cuesta, el mundo se regenera, pero lo aprendido queda y hay pocos **santuarios** que evitan volver al cero absoluto.

```
 World 1                                   World 2
 [Santuario A] ── tramo generado ── [Santuario B] ── tramo generado ── [Santuario C] ...
                        ✝ muerte
                        └─► volvés a Santuario A; el tramo A→B se regenera
```

## Qué pasa al morir

| Cosa | Al morir |
|---|---|
| Posición | Vuelve al **último santuario** |
| Salas del tramo | Se **regeneran** (nuevo layout a partir de plantillas) |
| Monstruos del tramo | Reaparecen ([D-024](../07-audit/decision-log.md)) |
| Comida del tramo | Reaparece ([D-025](../07-audit/decision-log.md)) |
| The Codex, herramientas, llaves, Fragmentos de memoria | **Se conservan** ([D-026](../07-audit/decision-log.md)) |
| Consumibles, materiales, componentes | **Se pierden** |
| Energy | Vuelve a un **valor base**, que sube con mejoras de santuario y con cada Mastery ([D-034](../07-audit/decision-log.md)) |
| Tokens | Se conservan (solo se ganan una vez por quest, [D-028](../07-audit/decision-log.md)) |

Narrativa sugerida: el mundo es un sistema digital; morir es un **reinicio** del sector, y los santuarios son **puntos de restauración** (o "commits") que el jugador va fijando. Encaja con la estética y con NAVI ("restauré desde tu último punto estable").

## Reglas globales de reaparición

> `FIRME` — [D-043](../07-audit/decision-log.md)

### Conceptos

- **Santuario activo de un mundo**: cada mundo guarda **su propio** último santuario activado. No hay un único "último santuario" global.
- **Tramo**: el recorrido entre dos santuarios consecutivos de un mundo.
- **Hub**: zona segura; no se puede morir ahí.

### Reglas

| # | Regla |
|---|---|
| RP-1 | Al morir, se reaparece en el **santuario activo del mundo donde se murió**. |
| RP-2 | Los santuarios son **paso obligatorio**: bloquean el camino hasta repararlos. Así el santuario activo siempre es el último que el jugador cruzó (no se puede "olvidar" activar uno). |
| RP-3 | Pasar por un santuario **ya activado** antes (al volver a un mundo) no requiere repararlo de nuevo: solo actualiza el santuario activo. |
| RP-4 | Al morir se regenera **el tramo que sigue** al santuario de reaparición (salas, monstruos, comida). Los tramos anteriores no cambian hasta la próxima visita. |
| RP-5 | Viajar desde el hub lleva siempre al **santuario 1** del mundo elegido, y el santuario activo de ese mundo pasa a ser el 1. Los tramos de ese mundo **se regeneran** al entrar (visita nueva = mundo nuevo). |
| RP-6 | Hay un santuario **inmediatamente antes de cada jefe y de cada Mastery**: fallar una prueba no cuesta un tramo entero. |
| RP-7 | La penalidad de muerte es siempre la misma ([D-026](../07-audit/decision-log.md)): se conservan Codex, herramientas, llaves, Fragmentos y Tokens; se pierde el resto; la Energy vuelve a su valor base. |
| RP-8 | Lo perdido al morir **no queda tirado** (el tramo se regenera): se pierde. Lo que esté en la **caja segura** de cualquier santuario queda intacto. |
| RP-9 | **La deuda con NULL persiste**: si un tramo tenía una zona tomada por NULL sin recuperar, al regenerarse el tramo se genera de nuevo **una zona de NULL** en él, hasta que se recupere. El medidor de corrupción es global y no se reinicia al morir ([R-35](../07-audit/game-breaking-risks.md#r-35)). |
| RP-10 | **Restaurar backup** de sala no es morir: no mueve al jugador fuera de la sala ni aplica la penalidad ([recovery](recovery.md)). |

### Ejemplo

> Estás en World 3, santuario 6 activo. Volvés al hub y viajás a World 1 para despertar un elemento dormido. Llegás al santuario 1 de World 1 (activo de W1 = S1; W3 sigue guardando S6). Cruzás hasta S3 de W1 y morís en el tramo S3→S4. Reaparecés en **S3 de World 1**, pierdes consumibles y materiales, y el tramo S3→S4 se regenera. Cuando vuelvas a World 3 desde el hub, empezás en su S1 (por RP-5), y al cruzar S2…S6 ya activados no hay que repararlos (RP-3).

## Santuarios

> `FIRME` — [D-030](../07-audit/decision-log.md)

Un **santuario** es una sala **fija, diseñada a mano y segura** (sin monstruos ni peligros) que marca el fin de un tramo. Es el único lugar del juego que no se genera ni se regenera.

### Qué es y qué hace

| Función | Detalle |
|---|---|
| **Punto de reaparición** | Al morir volvés al último santuario activado |
| **Guardado** | La partida se guarda al activarlo |
| **Descanso** | Recarga la Energy **hasta el valor base** (nunca más) ([D-104](../07-audit/decision-log.md)) |
| **Activación** | No se activa solo: hay que **repararlo** usando lo aprendido en el tramo que lo precede (un mini-desafío). Llegar ya prueba que aprendiste |
| **Mejoras** | Ampliar inventario, subir el valor base de Energy o Memory (con recursos ganados en el tramo) |
| **NAVI y The Codex** | Conversación con NAVI (avance de historia), repaso del Codex |
| **Viaje** | Solo el **primer** santuario de cada mundo conecta con el hub ([D-035](../07-audit/decision-log.md)) |
| **Caja segura** | Pocos slots (2–3); lo guardado queda **en ese santuario** aunque mueras. No es compartida entre santuarios ([D-033](../07-audit/decision-log.md)) |

Narrativa: puntos de restauración / "commits" del sistema.

### Cuántos por mundo

Regla: **un tramo (de santuario a santuario) debería durar ~20–40 minutos** la primera vez. Menos, y morir no pesa; más, y repetir aburre ([R-28](../07-audit/game-breaking-risks.md#r-28)). La cantidad sale de la duración del mundo:

| Mundo | Duración estimada (1ª vez) | Santuarios | Comentario |
|---|---|---|---|
| World 0 — The Awakening | 30–60 min | 1 (al final) | Tutorial; el más chico |
| World 1 — HTML | 3–4 h | 5–6 | |
| World 2 — CSS | 4–6 h | 7–9 | Muchos conceptos visuales |
| World 3 — JavaScript | 5–7 h | 8–10 | El más largo y denso |
| World 4 — Synthesis | 3–5 h | 5–7 | Combinación + NULL |
| **Total** | **~16–23 h** | **~26–33** | Más backtracking y secretos |

Duraciones decididas como objetivo ([D-031](../07-audit/decision-log.md)); a validar en playtests.

## Generación de niveles

Funciona como en roguelites conocidos con contenido autorado: **las piezas se diseñan a mano; el orden y la combinación se generan**.

| Pieza | ¿Autorada o generada? |
|---|---|
| Orden de mundos y conceptos | Fijo (World 0 → 4) |
| Salas de quest / puzzle | **Plantilla autorada** + parámetros variables (distancias, alturas, qué material hay, qué propiedades tiene cada objeto) |
| Elementos dormidos ([D-008](../07-audit/decision-log.md)) | Plantillas autoradas que el generador ubica |
| Salas de conexión, plataformeo, recursos | Generadas a partir de módulos |
| Santuarios y Mastery de fin de mundo | Fijos |

### Por qué los puzzles no se generan desde cero

Una quest abierta necesita **≥3 soluciones** que funcionen y ninguna que la trivialice ([D-003](../07-audit/decision-log.md)). Un generador libre no puede garantizar eso: puede crear una sala imposible (softlock) o una que se resuelve sola. Por eso cada plantilla declara qué parámetros puede variar y en qué rangos sigue siendo resoluble, y el generador solo elige dentro de esos rangos.

### Ventaja pedagógica

La variación de parámetros es **práctica de transferencia gratis**: el *Growing Bridge* de la segunda run tiene otro ancho, otro contenedor, otros límites; el jugador no puede repetir de memoria el valor de la vez anterior, tiene que **entender** `width`.

## Variedad y anti-repetición

Objetivo ([D-027](../07-audit/decision-log.md)): que al jugar por sexta vez **no te toque** nada de las cinco anteriores. Se logra con cinco capas que se multiplican entre sí:

| Capa | Qué varía | Ejemplo con *Growing Bridge* |
|---|---|---|
| 1. **Pool de plantillas** por concepto | Varias situaciones distintas que enseñan lo mismo | `width` para cruzar un abismo · `height` para alcanzar una cornisa · `padding` para hacer entrar un objeto en un contenedor |
| 2. **Parámetros** | Valores dentro de rangos válidos | Abismo de 120 a 300 px; el contenedor permite hasta X |
| 3. **Composición** | Dos mecánicas ya aprendidas combinadas | `width` + agua que sube · `width` + sensor de color |
| 4. **Contexto** | Materiales, decorado, monstruos, entradas/salidas | Puente sobre ácido vs. sobre un pozo |
| 5. **Historial** | El generador recuerda lo visto (por partida guardada) y prioriza lo **menos visto** | No repetir plantilla+parámetros de las últimas N runs |

Cuentas de ejemplo: 6 plantillas × 5 rangos de parámetros × 4 composiciones × 4 contextos ≈ **480 variantes por concepto** que el jugador percibe como distintas. Con el historial, tarda mucho en ver una repetida.

**Preguntas de quizzes**: misma idea. Banco de preguntas por concepto + **preguntas paramétricas** (el valor, el selector o el código cambian cada vez: "¿qué ancho final tiene esta caja?" con números nuevos) + historial.

**Costo real**: esto es **contenido**. "Lo más al azar posible" depende de cuántas plantillas y preguntas se escriban por concepto ([R-30](../07-audit/game-breaking-risks.md#r-30)). Recomendación: empezar con 3 plantillas por concepto en el MVP y medir.

**Validación** ([R-27](../07-audit/game-breaking-risks.md#r-27)): cada sala generada pasa por un chequeo automático de que tiene solución antes de mostrarse.

## Recompensas al repetir

[D-028](../07-audit/decision-log.md): Tokens solo la primera vez por quest; en repeticiones, recompensa reducida.

## Restaurar backup de sala dentro de una run

Sigue existiendo para los softlocks ([D-016](../07-audit/decision-log.md)): devuelve **la sala actual** (y el inventario) al estado con que entraste a esa sala. La muerte, en cambio, te saca de la sala y regenera el tramo, por lo que ya no se pueden combinar para esquivar la penalidad ([R-23](../07-audit/game-breaking-risks.md#r-23) queda resuelto por diseño).

## Pendiente

- Números: slots de la caja segura, costo de mejoras, cuánto sube la Energy base por Mastery.
- Monstruos especiales regenerables: tipos y reglas.
