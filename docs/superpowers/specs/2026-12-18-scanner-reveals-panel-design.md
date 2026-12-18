# `/scan` ubica lo oculto y la luz revela el panel: diseño

> Estado: `PROPUESTA` implementada · Frente B, Horacio · Registrada como [D-148](../../07-audit/decision-log.md#d-148) · Nace de [I-24](../../07-audit/ideas.md)

## Intención

La [primera creación](../../06-production/vertical-slice-spec.md#la-primera-creación-d-114-d-125) empieza con el Scanner descubriendo un panel que espera un `id`. Hoy el panel se dibujaba desde el inicio, así que el Scanner no cumplía ningún papel. Se quiere que **escanear sea el primer paso de la ruta de la luz**, que el jugador lo descubra sin depender de NAVI (todavía no existe) y que el Scanner tenga un verbo propio.

## Objetivos

- El panel de luz nace oculto y el Scanner no lo elige hasta que el jugador lo ubica.
- Ubicarlo es una acción deliberada: el comando `/scan` en la línea del Hacker Mode.
- `/scan` muestra el **contorno tenue** de lo oculto en el radio del Scanner (280 px); el cuerpo sigue oculto.
- Una secuencia breve (anillo menta que crece y se desvanece) acompaña al comando.
- Lo ubicado queda ubicado. La luz revela el cuerpo del panel.
- El mecanismo es genérico: `SIGN_01` y otros secretos lo reutilizan.

## No objetivos

- Volver a ocultar el panel al reiniciar la práctica o descansar en el santuario (Integración).
- Costo, espera o alcance variable de `/scan`: es gratis y de radio fijo, de momento.
- Más comandos (`/restore` de [Q-125](../../07-audit/open-questions.md#q-125) queda aparte).
- Invitación de NAVI, haz de luz, destello, sonido.

## Antiobjetivos

- Que el panel se vea o se lea sin haber escaneado.
- Que ubicar el panel sea obligatorio: crear `light-btn` sin escanear debe encender la luz igual.
- Que un comando mal escrito cueste Energy o borre la línea.

## Enfoques considerados

| Enfoque | Contra |
|---|---|
| Revelar al acercarse | Sin acción del jugador; el Scanner sigue siendo un adorno |
| Revelar al abrir el modo con el panel marcado (primera versión, descartada) | No da ninguna pista de que hay algo que escanear; depende de NAVI |
| Contorno tenue siempre visible al estar cerca | Es pasivo: el Scanner no gana un verbo |
| **`/scan` en el Hacker Mode** (elegido) | Dos pasos más y una segunda gramática antes del primer HTML: se mide con V-8 en el playtest |

## Diseño

- **Contrato** (`codex_core`): `Unscanned` (oculto; quien lo crea pone también `Visibility::Hidden`) y `Located` (ubicado con `/scan`).
- **Comando** (`codex_hack`, `scan_command.rs`): una línea que empieza con `/` no es HTML (`editor.rs` la deja pasar). `parse_command` reconoce `/scan` sin distinguir mayúsculas ni espacios; otro valor es `Unsupported` («comando desconocido… Por ahora: /scan»), gratis y conserva la línea. `/scan` marca `Located` a los `Unscanned` a 280 px o menos, vacía la línea y lanza el anillo (marco cuadrado de 0,6 s, de interfaz).
- **Scanner** (`scanner.rs`): no elige un `Unscanned` sin `Located`; con el panel abierto, al ubicar algo vuelve a ordenar y marca el más cercano. Un contorno tenue (`Ghost`, siempre visible aunque el padre esté oculto) rodea a los ubicados y se quita al revelarse.
- **Ayuda** (`panel.rs`): `[/scan] Escanear` en el pie.
- **Mundo** (`codex_world`): el panel nace con `Unscanned` y `Visibility::Hidden`; al encenderse la luz se le quitan ambos.

## Llamadas mías, a revisar

- La luz revela el cuerpo (no hay otra causa en la slice; encaja con `SIGN_01`, que la luz revela).
- Anillo cuadrado, no circular (un círculo pide malla o shader).
- `/scan` solo ubica lo que aún no está ubicado; repetirlo es inofensivo.
- Marca solo si es lo más cercano; si no, el jugador usa `↓`/`↑`.

## Riesgos y pendientes

- V-8 mide si los dos pasos extra cansan; si sí, `/scan` puede marcar solo.
- Con secretos que no deban spoilearse (`SIGN_01`) hará falta costo o espera.
