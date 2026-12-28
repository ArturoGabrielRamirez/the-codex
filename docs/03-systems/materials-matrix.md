# Tabla de materiales e interacciones

> Estado: `PROPUESTA` (borrador completo para revisar) · Resuelve [G-08](../07-audit/gaps.md#g-08) · Base: [D-038](../07-audit/decision-log.md#d-038) (objetos rígidos + celdas para partículas y fluidos), [D-087](../07-audit/decision-log.md#d-087), [D-089](../07-audit/decision-log.md#d-089)

Los números son **punto de partida** para el spike S1 y los playtests: lo importante es que las reglas sean **consistentes y legibles** para que el jugador pueda armar hipótesis.

## Unidades

| Magnitud | Unidad | Rango | Notas |
|---|---|---|---|
| Temperatura | grados (°, estilo Celsius) | −50 a 2000 | 20° = ambiente |
| `hardness` | 0–100 | 0 = se rompe con la patada básica; 100 = irrompible por medios físicos | La patada rompe ≤ 10 en varios golpes ([D-015](../07-audit/decision-log.md#d-015)) |
| `mass` | kg de juego | 1–1000 | Decide si se puede empujar, cargar o `move` (y su costo) |
| `conductivity` | 0–1 | 0 aislante · 1 conductor perfecto | Electricidad y señales |
| `flammable` | sí/no + temperatura de ignición | — | |
| `acidResistance` | 0–1 | 0 se corroe rápido · 1 inmune | |
| Tiempo | ticks (60 por segundo de juego) | — | El mundo se pausa al editar ([D-007](../07-audit/decision-log.md#d-007)) |

## Materiales

### Sólidos (objetos rígidos)

| Material | `hardness` | `mass` | Ignición | Se funde | `conductivity` | `acidResistance` | Notas |
|---|---|---|---|---|---|---|---|
| **Piedra** | 60 | alta | — | 1200° → lava (no en MVP) | 0 | 0.4 | Se rompe por piezas |
| **Madera** | 25 | media | 300° | — | 0 | 0.2 | Arde y deja ceniza: al consumirse, la mitad de sus celdas queda como ceniza y cerca de un cuarto sube como humo (provisorio, [D-200](../07-audit/decision-log.md#d-200)) |
| **Metal** | 80 | alta | — | 1500° | 1 | 0.7 | Se calienta y conduce |
| **Vidrio** | 30 | media | — | 1400° | 0 | 1 | Inmune al ácido; se rompe con impacto |
| **Hielo** | 20 | media | — | 0° → agua | 0.3 | 0.5 | Resbaladizo |

### Celdas (partículas, fluidos, gases)

| Material | Estado | Densidad | Cambios de estado | Notas |
|---|---|---|---|---|
| **Agua** | líquido | 1 | 0° → hielo · 100° → vapor | Apaga fuego, conduce electricidad, diluye ácido |
| **Vapor** | gas | 0.1 | < 100° → agua | Sube; quema un poco al jugador |
| **Arena** | granular | 1.5 | 1500° (o X3) → vidrio | Cae y se apila; absorbe agua |
| **Ácido** | líquido | 1.2 | — | Corroe según `acidResistance`; se gasta al corroer |
| **Aceite** | líquido | 0.8 | Ignición 200° | Flota sobre el agua; propaga fuego |
| **Fuego** | partícula | — | Se apaga sin combustible u oxígeno | Calienta ~50° por tick a lo vecino |
| **Humo** | gas | 0.05 | Se disipa | Bloquea la vista (también la de Naranjoso) y activa sensores |
| **Ceniza** | granular | 0.5 | — | Lo que deja la madera al arder, junto con el humo ([D-182](../07-audit/decision-log.md#d-182)); flota en el agua y se junta con la bolsa |

### Puente y digital (grafo de conexiones, [D-037](../07-audit/decision-log.md#d-037))

| Sistema | Viaja por | Notas |
|---|---|---|
| **Electricidad** | Objetos y celdas con `conductivity` > 0.5 | Activa mecanismos; daña al jugador si está en agua electrificada |
| **Data** | Conexiones (cables, enlaces `a`) | Alimenta sistemas digitales; se descifra con X2 |
| **Energy (de máquinas)** | Conexiones | Ver [resources](resources.md) |
| **Corrupción** | Conexiones y nodos | La propaga NULL; se purga con X5 o se revierte ([D-042](../07-audit/decision-log.md#d-042)) |

El **bloque débil** no es un material: es un objeto de algún material con poca dureza (`hardness` 5) que se rompe con patadas y suelta su material ([D-183](../07-audit/decision-log.md#d-183)).

## Cómo se guarda cada material ([D-181](../07-audit/decision-log.md#d-181))

Cada material es su propia unidad, con el mismo nombre que en `data-material`.

| Tipo | Se mide en | Se guarda en | Cómo se junta |
|---|---|---|---|
| Sólidos (madera, piedra) | Unidades | El inventario | Lo que se rompe suelta unidades al suelo; se recogen con `G` ([D-184](../07-audit/decision-log.md#d-184)) |
| Líquidos (agua; después aceite y ácido) | Gotas: una celda | El frasco, un material por vez | Con el frasco en la mano: junta lo que llega a su altura |
| Granulares (arena, ceniza) | Gotas: una celda | La bolsa, un material por vez (por ahora solo granulares) | Igual que el frasco |
| Gases y partículas (fuego, humo, vapor) | — | No se guardan | Salen de una fuente o de transformar algo (X3) |

La ceniza apoyada sostiene, entierra y ahoga a los cuerpos como la arena; la que flota en el agua, no ([D-202](../07-audit/decision-log.md#d-202)).

Un `div` de 48×48 px son 16×16 = 256 gotas; un recipiente lleno lleva 768 gotas, tres `div`. Cuánto suelta cada objeto depende de su tamaño o su importancia y el juego no lo muestra. Lo que no se puede romper con lo que hay queda como marca para volver ([D-183](../07-audit/decision-log.md#d-183)).

## Matriz de interacciones

Filas: lo que **actúa**. Columnas: lo que **recibe**. `—` = no interactúan.

| ↓ actúa / recibe → | Piedra | Madera | Metal | Vidrio | Hielo | Agua | Arena | Ácido | Aceite | Fuego |
|---|---|---|---|---|---|---|---|---|---|---|
| **Agua** | — | moja (no arde mientras esté mojada) | — | — | se congela si < 0° | — | absorbe → arena mojada | diluye (ácido más débil) | flota encima | **apaga** |
| **Fuego** | calienta | **arde** | calienta (conduce el calor) | calienta | **derrite** | **evapora** | calienta | — | **arde** (propaga rápido) | — |
| **Ácido** | corroe lento | corroe | corroe muy lento | — | derrite | se diluye | — | — | — | — |
| **Electricidad** | — | — | **conduce** | — | — | **conduce** | — | conduce | — | enciende aceite/madera seca |
| **Arena** | — | — | — | — | — | se moja | — | absorbe y neutraliza | absorbe | **sofoca** |
| **Patada / impacto** | daña si `hardness` ≤ 10 | daña si `hardness` ≤ 10; la patada cargada rompe objetos chicos ([D-181](../07-audit/decision-log.md#d-181)) | daña si `hardness` ≤ 10 | **rompe** si ≤ 30 con impacto fuerte | rompe | salpica | — | salpica | salpica | dispersa |

### Umbrales clave

| Umbral | Valor |
|---|---|
| Madera se enciende | 300° |
| Aceite se enciende | 200° |
| Agua hierve / se congela | 100° / 0° |
| Arena → vidrio | 1500° (o Energy + arena con X3) |
| Corrosión del ácido | `hardness` baja `(1 − acidResistance) × 2` por tick de contacto; cada celda de ácido se gasta tras 30 ticks |
| Calor del fuego | +50° por tick a lo adyacente, pierde fuerza con la distancia ([D-087](../07-audit/decision-log.md#d-087)) |

## Efectos sobre el jugador

| Causa | Efecto |
|---|---|
| Fuego | Daño por segundo mientras toca; prende al jugador un instante si está empapado en aceite |
| Ácido | Daño por segundo; corroe el contenedor si no es de vidrio |
| Electricidad | Daño fuerte si toca un conductor electrificado o agua electrificada |
| Agua profunda | Barra de aire; ahogarse = daño hasta morir |
| Vapor | Daño leve |
| Humo | Sin daño; reduce la visión |
| Hielo | Menos fricción |
| Escudo (X6) | Anula un tipo de daño por un tiempo |

## Mezcla de la vertical slice ([D-082](../07-audit/decision-log.md#d-082))

Agua, arena, ceniza, fuego/fuente de calor, piedra y madera; el bloque débil es un objeto de piedra ([D-183](../07-audit/decision-log.md#d-183)). El ácido entra en World 3 junto con *Unbreakable Floor* ([D-093](../07-audit/decision-log.md#d-093)).

## Pendiente

- Validar números y costo de simulación en el spike S1.
- Tamaño de celda vs. sprite — resolución 320×180 fijada por [D-136](../07-audit/decision-log.md#d-136); la proporción celda/sprite queda abierta ([Q-16](../07-audit/open-questions.md#q-16)).
- Materiales propios de World 2–4 (p. ej. materiales "de estilo" que reaccionan a CSS, cristales de datos).
