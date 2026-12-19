# Broken Connection · Q-HTML-02

> `PROPUESTA` · W1, después de la compuerta, fuera de la slice. [D-003](../../07-audit/decision-log.md#d-003), [D-008](../../07-audit/decision-log.md#d-008), [D-010](../../07-audit/decision-log.md#d-010), D-094/095, [D-102](../../07-audit/decision-log.md#d-102). Ver [mapa dirigido](../../01-narrative/world-map.md#archivo-de-rutas).

## Situación y entrada

Dos puertas dicen «Archivo». Cruzás una, cruzás la otra y volvés al mismo banco roto. En el mapa figura el Archivo de rutas, en gris. **Entrá al Archivo y conservá una salida al Atrio.**

```text
           ┌──────────── puerta G ─────────┐
           v                               │
        [Atrio] ─── puerta A ─────────> [Galería]
           │                               │ cajas ↑
           │                        [Pasarela intacta]
           │                               │
           └───── salida protegida ── [Archivo] ←─┘
                  hacia el Atrio         └ arco superior ???
```

Entrada de mesa: banco del Atrio, 3 corazones, 0 Energy, mochila vacía, sin Tokens ni criaturas activas. Scanner y HTML. La pasarela es parte de la Galería. Su enlace no figura en el mapa hasta descubrirlo.

## Entidades y permisos

| ID | Tipo y capacidad | Estado inicial y costo |
|---|---|---|
| `AT_DOOR` | `a`, `Interactable` | Texto «Archivo», `href="gallery.html"`. Rótulo y destino editables. |
| `GA_DOOR` | `a`, `Interactable` | Texto «Archivo», `href="atrium.html"`. Una placa local conserva `archive.html`. |
| `GA_BOX_A`, `GA_BOX_B` | Cajas `Movable`, `Solid` | Empujar y saltar, gratis. No se guardan en la mochila. |
| `AT_SERVICE` | Paso protegido | Corredor del Atrio a la Galería, sin costo. No depende de A. |
| `GA_HIGH`, `AR_BACK` | Enlaces protegidos | Pasarela → Archivo y Archivo → Atrio. Solo lectura, uso gratuito. |

Modificar un enlace existente no crea otro interactivo: en esta propuesta cuesta 0. Crear uno nuevo sigue [D-102](../../07-audit/decision-log.md#d-102). Los destinos válidos son los de la plantilla y nunca habilitan el arco superior en W1. El objetivo se cumple al estar dentro del Archivo **con `AR_BACK` transitable**, sin exigir una edición.

## Recorridos de mesa

Predicciones desde la misma entrada, sin ayudas pagas. Restablecer la plantilla entre alternativas.

| Hipótesis y acción | Reacción visible y segundo intento |
|---|---|
| El nombre controla la puerta. Cambiar solo el rótulo en A. | El texto cambia, la flecha sigue apuntando a Galería. G devuelve al banco. Sin pérdidas. Corregir A a `archive.html` y cruzar: Archivo, con regreso protegido. |
| La placa de la Galería nombra el documento. Cruzar A y corregir G. | Ahora el mapa marca Atrio → Galería → Archivo → Atrio. Usar G, comprobar el regreso. La edición se hizo en la sala de G. |
| Hay un camino sin editar. Empujar las cajas en Galería y subir. | La pasarela revela `GA_HIGH`. Cruzar y regresar, con 0 Energy. El bucle inferior sigue intacto. Si una caja queda trabada, restaurar en vida y reubicarla. |
| `#archive` lleva al Archivo. Probarlo en A sin ese `id` local. | No cambia de documento ni aparece una ruta nueva. Sigue disponible la salida física hacia Galería por el pasillo de servicio protegido junto a A. Probar `archive.html`. |
| Escribir `archive.html#upper` antes de desbloquearlo. | Destino no habilitado: se rechaza el cambio y se mantiene el enlace anterior. No se salta ninguna prueba. |

## Descubrimiento y retorno

Discovery → Challenge, etapas A–D. El Codex registra la visita, no dominio de `href` por subir cajas. Una fotografía muestra a Naranjoso escoltando a alguien por el arco superior. Marcar ese lugar fijo, no la ruta mutable. Al regenerar comprobar que la señal sigue allí y que el mapa ya no promete una reparación local perdida. La pista continúa en [Growing Bridge](growing-bridge.md).
