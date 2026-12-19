# Bucle principal de juego

> Estado: `PROPUESTA` · Fuentes: [00 §2]

## Bucle

`FIRME` [D-129](../07-audit/decision-log.md#d-129): una persona controla al protagonista y puede resolver cada ruta por su cuenta. Primero necesita sobrevivir, explorar o recuperar algo. La programación le permite probar otra manera de hacerlo.

```
 Explorar ──► Detectar anomalía/obstáculo/mecanismo
    ▲                     │
    │                     ▼
 Registrar en        Inspeccionar (estructura, propiedades,
 The Codex           capacidades, conexiones)
    ▲                     │
    │                     ▼
 Resolver la quest   Relacionar con concepto aprendido
 (1 o varias formas)  o formular hipótesis nueva
    ▲                     │
    │                     ▼
 Observar respuesta ◄── Experimentar (editor, Hacker Mode,
 del motor              simulación física, ayuda de NAVI)
```

1. **Explorar** un área y detectar una anomalía, obstáculo o mecanismo.
2. **Inspeccionar** el objeto o sistema: estructura, propiedades, capacidades y conexiones.
3. **Relacionar** el problema con un concepto ya aprendido o con una hipótesis nueva.
4. **Experimentar** mediante el editor, el Hacker Mode, la simulación física o la ayuda de NAVI.
5. **Observar la respuesta del motor**: éxito, ausencia de efecto, incompatibilidad, error o consecuencia inesperada (ver [estados de resultado](../03-systems/universal-interaction.md#estados-de-resultado)).
6. **Resolver** el objetivo de la quest de una o varias maneras.
7. **Registrar** conocimiento, descubrimientos y nuevas capacidades en [The Codex](../02-pedagogy/codex.md).

## Qué significa poder volver a intentar

`FIRME` [D-130](../07-audit/decision-log.md#d-130): [D-002](../07-audit/decision-log.md#d-002) garantiza que se pueda entender el fallo y volver a intentar. No concede inmunidad.

- **Error de sintaxis:** el editor lo señala antes de ejecutar. No cambia el mundo ni genera un bug.
- **Error de ejecución:** NULL solo puede aprovecharlo en zonas bajo su influencia, nunca durante Experimentation ni en salas de práctica ([D-041](../07-audit/decision-log.md#d-041)).
- **Intervención válida:** fuera de la práctica segura, el mundo vuelve a moverse al salir del editor. Por ejemplo, el humo puede ocultarte y luego disiparse. Si Naranjoso vuelve a verte, una mordida puede costarte la última unidad de vida. No falló el código.

Mientras siga con vida, el jugador puede [restaurar la sala](../03-systems/recovery.md). Tras morir rigen las [reglas de reaparición](../03-systems/runs-and-death.md); el backup anterior queda invalidado.

## Ritmo

- **El mundo se pausa** al abrir el editor o Hacker Mode ([D-007](../07-audit/decision-log.md#d-007)). Los desafíos de timing se resuelven con código que corre después, no tipeando rápido. Las fases quedan separadas: *plataformeo (reflejos)* ↔ *edición (pensamiento, sin reloj)*.
- Tras la tensión, dejar espacio para observar la reparación, registrar el hallazgo y probar otra idea ([D-109](../07-audit/decision-log.md#d-109), [D-110](../07-audit/decision-log.md#d-110)). NAVI puede reconocer una interacción descubierta por el jugador sin interrumpir cada acción ([D-128](../07-audit/decision-log.md#d-128)).

`PROPUESTA` para medir ritmo de campaña, no cuotas por sala: 30% exploración, 25% edición y experimentación digital, 20% movimiento, 15% simulación física y 10% narrativa, descanso y Codex. Registrar la actividad principal para no contar dos veces la misma escena.
