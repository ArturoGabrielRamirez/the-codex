# `/scan` ubica lo oculto y `E` lo revela: diseño

> Estado: aprobado como [D-153](../../07-audit/decision-log.md#d-153); ejecutado · Frente B, Horacio · Nace de [I-33](../../07-audit/ideas.md#i-33)

## Intención

La [primera creación](../../06-production/vertical-slice-spec.md#la-primera-creación-d-114-d-125) empieza con el Scanner descubriendo un panel que espera un `id`. Hoy el panel se dibujaba desde el inicio, así que el Scanner no cumplía ningún papel. Se quiere que **escanear sea el primer paso de la ruta de la luz**, que el jugador lo descubra sin depender de NAVI (todavía no existe), que el Scanner tenga un verbo propio y que ver el panel sea consecuencia de algo que el jugador hace en el lugar.

## Objetivos

- El panel de luz nace oculto; el Scanner no lo elige ni el Hacker Mode lo lee hasta revelarlo.
- Dos acciones del jugador: **`/scan`** (ubica) y **`E`** cerca de lo ubicado (revela).
- El contorno de `/scan` **se apaga**: si el jugador no recuerda dónde estaba, vuelve a escanear.
- Revelar lleva una breve animación de materialización.
- Escanear es ubicar; el HTML es actuar (el listener, [D-008](../../07-audit/decision-log.md#d-008)): crear `light-btn` no hace aparecer al panel.
- El mecanismo es genérico: `SIGN_01` y otros secretos lo reutilizan.

## No objetivos

- Volver a ocultar el panel al reiniciar la práctica o descansar en el santuario (Integración).
- Costo, espera o alcance variable de `/scan`: gratis y de radio fijo, de momento.
- Más comandos (`/restore` de [Q-125](../../07-audit/open-questions.md#q-125) queda aparte).
- Invitación de NAVI, haz de luz, sonido.

## Antiobjetivos

- Que el panel se vea o se lea sin haber escaneado y accionado.
- Que escanear o revelar sea obligatorio para encender la luz: crear `light-btn` sin escanear debe encenderla igual.
- Que un comando mal escrito cueste Energy o borre la línea.
- Que `E` pierda su función con los botones creados.

## Enfoques considerados

| Enfoque | Contra |
|---|---|
| Revelar al acercarse | Sin acción del jugador |
| Revelar con `Tab` y el panel marcado | Sin pista de que hay algo que escanear |
| Contorno tenue persistente | El jugador no tiene que recordar ni volver a escanear; se pidió lo contrario |
| `/scan` revela de golpe | El panel aparece sin que el jugador haga nada más |
| La luz revela el panel | Su aparición no se relaciona con lo que el jugador hizo |
| **`/scan` ubica y `E` revela** (elegido) | Dos acciones más y una segunda gramática: se mide con V-8 |

## Diseño

- **Contrato** (`codex_core`): `Unscanned` (oculto; quien lo crea pone también `Visibility::Hidden`).
- **Estados** (`codex_hack`): oculto (`Unscanned`) → **ubicado** (`+ Located`, solo tras `/scan`) → **revelado** (se quitan ambos, `Visibility::Inherited`).
- **Comando** (`scan_command.rs`): una línea que empieza con `/` no es HTML (`editor.rs` la deja pasar). `/scan` pone `Located` y `Flash(1.5)` a los `Unscanned` a 280 px o menos, vacía la línea y lanza el anillo (marco cuadrado de 0,6 s). Otro comando es `Unsupported`, gratis, y conserva la línea.
- **Destello** (`scanner.rs`): `Flash(segundos)` en un objeto crea un contorno `Ghost` (cuatro lados, siempre visible, aunque el objeto esté oculto) que se desvanece y desaparece, y quita `Flash`.
- **Revelar** (`reveal.rs`): con el modo cerrado y `E`, si **no** hay un botón creado al alcance (`nearest_pressable`), revela el objeto `Located` más cercano a `PRESS_RADIUS` (80 px). Un `div` no cuenta como botón. Lo deja visible y le pone `Flash(0.5)` y `Materializing`.
- **Materialización**: el cuerpo recorre la opacidad `[0, 0.7, 0.15, 0.9, 0.35, 1]` a 0,08 s por paso, y al final recupera su color original.
- **Scanner**: no elige un `Unscanned`.
- **Ayuda** (`panel.rs`): `[/scan] Escanear`.
- **Mundo** (`codex_world`): el panel nace con `Unscanned` y `Visibility::Hidden`; encender la luz no lo toca.

## Animación de revelación: opciones

| Opción | Qué se ve | Costo |
|---|---|---|
| **Parpadeo digital** (elegida) | El cuerpo se prende y se apaga unas veces hasta quedar firme, con un destello de contorno | Chico: solo color; vale para cualquier sprite |
| Barrido de arriba hacia abajo | Se dibuja de a franjas | Pide recortar el sprite (`rect`) y conocer su tamaño |
| Encendido tipo CRT | Se abre desde una línea | Toca la escala del objeto y el tamaño de su contorno |

## Llamadas mías, a revisar

- La materialización elegida y sus tiempos; el marco cuadrado del anillo.
- `/scan` solo actúa sobre lo que sigue oculto; repetirlo vuelve a hacer el destello.
- Un botón creado al alcance se queda con la `E`; para revelar hay que alejarse de él o escanear antes de crear uno.

## Riesgos y pendientes

- V-8 mide si dos acciones más cansan; si sí, `/scan` puede revelar solo lo más cercano.
- Con secretos que no deban spoilearse (`SIGN_01`) hará falta costo o espera.
- El botón creado junto a la arena queda enterrado: [Q-133](../../07-audit/open-questions.md#q-133), fuera de esta rama.
