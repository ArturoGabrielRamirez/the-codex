# Runs, muerte y generación de niveles

> Estado: `FIRME` ([D-023](../07-audit/decision-log.md#d-023)–[D-028](../07-audit/decision-log.md#d-028), [D-030](../07-audit/decision-log.md#d-030)–[D-034](../07-audit/decision-log.md#d-034))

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
| Monstruos del tramo | Reaparecen ([D-024](../07-audit/decision-log.md#d-024)) |
| Comida del tramo | Reaparece ([D-025](../07-audit/decision-log.md#d-025)) |
| The Codex, herramientas (también el frasco y la bolsa, vacíos), llaves, Fragmentos de memoria | **Se conservan** ([D-026](../07-audit/decision-log.md#d-026)) |
| Consumibles, materiales, componentes | **Se pierden**, también lo que llevan el frasco y la bolsa ([D-179](../07-audit/decision-log.md#d-179)) |
| Energy | Vuelve a un **valor base**, que sube con mejoras de santuario y con cada Mastery ([D-034](../07-audit/decision-log.md#d-034)) |
| Tokens | Se conservan (solo se ganan una vez por quest, [D-028](../07-audit/decision-log.md#d-028)) |

Narrativa sugerida: el mundo es un sistema digital; morir es un **reinicio** del sector, y los santuarios son **puntos de restauración** (o "commits") que el jugador va fijando. Encaja con la estética y con NAVI ("restauré desde tu último punto estable").

## Reglas globales de reaparición

> `FIRME` — [D-043](../07-audit/decision-log.md#d-043)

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
| RP-6 | Santuario justo antes de la prueba de cada mundo y de NULL. En W1–W3 jefe y Mastery son el mismo encuentro. Excepción: en W0 se reintenta localmente la reparación del primer santuario ([D-123](../07-audit/decision-log.md#d-123)). |
| RP-7 | La penalidad de muerte es siempre la misma ([D-026](../07-audit/decision-log.md#d-026)): se conservan Codex, herramientas, llaves, Fragmentos y Tokens; se pierde el resto; la Energy vuelve a su valor base. |
| RP-8 | Lo perdido al morir **no queda tirado** (el tramo se regenera): se pierde. Lo que esté en la **caja segura** de cualquier santuario queda intacto. |
| RP-9 | **La deuda con NULL persiste**: si un tramo tenía una zona tomada por NULL sin recuperar, al regenerarse el tramo se genera de nuevo **una zona de NULL** en él, hasta que se recupere. El medidor de corrupción es global y no se reinicia al morir ([R-35](../07-audit/game-breaking-risks.md#r-35)). |
| RP-10 | **Restaurar backup** de sala no es morir: no mueve al jugador fuera de la sala ni aplica la penalidad ([recovery](recovery.md)). |
| RP-11 | Al usar un [atajo reparado](../01-narrative/world-map.md), el santuario de destino, si lo hay, se vuelve activo según RP-3. No se reinician los tramos, premios ni deudas. Solo se conectan puntos ya alcanzados con todos los requisitos intermedios cumplidos ([D-113](../07-audit/decision-log.md#d-113)). |
| RP-12 | Los hitos de restauración, atajos y descubrimientos confirmados sobreviven a muerte y regeneración. El mapa recompone los tramos conservando estos nodos y la marca de los secretos vistos ([D-095](../07-audit/decision-log.md#d-095), [D-110](../07-audit/decision-log.md#d-110), [D-126](../07-audit/decision-log.md#d-126)). |

### Ejemplo

> Estás en World 3, santuario 6 activo. Volvés al hub y viajás a World 1 para despertar un elemento dormido. Llegás al santuario 1 de World 1 (activo de W1 = S1; W3 sigue guardando S6). Cruzás hasta S3 de W1 y morís en el tramo S3→S4. Reaparecés en **S3 de World 1**, pierdes consumibles y materiales, y el tramo S3→S4 se regenera. Cuando vuelvas a World 3 desde el hub, empezás en su S1 (por RP-5), y al cruzar S2…S6 ya activados no hay que repararlos (RP-3).

<a id="comparacion-de-mesa"></a>

## Comparación de mesa: distancia al reintento

`PROPUESTA` [Q-118](../07-audit/open-questions.md#q-118). No reemplaza RP-1/4/7/8 ni introduce un selector en la slice. «Hardcore» etiqueta únicamente el control con las reglas actuales. Comparar [la misma caída](../04-content/quests/growing-bridge.md#misma-muerte-dos-reintentos) manteniendo peligros, daño, herramientas, accesibilidad, ayudas y condición de victoria.

| Al morir | Normal hipotético | Hardcore hipotético (control) |
|---|---|---|
| Reintento | Entrada segura de la sala, disposición inicial del intento. No repetir las salas superadas. | Santuario activo del mundo, regenerar el tramo siguiente. |
| Pérdidas en ambos | Consumibles, componentes y materiales transportados. Energy vuelve a la base. | Las mismas pérdidas y Energy base. |
| Conservación en ambos | Codex, herramientas, llaves, Fragmentos, Tokens, habilidades, caja segura, hitos y deuda con NULL. | La misma persistencia, sin borrar la campaña. |

En Normal, descartar el backup previo, aplicar las pérdidas, recomponer la sala con los hechos confirmados y recién entonces crear el nuevo backup. No repetir ofertas aceptadas ni premios únicos. Asegurar salida sin los materiales perdidos. Entrar desde el hub sigue llevando a S1. Restaurar en vida no es morir. Si se aprueba una variante, registrar primero qué RP reemplaza y actualizar [recuperación](recovery.md).

## Santuarios

> `FIRME` — [D-030](../07-audit/decision-log.md#d-030)

Un **santuario** es una sala **fija, diseñada a mano y segura** (sin monstruos ni peligros) que marca el fin de un tramo. Su identidad no cambia al regenerar el tramo, igual que los nodos de retorno importantes ([D-095](../07-audit/decision-log.md#d-095)).

### Qué es y qué hace

| Función | Detalle |
|---|---|
| **Punto de reaparición** | Al morir volvés al último santuario activado |
| **Guardado** | La partida se guarda al activarlo |
| **Descanso** | Recarga la Energy **hasta el valor base** (nunca más) ([D-104](../07-audit/decision-log.md#d-104)) |
| **Activación** | No se activa solo: hay que **repararlo** usando lo aprendido en el tramo que lo precede (un mini-desafío). Llegar ya prueba que aprendiste |
| **Mejoras** | Ampliar inventario, subir el valor base de Energy o Memory (con recursos ganados en el tramo) |
| **NAVI y The Codex** | Conversación con NAVI (avance de historia), repaso del Codex |
| **Viaje** | Solo el **primer** santuario de cada mundo conecta con el hub ([D-035](../07-audit/decision-log.md#d-035)) |
| **Caja segura** | Pocos slots (2–3); lo guardado queda **en ese santuario** aunque mueras. No es compartida entre santuarios ([D-033](../07-audit/decision-log.md#d-033)) |

Narrativa: puntos de restauración / "commits" del sistema.

### Ritmo de prueba ([D-114](../07-audit/decision-log.md#d-114), [D-124](../07-audit/decision-log.md#d-124))

`FIRME`: acercar los primeros reintentos y ajustar la cantidad de santuarios a los tiempos observados. `PROPUESTA`: tiempos de primer recorrido en campaña, sin contar desvíos ni pausas voluntarias. Sustituyen los valores de [D-030](../07-audit/decision-log.md#d-030). W0 mide el camino al primer santuario, no el tiempo de explorar todo el prólogo.

| Zona | Minutos |
|---|---:|
| W0 | 5–10 |
| W1 | 10–15 |
| W2 | 15–20 |
| W3 | 15–25 |
| W4 | 20–30 |
| Desvío difícil opcional | 30–40 |

La campaña mantiene un objetivo orientativo de 16–23 h ([D-031](../07-audit/decision-log.md#d-031)). No se fija una cantidad de santuarios antes de medir. En introducción y práctica se puede recomenzar el ejercicio localmente, sin gastar Tokens ni perder un tramo. Una vez fuera de la práctica se aplican RP-1 a RP-12. Señalizar ese cambio antes de exponer al jugador a daño.

## Generación de niveles

Funciona como en roguelites conocidos con contenido autorado: **las piezas se diseñan a mano; el orden y la combinación se generan**.

| Pieza | ¿Autorada o generada? |
|---|---|
| Orden de mundos y conceptos | Fijo (World 0 → 4) |
| Salas de quest / puzzle | **Plantilla autorada** + parámetros variables (distancias, alturas, qué material hay, qué propiedades tiene cada objeto) |
| Elementos dormidos ([D-008](../07-audit/decision-log.md#d-008)) | Plantillas autoradas que el generador ubica |
| Salas de conexión, plataformeo, recursos | Generadas a partir de módulos |
| Santuarios y Mastery de fin de mundo | Fijos |

### Por qué los puzzles no se generan desde cero

Una quest abierta necesita **≥3 soluciones** que funcionen y ninguna que la trivialice ([D-003](../07-audit/decision-log.md#d-003)). Un generador libre no puede garantizar eso: puede crear una sala imposible (softlock) o una que se resuelve sola. Por eso cada plantilla declara qué parámetros puede variar y en qué rangos sigue siendo resoluble, y el generador solo elige dentro de esos rangos.

### Ventaja pedagógica

La variación de parámetros es **práctica de transferencia gratis**: el *Growing Bridge* de la segunda run tiene otro ancho, otro contenedor, otros límites; el jugador no puede repetir de memoria el valor de la vez anterior, tiene que **entender** `width`.

## Variedad y anti-repetición

[D-127](../07-audit/decision-log.md#d-127) reemplaza la cuota de [D-027](../07-audit/decision-log.md#d-027): priorizar lo menos visto y permitir revisitar lugares conocidos con nuevas herramientas. Las cinco capas son opciones de diseño, no requisitos para cada sala:

| Capa | Qué varía | Ejemplo con *Growing Bridge* |
|---|---|---|
| 1. **Pool de plantillas** por concepto | Varias situaciones distintas que enseñan lo mismo | `width` para cruzar un abismo · `height` para alcanzar una cornisa · `padding` para hacer entrar un objeto en un contenedor |
| 2. **Parámetros** | Valores dentro de rangos válidos | Abismo de 120 a 300 px; el contenedor permite hasta X |
| 3. **Composición** | Dos mecánicas ya aprendidas combinadas | `width` + agua que sube · `width` + sensor de color |
| 4. **Contexto** | Materiales, decorado, monstruos, entradas/salidas | Puente sobre ácido vs. sobre un pozo |
| 5. **Historial** | El generador recuerda lo visto (por partida guardada) y prioriza lo **menos visto** | No repetir plantilla+parámetros de las últimas N runs |

La cantidad de combinaciones no demuestra variedad percibida. Registrar si un reintento provoca otra decisión o solo cambia cifras. Los quizzes paramétricos son opcionales ([D-119](../07-audit/decision-log.md#d-119)). La generación completa queda fuera de la slice ([D-128](../07-audit/decision-log.md#d-128)).

**Validación** ([R-27](../07-audit/game-breaking-risks.md#r-27)): cada sala generada pasa por un chequeo automático de que tiene solución antes de mostrarse.

## Recompensas al repetir

[D-028](../07-audit/decision-log.md#d-028): Tokens solo la primera vez por quest; en repeticiones, recompensa reducida.

## Restaurar backup de sala dentro de una run

El [backup](recovery.md) restaura solo el intento local. Morir invalida ese backup y genera otro al entrar de nuevo, sin recuperar la mochila anterior (R-23).

## Pendiente

- Números: slots de la caja segura, costo de mejoras, cuánto sube la Energy base por Mastery.
- Monstruos especiales regenerables: tipos y reglas.
