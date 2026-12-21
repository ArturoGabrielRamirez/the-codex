# Recursos

> Estado: `FIRME` los cuatro básicos ([D-018](../07-audit/decision-log.md#d-018)), fuentes de Energy ([D-019](../07-audit/decision-log.md#d-019)), Memory y Fragmentos provisorios ([D-022](../07-audit/decision-log.md#d-022)) · Conversiones `PROPUESTA`


## Los cuatro básicos

| Recurso | Capa | Qué es | Quién lo usa |
|---|---|---|---|
| **Tokens** | Meta | Moneda finita no fabricable | Asistencia y [extras opcionales](tokens-and-assistance.md), nunca memorias esenciales ([D-116](../07-audit/decision-log.md#d-116)) |
| **Energy** | Jugador | Lo que gasta el jugador al ejecutar código y escribir propiedades | El jugador |
| **Electricity** | Física | Fenómeno físico: se propaga por conductores, daña, activa máquinas | El mundo |
| **Data** | Digital | Lo que circula por las conexiones entre nodos | Máquinas, terminales, sistemas |

## Energy: de dónde sale y qué la consume

**Fuentes** ([D-019](../07-audit/decision-log.md#d-019)):

| Fuente | Notas | Riesgo |
|---|---|---|
| Comer (consumibles) | Comida **finita**; solo reaparece cuando el tramo se regenera ([D-025](../07-audit/decision-log.md#d-025)) | — |
| Mecanismos y desafíos chicos; quizzes opcionales | Recompensa única por desafío | Siempre hay otra vía de recarga ([D-104](../07-audit/decision-log.md#d-104), [D-119](../07-audit/decision-log.md#d-119)) |
| Derrotar monstruitos | No reaparecen dentro de una run ([D-024](../07-audit/decision-log.md#d-024)); excepción: monstruos especiales regenerables | Morir a propósito para regenerarlos → [R-25](../07-audit/game-breaking-risks.md#r-25) |
| Regeneración lenta | Hasta un umbral | — |
| Cargadores | Recarga rápida, tope por visita | [R-21](../07-audit/game-breaking-risks.md#r-21) |

**Regla base** ([D-029](../07-audit/decision-log.md#d-029)): aprender es gratis; actuar fuerte sobre el mundo cuesta.

| Acción | ¿Cuesta Energy? |
|---|---|
| Inspeccionar, leer código, abrir The Codex | ❌ Gratis |
| Escribir/editar código y ver el resultado previsto | ❌ Gratis |
| CSS y HTML informativo; corregir el `id` de un objeto ya creado | Gratis ([D-125](../07-audit/decision-log.md#d-125)) |
| Materializar un interactivo o una estructura sólida | Energy según [D-100](../07-audit/decision-log.md#d-100) y [D-102](../07-audit/decision-log.md#d-102); si se construye con material, se paga además ese material: una unidad o un tercio del frasco o la bolsa ([D-181](../07-audit/decision-log.md#d-181)). Se cobra al crear, nunca al previsualizar ni por una operación rechazada ([D-125](../07-audit/decision-log.md#d-125)). |
| Cambios **físicos** vía `world.*` (dureza, generar materiales) | Cuesta ([D-029](../07-audit/decision-log.md#d-029)) |
| Mantener scripts activos | No cuesta Energy: lo limita **Memory** |

### Recuperar Energy sin farmear ([D-104](../07-audit/decision-log.md#d-104))

| Fuente | Cuánto | Se repite |
|---|---|---|
| Descansar en un santuario | Hasta el valor base | Siempre (nunca supera la base) |
| Nodos de recarga lenta (algunas salas) | Tope chico | Se rellenan con el tiempo |
| Comida, desafíos chicos, monstruos | Según [D-019](../07-audit/decision-log.md#d-019) | Finitos por tramo ([D-024](../07-audit/decision-log.md#d-024), [D-025](../07-audit/decision-log.md#d-025), [D-064](../07-audit/decision-log.md#d-064)) |
| Morir | Vuelve al valor base | — |

## Usos de Energy

> MVP decidido ([D-032](../07-audit/decision-log.md#d-032)): **E1, E2, E3, X1, X2, X3**. El resto queda como candidato post-MVP. Regla de seguridad: **ningún uso de Energy puede ser obligatorio para aprender un concepto** ([C-17](../07-audit/contradictions.md#c-17)); siempre existe una ruta sin gastar.

### Solo Energy

| # | Uso | Qué hace | Riesgo |
|---|---|---|---|
| E1 | **Cambios físicos `world.*`** | Bajar dureza, generar materiales, mover objetos pesados | Decidido ([D-029](../07-audit/decision-log.md#d-029)) |
| ~~E2~~ | ~~**Patada cargada**~~ | **Ya no gasta Energy: gasta aguante** ([D-192](../07-audit/decision-log.md#d-192)). Mantener apretado: patada más fuerte (sigue siendo modesta) | — |
| E3 | **Escaneo de área** | Inspeccionar *un* objeto es gratis; escanear **toda la sala** de una vez cuesta | Bajo |
| E4 | **Overclock de Memory** | +1 script activo durante un rato | Medio ([R-07](../07-audit/game-breaking-risks.md#r-07)) |
| E5 | **Linterna / luz** | Iluminar salas oscuras (zonas corruptas sin luz) | Bajo |
| E7 | **Movilidad extra** (dash, doble salto energético) | Habilidad de movimiento con costo | **Alto** ([R-29](../07-audit/game-breaking-risks.md#r-29)) |
| E8 | **Alimentar una máquina a mano** | Darle Energy propia a una máquina sin corriente | Medio (sustituye a Electricity) |

### Energy + X (combinaciones)

| # | Energy + … | Resultado | Lugar | Comentario |
|---|---|---|---|---|
| X1 | + **Componentes** (cables, engranajes, lentes) | **Compilar** una herramienta temporal o un dispositivo (puente portátil, sensor, imán) | Santuario o terminal | "Crafting" con nombre de programación |
| X2 | + **Data** | **Descifrar** datos cifrados: fragmentos de memoria, puertas con clave, scripts ilegibles de NULL | Terminales | Combina bien con elementos dormidos |
| X3 | + **Material en contenedor** | **Transformar** el material: Energy + agua → vapor; Energy + arena → vidrio/lente; Energy + ácido → ácido concentrado | Máquinas/estaciones | Puente entre código y simulación |
| X4 | + **Electricity** | **Sobrecarga**: una descarga potente controlada (romper un circuito de NULL, activar varias máquinas) | Conductores | Cuidar bucles ([R-21](../07-audit/game-breaking-risks.md#r-21)) |
| X5 | + **Antivirus** (objeto) | **Purgar corrupción** de un nodo o zona | Nodos corruptos | Mecánica contra NULL |
| X6 | + **Escudo** (componente) | **Protección temporal** contra fuego, ácido o electricidad | Jugador | Hace posibles rutas físicas arriesgadas |
| X7 | + **Fragmento de código** (llave/dato) | Ejecutar un **script encontrado** en el mundo (código ajeno que conviene leer antes de correr: tema NAVI/NULL) | Editor | Muy alineado al tema del juego |
| X8 | + **Memory** | **Persistir** un script más allá de la sala (automatización que te acompaña) | Editor | Riesgo [R-07](../07-audit/game-breaking-risks.md#r-07) |

Recomendación para empezar (MVP): **E1, E3, E2, X1, X2, X3**. Cubren combate, exploración, crafting y el puente código↔física sin abrir riesgos altos.

## Combinaciones y conversiones (propuesta)

Las combinaciones son donde está lo interesante, pero las **conversiones** entre recursos son también donde nacen los exploits. Regla propuesta:

| De → A | ¿Se puede? | Cómo |
|---|---|---|
| Electricity → Energy | Sí | Solo en **puntos de recarga** (máquinas específicas). Ej.: llevar electricidad por agua hasta un cargador. |
| Energy → Electricity | Sí | Código que activa un generador (`world.*`) |
| Electricity → Data | Sí | Electricidad que pasa por un conductor activa una señal |
| Data → acción | Sí | Data que llega a una máquina la activa |
| Cualquier cosa → **Tokens** | ❌ **Nunca** | Los Tokens solo se ganan explorando/resolviendo, una vez. Si se pudieran fabricar, NAVI sería ilimitada ([R-06](../07-audit/game-breaking-risks.md#r-06)) |
| Tokens → Energy | ❌ | Evita "comprar" la ruta de código |

Ejemplos de combinaciones que salen de esto:

- Inundar un pasaje + electrificar el agua = puente de corriente hasta un cargador → recuperar **Energy** para un script caro.
- Un script que reordena paneles (CSS) para conectar cables (HTML) por donde pasa **Data** hasta una puerta (JS escucha el evento).
- Cortar la electricidad de una máquina de NULL apagando su fuente (física) en lugar de hackearla (código).

## Recursos extra sugeridos

Memory y Fragmentos **aceptados provisoriamente** ([D-022](../07-audit/decision-log.md#d-022)).

| Recurso | Qué sería | Qué resuelve | Recomendación |
|---|---|---|---|
| **Memory** (capacidad) | Cuántos scripts pueden estar **activos a la vez** (no se gasta: es un cupo). Se amplía con mejoras. | Bots infinitos y automatización persistente ([R-07](../07-audit/game-breaking-risks.md#r-07)), código que cuelga el juego ([R-14](../07-audit/game-breaking-risks.md#r-14)), de forma diegética | Sí: es un límite, no otra moneda |
| **Fragmentos de memoria** | Coleccionables narrativos (*Forgotten Memories*) | Recompensa de exploración que no rompe la economía | Sí: no se gastan |
| **Corruption** como medidor | Nivel de corrupción de una sala o del jugador (al aceptar ofertas de NULL) | Consecuencias de NULL ([G-11](../07-audit/gaps.md#g-11)) | Esperar a la ronda de NULL |
| Más monedas | Cualquier otra moneda gastable | — | ❌ No: cada moneda nueva multiplica los exploits posibles |

## Balance pendiente (Q-28)

Medir el máximo inicial, sus ampliaciones y el valor de cada fuente. La base sube al mejorar santuarios y completar Mastery ([D-034](../07-audit/decision-log.md#d-034)); la recarga segura se rige por [D-104](../07-audit/decision-log.md#d-104).
