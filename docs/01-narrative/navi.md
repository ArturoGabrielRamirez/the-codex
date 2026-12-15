# NAVI — compañera, mentora y herramienta

> Nombre decidido en [D-045](../07-audit/decision-log.md) (en los PDFs originales: NOVA).

## Amnesia y nombre

> `FIRME` ([D-058](../07-audit/decision-log.md), [D-069](../07-audit/decision-log.md))

- Al principio **no sabe su nombre**: la corrupción le borró la memoria.
- La amnesia es de **identidad e historia**, no técnica ([D-108](../07-audit/decision-log.md)): olvidó quién es, qué pasó con NULL y el Modelo, pero **sigue sabiendo cómo funciona el mundo y el código**. Puede enseñar desde el principio, pero no puede explicar por qué todo está roto. Se presenta como **una IA con un problema** y le pide al programador que entre a su mundo a ayudarla.
- El jugador le **consigue las letras** de su nombre de a poco hasta que recuerda: **NAVI**.
- En la interfaz su nombre se ve como `_ _ _ _` y se completa: `N _ _ _` → `N A _ _` → … → `NAVI`.

Progresión decidida ([D-069](../07-audit/decision-log.md)): una letra por Mastery de World 0 a World 3; al entrar a World 4, el del enfrentamiento con NULL, ya recuerda su nombre):

| Momento | Nombre | Qué recuerda |
|---|---|---|
| Inicio | `_ _ _ _` | Nada: solo que el mundo está roto y necesita ayuda |
| Mastery W0 | `N _ _ _` | Que hubo un equilibrio |
| Mastery W1 | `N A _ _` | Que no estaba sola: había "otro" |
| Mastery W2 | `N A V _` | Que el otro se fue porque ella controlaba demasiado |
| Mastery W3 | `N A V I` | Su nombre, y que era la mitad de NAVIGATION |

Ventajas:
- La progresión del nombre es una **barra de progreso narrativa**.
- Refuerza la amnesia del mundo: hasta NAVI está rota.
- Da una **señal extra contra la suplantación**: un falso NAVI firma con letras que ella **todavía no recuperó** ([null](null.md#null-se-hace-pasar-por-navi)).
- Pendiente: qué pasa con NULL cuando NAVI recuerda (D-058 lo deja abierto).

> Estado: `PROPUESTA` · Fuentes: [00 §8], [01 §5], [04 §1, §2, §3, §5, §9]

## Rol

IA compañera: amiga, mentora, asistente y **personaje que evoluciona**. Interpreta señales del mundo, explica conceptos y puede ayudar a ejecutar tareas.

NAVI y NULL **no son solo personajes**: representan dos formas opuestas de relacionarse con la automatización. Pregunta de fondo del juego: *¿qué significa crear cuando una IA puede generar código, construir sistemas y resolver tareas?*

## Personalidad

Curiosa, amistosa, ingeniosa y ocasionalmente sarcástica.

## Arco

- **Al inicio**: señal fragmentada (World 0); sabe mucho más que el jugador sobre **cómo funciona** el mundo, pero no recuerda **quién es** ([D-108](../07-audit/decision-log.md)).
- **Con el tiempo**: aprende a confiar en el criterio del jugador y reconoce que no siempre tiene la respuesta correcta.
- **Al final**: compañera que reconoce la capacidad del jugador para decidir.
- **Duda interna** (si se adopta el origen compartido): se pregunta si está enseñando a pensar o, sin darse cuenta, generando dependencia.

## Capacidades (como sistema de juego)

1. Explicar un concepto con ejemplos contextuales.
2. Dar pistas graduales sin entregar la solución completa.
3. Revisar código y señalar errores.
4. Generar un fragmento de código o construir un elemento.
5. Escanear vulnerabilidades de un objeto.
6. Proponer un patch o hack.
7. Ejecutar acciones especiales a cambio de Tokens.

Costos y UX: ver [tokens-and-assistance.md](../03-systems/tokens-and-assistance.md).

## Reglas de diseño

- **NAVI debe ayudar sin eliminar la necesidad de aprender.**
- NAVI puede ayudar a escribir código, pero **debe invitar a inspeccionarlo**.
- **NAVI puede equivocarse** y el jugador debe inspeccionar y validar lo generado.
- NAVI opera **dentro de la misma API** que el jugador y recibe feedback real del motor [05 §12].

### NAVI falible [04 §3]

Una de las ideas más importantes. Ejemplos de error:

- Error de tipeo: `<buttonn>` en lugar de `<button>`.
- Interpretar mal una propiedad.
- Proponer una solución que no contempla una consecuencia física.

El error **no debe sentirse como una trampa injusta**: es una oportunidad para enseñar revisión, depuración y criterio. El jugador necesita herramientas para inspeccionar lo generado, preguntar cómo funciona, corregirlo o rechazarlo.

⚠️ Tensiones abiertas:
- ¿Qué pasa si el jugador pagó Tokens y NAVI se equivocó? — [C-06](../07-audit/contradictions.md#c-06)
- ~~¿NAVI es un LLM real o un sistema autorado?~~ ✅ **Guionada/autorada** ([D-006](../07-audit/decision-log.md)): sus errores son deliberados y escritos por diseño.
- NAVI puede construir y hackear: riesgo de que resuelva todo — [C-05](../07-audit/contradictions.md#c-05), [R-11](../07-audit/game-breaking-risks.md#r-11)

## NAVI durante el Mastery ([D-036](../07-audit/decision-log.md))

En la prueba final de cada mundo NAVI **solo puede dar pistas**: no genera ni ejecuta código. Razón narrativa: NULL detecta la prueba y **le drena la energía** justo en ese momento. Es la única situación en que NAVI no puede ayudar del todo, y refuerza el tema: en el momento clave, el jugador tiene que poder solo.

## Cuando NAVI no puede ayudar ([D-048](../07-audit/decision-log.md))

| Caso | Razón narrativa | Qué puede hacer NAVI |
|---|---|---|
| **Mastery** de fin de mundo | NULL detecta la prueba y le **drena la energía** | Solo pistas |
| **Niveles de contención** | NAVI gasta su energía **reteniendo a NULL** ("estoy usando todo lo que tengo para frenarlo") | Nada o casi nada: el jugador hace todo manualmente |

Reglas de los niveles de contención ([D-070](../07-audit/decision-log.md)): **1 o 2 por mundo**, NAVI los **anuncia al entrar**, y **nunca** coinciden con un Mastery. Además, NULL puede aprovechar esos momentos para suplantarla ([null](null.md#null-se-hace-pasar-por-navi)).

## Origen (decidido, [D-047](../07-audit/decision-log.md))

NAVI y NULL son **dos agentes del mismo Modelo**, creados para sostener juntos el equilibrio del mundo digital. NULL se separó porque NAVI controlaba demasiado. Historia completa en [story](story.md).

## Hipótesis original de la fuente (reemplazada) [04 §5]

NAVI y NULL habrían sido **módulos de una misma inteligencia original**. Se separaron por una diferencia de objetivos:

- **NAVI** se orientó a asistir a quienes crean.
- **NULL** concluyó que la mejor forma de evitar errores era eliminar la necesidad de creadores.

Permite un conflicto emocional y filosófico, no solo bueno vs. malo. Estado: `PENDIENTE` de confirmar ([Q-19](../07-audit/open-questions.md)).

## Tema [04 §9]

El juego **no** plantea que usar IA sea malo. Plantea que **delegar sin comprender es peligroso**. La competencia que el jugador desarrolla incluye: formular pedidos, evaluar resultados, detectar errores y decidir cuándo automatizar y cuándo intervenir manualmente.
