# Plan de vida, daño y muerte del jugador

> Estado: `PROPUESTA` (sin decidir). Lo que ya es firme sale de [player](../03-systems/player.md), [runs-and-death](../03-systems/runs-and-death.md), la [especificación de la slice](vertical-slice-spec.md) y la [matriz de materiales](../03-systems/materials-matrix.md); lo nuevo está marcado como `PROPUESTA` o como pregunta.

Después de S1 (materiales y colisión del jugador) lo que más destraba es que el jugador tenga **vida**: de ahí salen Naranjoso (muerde, 1 corazón), el fuego que quema ([I-19](../07-audit/ideas.md)), la asfixia ([I-18](../07-audit/ideas.md)) y la reaparición.

## Lo que ya está definido

| Regla | Fuente |
|---|---|
| El jugador tiene vida y puede morir | [player](../03-systems/player.md) |
| La vida está **sellada**: no se modifica por código | [player](../03-systems/player.md), [property-permissions](../03-systems/property-permissions.md) |
| La vida se muestra como **corazones**, arriba a la izquierda | [especificación de la slice](vertical-slice-spec.md#interfaz-en-pantalla) |
| Se parte con **3 corazones** | quests de mesa ([growing-bridge](../04-content/quests/growing-bridge.md), [the-way-home](../04-content/quests/the-way-home.md)) |
| Naranjoso muerde: **1 corazón** | [especificación de la slice](vertical-slice-spec.md) |
| El fuego hace "daño por segundo mientras toca" | [matriz de materiales](../03-systems/materials-matrix.md) |
| En W0, si se muere antes del santuario, se vuelve **al inicio**; en W1 se reaparece en el santuario | [especificación de la slice](vertical-slice-spec.md#muerte-en-la-slice) |
| La muerte no exige repetir el tutorial ni borra lo confirmado | [especificación de la slice](vertical-slice-spec.md#muerte-en-la-slice) |

Fuera de este plan, aunque ya definido: la Energy y su valor base, los santuarios y la regeneración del tramo, la pérdida de consumibles (no hay inventario todavía).

## Alcance de la primera versión

`PROPUESTA`. Tres pasos chicos, cada uno con su PR:

| Paso | Qué construir | Cómo saber que anda |
|---|---|---|
| **H1 · Vida y corazones** | Componente `Health` (3 corazones máximos) en el jugador, evento de daño y curación, corazones arriba a la izquierda. Una tecla de prueba que hace daño. | Perder un corazón se ve en pantalla y la vida no baja de 0 ni pasa del máximo. |
| **H2 · Muerte y reaparición** | Al llegar a 0: se reinicia al punto inicial con la vida llena y la escena como al empezar. Breve pausa o fundido para que se entienda. | Morir no deja el juego en un estado raro (ni material suelto ni el jugador atrapado). |
| **H3 · Daño del entorno** | El fuego quema al jugador: daño mientras toca una llama y un breve período sin recibir más daño después de un golpe. Naranjoso queda para cuando exista. | Pararse en el fuego quita corazones a un ritmo legible; el agua apaga. |

## Decisiones propuestas

`PROPUESTA`, para revisar antes de programar:

- **Corazón entero o medio corazón.** El fuego hace daño continuo y el corazón es una unidad grande. Se propone guardar la vida en **medios corazones** (6 en total al empezar) y mostrar corazones enteros: así un golpe de Naranjoso son 2 y el fuego puede sacar de a 1.
- **Ritmo del fuego.** Medio corazón cada ~0,7 s tocando una llama, con un **período de gracia** de ~1 s tras cualquier golpe (parpadeo del sprite). Los números se ajustan jugando.
- **Los golpes empujan.** Un golpe da un pequeño empujón, igual que la patada ([D-015](../07-audit/decision-log.md)); en H1–H3 solo el fuego, sin empujón.
- **La vida es un componente propio.** Vive en `codex_world` (o en `codex_core` si Horacio lo necesita para el Scanner) y **no** se expone como propiedad editable. Si el Scanner la muestra, es de solo lectura.

## Lo que se queda afuera (por ahora)

Caídas con daño (no están en la slice), ácido y electricidad, ahogo y asfixia ([I-18](../07-audit/ideas.md)), curación (comida, bayas), Energy, santuarios, pérdida de objetos, jefes. Cada uno entra cuando exista lo que lo necesita.

## Preguntas abiertas

| Pregunta | Texto | Propuesta |
|---|---|---|
| [Q-127](../07-audit/open-questions.md#q-127) | ¿Medios corazones o corazones enteros? | Medios por dentro, enteros a la vista |
| [Q-128](../07-audit/open-questions.md#q-128) | ¿Cuánto dura la invulnerabilidad tras un golpe? ¿Aplica al fuego? | ~1 s; el fuego también respeta el período de gracia |
| [Q-129](../07-audit/open-questions.md#q-129) | ¿Se muestra la muerte (animación, fundido) o es un corte? | Fundido breve; la animación de muerte llega con el arte |
| [Q-130](../07-audit/open-questions.md#q-130) | ¿Los materiales de la sala (arena, agua) se reinician al morir? | Sí, la sala vuelve a su estado inicial como en la plantilla de W0 |
| [Q-131](../07-audit/open-questions.md#q-131) | Si el jugador queda atrapado (rodeado de arena) sin poder moverse, ¿muere? | No en H1–H3; revisar con la barra de aire |

## Revisión contra los riesgos

A revisar contra [game-breaking-risks](../07-audit/game-breaking-risks.md) antes de decidir: morir en bucle (reaparecer dentro del fuego o encerrado), perder progreso confirmado al reiniciar la sala, y que el daño de un material no se entienda (necesita feedback, [D-087](../07-audit/decision-log.md)).
