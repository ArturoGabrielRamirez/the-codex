# Ciclo de una quest

> Estado: `PROPUESTA` · Fuentes: [00 §5], [02 §3]

```
Discovery ─► Introduction ─► Experimentation ─► Challenge ─► Mastery ─► Unlock
```

| Fase | Qué ocurre | Criterio de diseño |
|---|---|---|
| **Discovery** | El jugador encuentra un obstáculo o sistema que no funciona, antes de conocer necesariamente la solución. | El problema precede a la explicación. |
| **Introduction** | NAVI, el entorno o The Codex presenta el concepto en contexto, idealmente a partir de una necesidad real. | **Breve y contextual.** |
| **Experimentation** | Espacio de prueba donde el jugador prueba variantes; los errores producen feedback legible y **no bloquean permanentemente**. | Equivocarse sin penalización desproporcionada. |
| **Challenge** | Aplicar el concepto en una situación distinta o menos guiada. | Comprueba **transferencia**, no repetición. |
| **Mastery** | Demostrar que puede reconocer cuándo usar el concepto y cómo adaptarlo / reutilizarlo en otro contexto. | Ver [challenges-and-evaluation](challenges-and-evaluation.md#mastery-y-transferencia). |
| **Unlock** | Se registra el conocimiento y se habilitan nuevas posibilidades: skill, entrada de conocimiento, herramienta o acceso a una zona. | La recompensa es **capacidad**, no números. |

## Reglas transversales

- Las quests evalúan **estado o resultado alcanzado**, no una implementación única ([D-003](../07-audit/decision-log.md#d-003)).
- Debe existir siempre una **ruta manual** sin Tokens.

## Transferencia sin examen adicional ([D-119](../07-audit/decision-log.md#d-119), [D-123](../07-audit/decision-log.md#d-123))

Las fases pueden repartirse entre varias salas. El Mastery formal cierra el mundo y no se repite después de cada quest. Los mecanismos y sus consecuencias son la forma habitual de repaso; las preguntas tradicionales se reservan para terminales opcionales o el Codex. Nunca son la única vía para avanzar o recuperar Energy.

Ejemplo: ante dos plataformas `LayoutBound` que no se ven, inspeccionar cuál conserva su caja antes de saltar. El resultado comprueba la predicción. El Codex separa la regla web de visibilidad y layout de la regla de colisión propia del juego ([D-004](../07-audit/decision-log.md#d-004), [D-011](../07-audit/decision-log.md#d-011)).
