# The Way Home · Q-JS-07

> `PROPUESTA` · W3, regreso opcional al Archivo de W1. Fuera de la slice. [D-008](../../07-audit/decision-log.md#d-008), [D-012](../../07-audit/decision-log.md#d-012), [D-112](../../07-audit/decision-log.md#d-112), [D-132](../../07-audit/decision-log.md#d-132). Hipótesis de guía y adaptación: [Q-119 y Q-120](../../07-audit/open-questions.md#q-119).

## Situación y entrada

La figura de la foto no estaba huyendo: seguía a Naranjoso. Hoy, cuando te ve, se acerca igual. ¿Qué cambió? **Salí del Archivo por el arco superior.**

```text
[vestíbulo y foto] → [estantes] → [AR_UPPER] → [patio seguro]
        ↑                 ├─────→ [AR_LOBBY] ─┐
        └─────────────────┼───────────────────┘
                 [canal y rueda]
```

Partir del vestíbulo con 3 corazones, Energy base, mochila vacía y 0 Tokens. El jugador conoce HTML, CSS y eventos JS. El arco superior ya está habilitado por progreso, no por conocer una URL. El gancho fijo es el Archivo. La foto y la señal permanecen aunque falte la criatura o se haya llegado en W1 sin editar un enlace.

## Entidades y permisos

| ID | Tipo y capacidad | Operación permitida |
|---|---|---|
| `AR_PHOTO` | Registro protegido | Comparar la señal de visión con la reacción original: acercarse, esperar y guiar. Solo lectura. |
| `AR_GUIDE` | Naranjoso `Scriptable`, `class="friendly"` | En este encuentro solo se puede reasociar la respuesta al evento de visión con una rutina local autorizada. No se escribe salud ni se cambia la identidad. |
| `AR_WHEEL` | Rueda `Interactable` | Accionar manualmente la corriente del canal. Solo para esta variante de W3 se ensaya que la corriente elimine al enemigo. En W1 flota y regresa; la patada no es letal. |
| `AR_UPPER`, `AR_LOBBY` | Umbrales protegidos | Inspeccionar `courtyard.html` y `archive.html#lobby`; el segundo vuelve al vestíbulo del mismo documento. No se pueden reescribir. |

En la prueba, consultar, reutilizar la reacción ya instalada o accionar la rueda a mano no cuesta Energy. No se crea materia. Cruzar al patio por `AR_UPPER` acredita la salida, independientemente de la criatura.

## Recorridos de mesa

| Hipótesis y acción | Resultado previsto, riesgo y recuperación |
|---|---|
| «Dice `friendly`, entonces puedo acercarme». | La clase ya era esa. El evento sigue provocando `bite`. Si muerde una vez, quedan 2 corazones y medio. Volver a cubierto y leer la reacción real. |
| Reparar la respuesta y asomarse desde el estante. | Al ver al jugador se acerca, espera y señala el arco correcto sin morder. Seguirla y cruzar. No acreditar reparación antes de observar la reacción. |
| Atraerla al canal y accionar la rueda. | La criatura desaparece en esta variante. La foto permite buscar la señal del arco por cuenta propia. Cruzar sin guía, sin premio doble. |
| Evitarla entre estantes y leer los destinos. | Si se elige `#lobby` se vuelve a cubierto, sin pérdida. En el segundo intento seguir el enlace al patio. También funciona sin criatura. |

La puerta de entrada permite retirarse. En vida se puede restaurar; al morir rige la regla vigente. Repetir tras restaurar antes de cruzar no consolida una observación. Repetir después de cruzar no duplica el premio. Comparar el [siguiente encuentro](../../01-narrative/null.md#observaciones-del-archivo) sin involucrar un Mastery.

## Aprendizaje y recompensa

Challenge → transferencia (D–F). Salir registra la historia de la guía en el Codex una sola vez. Solo la ruta que usa y verifica el evento da evidencia de comportamiento JS. Evitar o eliminar no bloquea el relato ni exige rescatar a un individuo para obtener un final. Queda abierto qué huella deja la reparación en visitas futuras.
