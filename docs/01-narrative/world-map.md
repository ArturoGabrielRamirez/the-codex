# Mapa del mundo y "el mundo como documento"

> `FIRME` [D-010](../07-audit/decision-log.md#d-010), [D-035](../07-audit/decision-log.md#d-035), [D-095](../07-audit/decision-log.md#d-095), [D-110](../07-audit/decision-log.md#d-110), [D-111](../07-audit/decision-log.md#d-111) y [D-113](../07-audit/decision-log.md#d-113). Diagramas y ejemplos de ambientación: `PROPUESTA`.

## Idea central: el jugador nunca "ve un documento"

El jugador ve siempre un **mundo 2D de pixel art**: plataformas, ruinas, agua, máquinas. El "documento" es la **estructura oculta** debajo de ese mundo, igual que una página web real tiene código detrás de lo que se ve.

Analogía directa: **Hacker Mode es el "Inspeccionar elemento" del navegador**, pero dentro del juego. Lo apretás y el mismo escenario se superpone con nodos, líneas de conexión y etiquetas (paleta menta/violeta/magenta de [art-direction](../00-overview/art-direction.md)).

```
 VISTA NORMAL                         HACKER MODE (misma sala)
 ┌─────────────────────────────┐      ┌─────────────────────────────┐
 │      ▓▓▓▓      ░░ cartel    │      │  <section#atrio>            │
 │  ☺   ▓▓▓▓  ═══════   ▓▓▓    │  ─►  │   ├─ <div.wall#STONE_042>   │
 │ ▀▀▀▀▀▀▀▀▀▀     ▀▀▀▀▀▀▀▀▀    │      │   ├─ <div.bridge> ←width?   │
 └─────────────────────────────┘      │   ├─ <p.sign> "…"           │
                                      │   └─ <a href="crypt.html"> ──► │
                                      └─────────────────────────────┘
```

## Escalas: sitio, página, elemento

| Escala del juego | Equivalente web | Qué ve el jugador |
|---|---|---|
| **El mundo completo** | Un **sitio web** | El mapa general |
| **Una región** (World 1, 2…) | Una sección del sitio | Una zona del mapa con su estética |
| **Una sala** | Una **página / documento** (`<body>` propio) | Una pantalla o cámara del plataformero |
| **Un objeto** | Un **elemento** (`<div>`, `<button>`…) | Una plataforma, puerta, cartel, máquina |
| **Una conexión entre salas** | Un **enlace** (`<a href>`) | Una puerta, pasaje o portal |

## El mapa que se desbloquea = el mapa del sitio que se reconstruye

El mundo está fragmentado: muchos **enlaces están rotos**. El mapa del juego es literalmente el **mapa del sitio** (sitemap):

- Una sala **sin descubrir** no aparece en el mapa.
- Una sala **descubierta pero desconectada** aparece en gris, con el enlace roto marcado (esto es la quest *Broken Connection*).
- Reparar un `<a>` conecta dos salas y las une en el mapa: el mapa crece **porque el jugador reconstruye el mundo**, no solo porque camina.
- Al volver con herramientas nuevas ([D-008](../07-audit/decision-log.md#d-008)), el mapa marca salas con **elementos dormidos** ya legibles (por ejemplo, un ícono de "algo cambió acá" después de aprender CSS).

```
  MAPA (sitemap)
  [Despertar]──[Atrio]──[Puente]   [Cripta]   ← "Cripta" descubierta pero sin enlace
                  │                    ┆
               [Archivo]           (link roto)
```

## Archivo de rutas

`PROPUESTA` para [Broken Connection](../04-content/quests/broken-connection.md), no para la slice. Las flechas representan las dos puertas rotuladas «Archivo» antes y después de reparar **G**. El corredor de servicio siempre permite llegar a Galería. La pasarela oculta se agrega al descubrirla.

```text
Antes:    Atrio ──A──→ Galería ──G──→ Atrio       Archivo (gris)
Después:  Atrio ──A──→ Galería ──G──→ Archivo ──regreso──→ Atrio
Otra vía: Atrio ──A reparada──→ Archivo ──regreso──→ Atrio
```

El texto entre `<a>` y `</a>` rotula la puerta; `href` determina adónde apunta. `#archive` busca un `id` en el documento actual; si falta, no lleva al Archivo. `archive.html` señala otro documento desde el Atrio, y `archive.html#upper` apunta a una sección de ese documento. En el juego se cruza el umbral para navegar: HTML no crea teletransportes.

La plantilla autoriza origen y destino, sin saltar santuarios ni Mastery. La edición solo toca la sala actual; al salir, su simulación queda congelada según [D-089](../07-audit/decision-log.md#d-089). Al regenerar, conservar el recuerdo del Archivo y comprobar otra vez qué flechas funcionan. Una corrección local no es un atajo permanente ([D-075](../07-audit/decision-log.md#d-075), [D-095](../07-audit/decision-log.md#d-095), [D-113](../07-audit/decision-log.md#d-113)).

## Hub y viaje

[D-035](../07-audit/decision-log.md#d-035): el **hub** es el nodo raíz del sitio, donde vive NAVI.

```
                 [HUB — NAVI]
          ┌──────────┼──────────┐
   [W1: Santuario 1] [W2: Santuario 1] [W3: Santuario 1] ...   ← únicos destinos de viaje
          │
   tramo ── S2 ── tramo ── S3 ── ...                           ← hay que recorrerlo
```

- Desde el hub solo se viaja al **primer santuario** de cada mundo desbloqueado (y de vuelta).
- En la primera visita hay que recorrer el mundo y reparar sus santuarios en orden. En visitas posteriores se puede acortar el camino restaurando enlaces.

### Atajos persistentes ([D-113](../07-audit/decision-log.md#d-113))

Un atajo une dos nodos fijos ya alcanzados en el mismo mundo. Al reparar el enlace y al usarlo, comprobar que los santuarios y las pruebas del recorrido ya estén completados. El mapa distingue estos enlaces de los accesos temporales. El hub sigue conectado solo con S1; no hay teletransporte libre ni destinos arbitrarios.

Ejemplo: tras alcanzar S5, el jugador repara un enlace S1 ↔ S5. Al regresar desde el hub puede usarlo aunque cambien las salas intermedias. Llegar a S5 lo vuelve el santuario activo, sin pagar de nuevo las recompensas. El atajo no limpia la corrupción de lo que se deja atrás (RP-9).

### Restauración regional ([D-110](../07-audit/decision-log.md#d-110))

Los hitos confirmados se conservan por región y se representan en cada generación. La restauración cambia imagen, sonido y actividad; la corrupción pendiente sigue siendo visible. Una caja desplazada, un puente improvisado o una criatura derrotada pertenecen a la run. Ver [recuperación](../03-systems/recovery.md).

`PROPUESTA`: cuando se recupera el núcleo del Atrio vuelve a circular el agua, se enciende la maquinaria y se suma una melodía. La versión que controla NULL también funciona, pero es uniforme y silenciosa. Una reparación estética no sustituye la validación de rutas.

### El hub como hogar ([D-111](../07-audit/decision-log.md#d-111))

| Etapa | Qué puede hacer el jugador |
|---|---|
| W0 | Descubrir una terminal dañada y un espacio seguro con NAVI. |
| W1 | Reconstruir espacios y carteles con HTML. |
| W2 | Personalizar distribución, color e iluminación mediante CSS. |
| W3 | Programar mecanismos locales. |
| W4 | Combinar las tres capas en instalaciones propias. |

La personalización del hogar se guarda. El laboratorio básico es gratuito, ofrece las herramientas aprendidas y separa la práctica de la partida: se conservan conocimientos y recetas, nunca recursos, recompensas ni automatizaciones exportables. Las ampliaciones T6 son opcionales. No se implementa el hub en la slice.

## Generación por run

Con [D-023](../07-audit/decision-log.md#d-023) las salas de cada tramo se generan a partir de plantillas, respetando el orden de mundos. El mapa (sitemap) se arma de nuevo en cada tramo regenerado; los santuarios y las salas de Mastery quedan fijos. Ver [runs-and-death](../03-systems/runs-and-death.md).

## Ventajas para el código

- Cada sala se puede cargar y guardar como un archivo (`room_atrio.html` + `.css` + `.js` + datos de materiales), lo que resuelve en parte el guardado ([G-05](../07-audit/gaps.md#g-05)).
- El alcance de los selectores y de la World API es **la sala actual**, de forma natural (mitiga [R-04](../07-audit/game-breaking-risks.md#r-04)).
- La simulación de materiales se activa por sala (ver [C-11](../07-audit/contradictions.md#c-11)).
