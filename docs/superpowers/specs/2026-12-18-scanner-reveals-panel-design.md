# `/scan` revela lo oculto: diseño

> Estado: `PROPUESTA` implementada · Frente B, Horacio · Registrada como [D-148](../../07-audit/decision-log.md#d-148) · Nace de [I-24](../../07-audit/ideas.md)

## Intención

La [primera creación](../../06-production/vertical-slice-spec.md#la-primera-creación-d-114-d-125) empieza con el Scanner descubriendo un panel que espera un `id`. Hoy el panel se dibujaba desde el inicio, así que el Scanner no cumplía ningún papel. Se quiere que **escanear sea el primer paso de la ruta de la luz**, que el jugador lo descubra sin depender de NAVI (todavía no existe) y que el Scanner tenga un verbo propio.

## Objetivos

- El panel de luz nace oculto y el Scanner no lo elige hasta que el jugador lo revela.
- Ubicarlo es una acción deliberada: el comando `/scan` en la línea del Hacker Mode.
- `/scan` **revela** lo oculto en el radio del Scanner (280 px): queda visible para siempre.
- Una secuencia breve acompaña al comando: un anillo menta que crece y se desvanece, y un destello de contorno de 1,5 s sobre lo revelado.
- Escanear es ver; el HTML es actuar: crear `light-btn` hace reaccionar al panel, no hace que aparezca.
- El mecanismo es genérico: `SIGN_01` y otros secretos lo reutilizan.

## No objetivos

- Volver a ocultar el panel al reiniciar la práctica o descansar en el santuario (Integración).
- Costo, espera o alcance variable de `/scan`: es gratis y de radio fijo, de momento.
- Más comandos (`/restore` de [Q-125](../../07-audit/open-questions.md#q-125) queda aparte).
- Invitación de NAVI, haz de luz, destello, sonido.

## Antiobjetivos

- Que el panel se vea o se lea sin haber escaneado.
- Que revelar el panel sea obligatorio: crear `light-btn` sin escanear debe encender la luz igual.
- Que un comando mal escrito cueste Energy o borre la línea.

## Enfoques considerados

| Enfoque | Contra |
|---|---|
| Revelar al acercarse | Sin acción del jugador; el Scanner sigue siendo un adorno |
| Revelar al abrir el modo con el panel marcado (primera versión, descartada) | No da ninguna pista de que hay algo que escanear; depende de NAVI |
| Contorno tenue siempre visible al estar cerca | Es pasivo: el Scanner no gana un verbo |
| Contorno tenue persistente que solo ubica, con el cuerpo revelado por la luz (primera versión de `/scan`, descartada) | El panel quedaba invisible justo cuando había que actuar, y su aparición con la luz no tenía relación con lo que el jugador hacía |
| **`/scan` revela y deja un destello** (elegido) | Dos pasos más y una segunda gramática antes del primer HTML: se mide con V-8 en el playtest |

## Diseño

- **Contrato** (`codex_core`): `Unscanned` (oculto; quien lo crea pone también `Visibility::Hidden`).
- **Comando** (`codex_hack`, `scan_command.rs`): una línea que empieza con `/` no es HTML (`editor.rs` la deja pasar). `parse_command` reconoce `/scan` sin distinguir mayúsculas ni espacios; otro valor es `Unsupported` («comando desconocido… Por ahora: /scan»), gratis y conserva la línea. `/scan` revela a los `Unscanned` a 280 px o menos (les quita `Unscanned` y pone `Visibility::Inherited` y `ScanFlash`), vacía la línea y lanza el anillo (marco cuadrado de 0,6 s).
- **Scanner** (`scanner.rs`): no elige un `Unscanned`; con el panel abierto, al revelar algo vuelve a ordenar y marca el más cercano. Un destello de contorno (`Ghost`, cuatro lados) rodea a lo revelado, se desvanece y se quita a los 1,5 s junto con `ScanFlash`.
- **Ayuda** (`panel.rs`): `[/scan] Escanear` en el pie.
- **Mundo** (`codex_world`): el panel nace con `Unscanned` y `Visibility::Hidden`; si se enciende la luz sin haberlo escaneado, se le quitan ambos.

## Llamadas mías, a revisar

- Anillo cuadrado, no circular (un círculo pide malla o shader).
- El cuerpo aparece de golpe junto con el anillo, sin esperar a que este lo alcance.
- `/scan` solo actúa sobre lo que sigue oculto; repetirlo es inofensivo y no repite el destello.
- Marca solo si es lo más cercano; si no, el jugador usa `↓`/`↑`.

## Riesgos y pendientes

- V-8 mide si los dos pasos extra cansan; si sí, `/scan` puede marcar solo.
- Con secretos que no deban spoilearse (`SIGN_01`) hará falta costo o espera.
- El botón creado junto a la arena queda enterrado: [Q-127](../../07-audit/open-questions.md#q-127), fuera de esta rama.
