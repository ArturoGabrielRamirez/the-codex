# El Scanner revela el panel de luz: diseño

> Estado: `PROPUESTA` · Frente B, Horacio · Pendiente de [Pendientes del panel de luz](../../06-production/prototype-roadmap.md) · Se registra como `D-148` al implementarse

## Intención

La [primera creación](../../06-production/vertical-slice-spec.md#la-primera-creación-d-114-d-125) empieza así: «en la zona segura, el Scanner revela un panel que espera un control con `id="light-btn"`». Hoy el panel se dibuja desde el inicio, por encima del velo oscuro, y es lo único visible de la sala. El Scanner no cumple ningún papel: el jugador no necesita escanear nada para encontrarlo.

Se quiere que **escanear sea el primer paso de la ruta de la luz**: el panel no se ve hasta que el jugador lo inspecciona. Así el primer uso del Scanner es real y V-8 mide algo ([validation-metrics](../../06-production/validation-metrics.md)).

## Objetivos

- El panel de luz no se dibuja hasta que el jugador lo escanea.
- Escanear es una acción deliberada: abrir el Hacker Mode (`Tab`) con el panel marcado.
- Lo revelado queda revelado, aunque el jugador se aleje, cierre el modo o muera.
- La revelación es genérica: cualquier objeto puede nacer oculto (la inscripción `SIGN_01` la usará).

## No objetivos

- Reiniciar la práctica o volver a ocultar el panel al descansar en el santuario: depende del santuario (S0) y queda para la Integración.
- La invitación de NAVI a escanear: depende de los diálogos.
- Cambiar el radio del Scanner (280 px) ni la selección por cercanía ([D-137](../../07-audit/decision-log.md#d-137)).
- Guardar lo revelado en disco.

## Antiobjetivos

- Que el panel se revele solo por acercarse: sería indistinguible de verlo desde el inicio.
- Que un objeto oculto sea imposible de escanear: el Scanner debe poder marcarlo aunque no se vea.

## Restricciones

- Contrato en `codex_core`, sin Bevy más allá de componentes; `codex_hack` no depende de `codex_world`.
- D-004: solo cambia la presentación (visibilidad); no toca física ni materiales.
- Cambio de `codex_core` acordado con Arturo antes de integrarse: es un componente nuevo, no modifica nada existente.

## Enfoques considerados

| Enfoque | Qué es | Contra |
|---|---|---|
| **A. Revelar al acercarse** | Al entrar en el radio de 280 px, el panel aparece con su contorno | Se revela sin acción: el Scanner sigue sin ser un paso |
| **B. Revelar al abrir el Hacker Mode con el panel marcado** (elegido por Horacio) | `Tab` con el panel como objeto marcado lo hace visible | Una persona que nunca prueba `Tab` no lo ve (lo cubre NAVI más adelante) |
| **C. Revelar con una tecla de escaneo aparte** | Un botón propio para escanear | Suma una tecla y una mecánica nueva; `Tab` ya cumple el papel |

Se eligió **B**: es la acción más cercana a «escanear» y reutiliza lo que ya existe.

## Diseño

**Contrato** (`codex_core`): componente marcador `Unscanned`. Un objeto con `Unscanned` está oculto y se revela al ser escaneado.

**Mundo** (`codex_world`): el panel de luz nace con `Unscanned` y `Visibility::Hidden`. El contorno del Scanner es hijo del objeto, así que hereda la visibilidad y tampoco se ve mientras esté oculto.

**Hacker Mode** (`codex_hack`, `scanner.rs`): un sistema corre con el modo abierto. Si el objeto marcado (`Inspected`) tiene `Unscanned`, le quita el componente y pone `Visibility::Inherited`. Cubre el caso de abrir con `Tab` y el de llegar a él con `↓`/`↑` con el modo ya abierto.

**Lo que no cambia:** el Scanner sigue marcando al objeto oculto con el modo cerrado, así que `Tab` ya lo encuentra marcado. El panel del Hacker Mode lo muestra igual que hoy.

## Decisiones tomadas por mí, a revisar

- **Nombre `Unscanned`** (no `Hidden`): dice por qué está oculto y evita chocar con `Visibility`.
- **También se revela con `↓`/`↑` con el modo abierto**: es la misma regla, «marcado con el modo abierto».
- **Sin animación ni sonido al revelar**: arte y sonido quedan para después.

## Qué queda para quien construya

Nombres de funciones, orden exacto de los sistemas y dónde van las pruebas. Las pruebas deben cubrir: nace oculto, `Tab` cerca lo revela, `Tab` sin objeto marcado no revela nada, cerrar y alejarse lo deja revelado, y el flujo completo (panel oculto → revelar → crear `light-btn` → pulsar `E` → luz) en `codex_game`.
