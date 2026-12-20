# Growing Bridge · Q-CSS-01

> `PROPUESTA` · W2, ala del Archivo, fuera de la slice. [D-007](../../07-audit/decision-log.md#d-007), [D-011](../../07-audit/decision-log.md#d-011), [D-094](../../07-audit/decision-log.md#d-094), [D-130](../../07-audit/decision-log.md#d-130). Comparación de muerte: [Q-118](../../03-systems/runs-and-death.md#comparacion-de-mesa).

## Situación y entrada

Desde la repisa ves la otra mitad de la fotografía del Archivo. **Llegá al balcón y alcanzá su puerta de salida.** No hay que tocar a la criatura. Todo lo dibujado pertenece al mismo documento.

```text
 [criatura] ━ #north ┈┈┈┈┈┓
                           ┃   [columna]
 [entrada] ━ #south ┈┈┈┈┈┻━━ [rellano] ━ [balcón → salida]
    caja → repisa ↑    agua profunda
```

Para la mesa, colocar al jugador en la entrada con 3 corazones, Energy base, una madera prescindible y 0 Tokens. Pasó dos salas desde el santuario. Tiene Scanner, HTML y CSS. La criatura no salta ni atraviesa el agua.

## Entidades y permisos

- `north` y `south`: plataformas `.bridge`, `Solid` y `LayoutBound`. Cada hueco mide 160 px; cada puente ocupa 80 px al inicio. `width` admite 80–160 px. `transform` cambia la imagen, no la colisión. CSS cuesta 0.
- `BAL_BOX`: caja local `Movable`. Permite ganar altura sobre la repisa. El salto normal no salva los 80 px faltantes; desde la repisa elevada sí. La columna opaca corta la visión. Ninguna de las dos piezas se consume.
- `BAL_CHASER`: Naranjoso con visión y mordida; solo cruza si hay superficie continua hasta el rellano. `BAL_EXIT`: umbral protegido del balcón, solo lectura. Salida y regreso a la entrada sin JS.

## Recorridos de mesa

| Intervención sin Tokens | Predicción al reanudar |
|---|---|
| `#south { width: 160px; }` | Se conecta el paso propio. El norte queda corto y Naranjoso no puede cruzar. Llegar al balcón. |
| `.bridge { width: 160px; }` | Ambos cambios funcionan. Al cruzar, interponer la columna antes de que Naranjoso vea al jugador. Pasar cuando mire hacia otro lado. |
| Empujar la caja hasta la repisa y saltar desde arriba. | Ambos puentes quedan cortos. Se llega al rellano sin acreditar práctica de selectores. |
| `#south { transform: scaleX(2); }` | El dibujo cubre más espacio, pero el Scanner sigue mostrando una caja de 80 px. Si se cae, usar la escalera de la orilla antes de agotar el aire. Volver a probar con `width`. |

### Misma muerte, dos reintentos

Repetir la segunda intervención **sin** usar la columna y esperar a la vista en el rellano. En ambos ensayos Naranjoso cruza, el jugador retrocede al agua y, si no busca la escalera, agota el aire y muere. No es un error de ejecución. Cada ensayo parte de la misma posición, inventario, vida y camino recorrido. Anotar qué cree el jugador que pasó antes de sugerir el siguiente paso.

- **Normal hipotético:** reaparecer en la entrada limpia, con ambos tramos en 80 px y sin madera. Cero salas previas repetidas.
- **Hardcore hipotético:** volver al santuario y recorrer las dos salas regeneradas de la plantilla de prueba. Sin madera. Conservar para la comparación una variante con los mismos selectores y huecos.

En ambos casos, restaurar en vida desde la nueva entrada no recupera la madera ni borra deuda. Segundo intento: limitar el selector a `#south`, comprobar el paso y salir con inventario vacío. La caja local permite una alternativa sin recursos.

## Descubrimiento y retorno

Experimentation → Challenge, etapas C–F. El Codex distingue tamaño visual y caja de layout. En el balcón, la otra mitad de la foto muestra que la criatura miraba hacia atrás para comprobar si alguien la seguía. El registro de su reacción se leerá en [The Way Home](the-way-home.md); no hace falta JS para salir.
