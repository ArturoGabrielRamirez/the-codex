# Feedback del código en tres niveles (diseño)

> Estado: aprobado por Horacio · Frente B, Horacio · Tarea **B-FB** del [slice-plan](../../06-production/slice-plan.md) · Fuentes: [vertical-slice-spec](../../06-production/vertical-slice-spec.md) (V-5, «Interfaz en pantalla»), [universal-interaction](../../03-systems/universal-interaction.md#feedback), [D-084](../../07-audit/decision-log.md#d-084), [D-128](../../07-audit/decision-log.md#d-128), [D-155](../../07-audit/decision-log.md#d-155), [D-198](../../07-audit/decision-log.md#d-198), [R-16](../../07-audit/game-breaking-risks.md#r-16)

## Intención

Que un error se lea como una pista y no como una traba. Cuando el jugador aplica código o pulsa un botón, se entera de qué pasó por tres vías: un ícono inmediato, una frase de NAVI y una entrada del Codex. Ninguna le dice qué escribir (R-16).

El panel ya muestra el resultado y el motivo puntual («No tenés madera.»). Eso no cambia: NAVI dice qué **clase** de problema es, y el Codex lo explica.

## Alcance

### Entra

- Los cinco resultados que usa la slice: `Applied`, `NoEffect`, `SyntaxError`, `Denied` y `Unsupported`.
- Un ícono provisorio por resultado.
- Ocho frases de NAVI: una para la primera vez de cada fallo y otra para cuando el jugador se traba.
- Cuatro entradas del Codex, una por clase de fallo.
- El caso `lightbtn`: hoy NAVI calla ante un botón equivocado si el jugador no inspeccionó antes la compuerta.

### No entra

- Sonido, que no tiene responsable ([Q-146](../../07-audit/open-questions.md#q-146)).
- Pedir pistas con `Q`, Tokens y el sistema de pistas general ([Q-205](../../07-audit/open-questions.md#q-205)). Las frases de este diseño son gratis y automáticas, y no cierran esa pregunta.
- Elegir cuánto detalle ver (D-084).
- Los otros cinco estados de resultado, el arte definitivo y los cambios en los mensajes del panel.
- Abrir el Codex con el Hacker Mode abierto.

## Nivel 1: el ícono

| Resultado | Forma | Color | Dónde |
|---|---|---|---|
| `Applied` | Tilde | Menta de éxito | Sobre lo creado, y en el panel |
| `NoEffect` | Círculo vacío | Rojo de fallo | Sobre el botón pulsado, y en el panel |
| `SyntaxError` | Signo `!` | Rojo de fallo | Solo en el panel |
| `Denied` | Candado | Rojo de fallo | Solo en el panel |
| `Unsupported` | Cruz | Rojo de fallo | Solo en el panel |

- **En el mundo:** aparece arriba del objeto, dura 1 segundo y se desvanece. Se ve también con la sala a oscuras y con el mundo en pausa. Un `div` que se derrama no deja objeto: el ícono sale donde se derramó.
- **En el panel:** va junto a `resultado:` y dura lo mismo que ese texto.
- Los tres errores que no crean nada no tienen objeto donde mostrarse; por eso van solo en el panel.
- La forma alcanza para distinguirlos sin depender del color.
- Un botón que obtiene respuesta conserva su parpadeo menta y su pulso ([D-174](../../07-audit/decision-log.md#d-174)), sin ícono nuevo.

```
        ○                        resultado: ! SyntaxError
   ┌─────────┐                   (el motivo, como hoy)
   │  botón  │
   └─────────┘
   en el mundo                   en el panel
```

## Nivel 2: NAVI

| Resultado | Primera vez | Trabado |
|---|---|---|
| `SyntaxError` | «Eso no llegó a ser código. Algo quedó a medio escribir.» | «Miralo de a pares: lo que se abre, se cierra. Las comillas también.» |
| `Denied` | «Está bien escrito. Lo que falta es con qué hacerlo.» | «Las palabras no alcanzan. Fijate qué te queda y qué llevás encima.» |
| `Unsupported` | «Eso puede existir, pero acá todavía no lo entienden.» | «Probá con algo que este lugar ya conozca. El Codex tiene anotado qué se puede.» |
| `NoEffect` | «El botón está. Pero nadie contestó.» | «Los mecanismos contestan a un nombre exacto. Mirá las cosas por dentro.» |

`Applied` no suma frases: ya existe la del primer botón.

| Regla | Detalle |
|---|---|
| Trabado | Tres fallos seguidos de la misma clase |
| Repetición | Cada frase sale una sola vez por partida ([D-128](../../07-audit/decision-log.md#d-128)) |
| Cuenta de escritura | `SyntaxError`, `Denied` y `Unsupported`: cuenta cada vez que se aplica la línea. Vuelve a cero al crear algo con éxito, y empieza de nuevo si el fallo es de otra clase |
| Cuenta de `NoEffect` | Cuenta cada botón una sola vez, como en la compuerta. Vuelve a cero solo cuando un botón obtiene respuesta. Crear otro botón no la corta: si lo hiciera, nunca llegaría a tres |
| Cuentas separadas | Un error de escritura no corta la cuenta de `NoEffect`, ni al revés |
| Compuerta | Marcada y todavía cerrada, un botón equivocado usa sus propias líneas ([D-198](../../07-audit/decision-log.md#d-198)) y no estas. Un id que contiene `light` sí usa estas |
| Globo ocupado | La frase espera su turno. Si el problema se resuelve antes de que salga, se descarta sin darse por dicha |
| Comandos | Un comando mal escrito, como `/scna`, muestra su resultado en el panel, pero no hace hablar a NAVI ni desbloquea entradas. `/scan` no corta ninguna cuenta |
| Muerte y `F3` | La muerte vacía la fila y conserva las cuentas y lo dicho; `F3` lo borra todo |

La frase espera su turno por un caso concreto: al crear el primer botón NAVI dice «Eso no estaba ahí hasta que vos lo escribiste.». Si el jugador lo pulsa con ese globo abierto, la explicación del primer `NoEffect` se perdería.

## Nivel 3: el Codex

Cada entrada se desbloquea con el primer fallo de su clase, con el aviso de siempre («Codex: nueva entrada [C]»). Van juntas en el grupo MUNDO, porque los resultados no son de un solo lenguaje.

| Id | Título | Qué explica |
|---|---|---|
| `result.syntax-error` | SyntaxError: no se pudo leer | El código está mal escrito y no se ejecuta. No cuesta nada y la línea se conserva para corregirla. Errores frecuentes: etiqueta sin cerrar, comilla sin cerrar |
| `result.denied` | Denied: no alcanza | Está bien escrito, pero falta Energy o material. No se cobra nada |
| `result.unsupported` | Unsupported: no se entiende | Se pudo leer, pero el juego todavía no lo acepta: una etiqueta, un atributo, un material, texto suelto o dos elementos a la vez. Lista lo aceptado hoy |
| `result.no-effect` | NoEffect: nadie respondió | El botón existe, pero ningún objeto escucha su `id`. Remite a la fila `escucha:` y a la entrada Atributo id |

La entrada «Escribir código» conserva su resumen y suma las cuatro en *Relacionado*. Con el Hacker Mode abierto el Codex no se abre: la entrada queda marcada como no leída.

## Enfoques considerados

| Enfoque | A favor | En contra |
|---|---|---|
| **1. Un aviso común** | Cada parte reacciona por su cuenta y se prueba por separado; es como ya funciona NAVI; el sonido se suma después sin tocar el resto | Pide un cambio chico en `codex_core`, compartido con el frente A |
| 2. NAVI mira el último resultado del panel | Toca menos código | Ese dato se borra al cerrar el Hacker Mode y no guarda cuántos fallos hubo |
| 3. Un módulo central de feedback | Todo queda en un lugar | Duplica las reglas que NAVI ya tiene para no pisarse ni repetirse |

**Elegido por Horacio: 1.**

## Cómo se conecta

| Pieza | Cambio |
|---|---|
| `codex_core` | El tipo con los cinco resultados pasa a ser compartido, y `Happened` suma el aviso de que se aplicó una línea, con su resultado |
| `codex_hack` | El editor emite ese aviso y las entradas que se descubren. Dibuja los íconos del mundo y del panel |
| `codex_navi` | Frases en `lines.rs`; cuentas y reglas en `script.rs` |
| `codex_book` | Cuatro archivos de contenido; la lista del menú tiene ancho fijo, para que entren los títulos |

La pulsación no necesita un aviso nuevo: ya existen `Happened::ButtonWithoutEffect` y `ControlHandled`.

**Para acordar con Arturo:** el cambio en `codex_core`. Según el [team-plan](../../06-production/team-plan.md), lo compartido se acuerda antes. No toca `codex_world`.

## Cómo se prueba

En la sala de pruebas, con `cargo run --locked -p codex_game`:

| Acción | Resultado esperado |
|---|---|
| Crear `<button id="light-btn">Luz</button>` | Tilde sobre el botón y en el panel; NAVI dice solo la línea del primer botón |
| Aplicar `<button>Luz` | `!` en el panel, frase de `SyntaxError` y entrada nueva |
| Aplicarlo dos veces más | Al tercer fallo, la frase de trabado; después, nada |
| Aplicar `<div data-material="wood"></div>` sin madera | Candado, frase de `Denied` y entrada nueva |
| Aplicar `<p>Hola</p>` | Cruz, frase de `Unsupported` y entrada nueva |
| Crear y pulsar `lightbtn` sin haber marcado la compuerta | Círculo sobre el botón, frase de `NoEffect` y entrada nueva |
| Crear y pulsar otros dos botones equivocados | Frase de trabado |
| Marcar la compuerta y pulsar un botón nuevo con otro id | Solo las líneas de la compuerta |
| Escribir `/scna` | Resultado en el panel; NAVI no habla |
| `F3` | El recorrido de NAVI se puede repetir |

**Pruebas automáticas:** cada resultado emite su aviso una vez; cada frase sale una sola vez; la de trabado sale al tercer fallo y no antes; crear con éxito corta la cuenta de escritura y no la de `NoEffect`; volver a pulsar el mismo botón no cuenta; la compuerta y las frases generales nunca comentan el mismo fallo; una frase en espera se descarta si el problema se resolvió; los comandos no cuentan; el ícono aparece donde corresponde y se va; las cuatro entradas cargan y se desbloquean.

**Queda para el playtest:** si alguien nuevo entiende el error sin ayuda (V-5).

## Decisiones tomadas al redactar

Aprobadas con el diseño:

1. Las formas de los íconos y su duración de 1 segundo.
2. Las frases de error esperan su turno en lugar de perderse si el globo está ocupado.
3. La frase de trabado de `NoEffect` cambió. La anterior, «Alguien espera un nombre exacto», sería falsa con todos los mecanismos ya resueltos.
4. Aplicar tres veces la misma línea sin corregirla cuenta como tres fallos.
5. Los comandos quedan fuera de NAVI y del Codex.
6. Las cuatro entradas van en el grupo MUNDO.

## Documentos a actualizar al implementar

`decision-log` (decisión nueva, con el número libre en ese momento), `slice-plan` (B-FB queda parcial: falta el sonido), `vertical-slice-spec` (diálogos), `codex.md`, `open-questions` (nota en Q-205) y `CHANGELOG`.
