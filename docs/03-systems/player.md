# El jugador: vida, verbos e inventario

> Estado: `FIRME` en lo básico ([D-015](../07-audit/decision-log.md#d-015), [D-020](../07-audit/decision-log.md#d-020), [D-023](../07-audit/decision-log.md#d-023))

## Vida y muerte

- El jugador tiene **vida** y puede **morir**.
- Fuentes de daño: fuego, ácido, electricidad (sobre todo en agua), caídas, enemigos y trampas. Qué daña cada material está en la [matriz de materiales](materials-matrix.md); los valores de la slice, en el [plan de vida](../06-production/health-plan.md).
- Al morir **vuelve al último santuario** y el tramo se regenera ([D-023](../07-audit/decision-log.md#d-023), reemplaza parcialmente a [D-021](../07-audit/decision-log.md#d-021)). Detalle completo en [runs-and-death](runs-and-death.md).
- Pierde consumibles, materiales y componentes transportados. Para el progreso persistente, el depósito local, los Tokens y la Energy ver [reglas de reaparición](runs-and-death.md).
- La vida del jugador está **sellada**: no se modifica por código ([property-permissions](property-permissions.md)).

## Verbos

| Verbo | Qué hace | Notas |
|---|---|---|
| Moverse / saltar | Plataformeo básico | Reflejos; el mundo no está pausado |
| Inspeccionar | Abre Scanner / Hacker Mode | Pausa el mundo ([D-007](../07-audit/decision-log.md#d-007)) |
| Agarrar / soltar | Toma objetos chicos y contenedores | Ej.: un frasco con ácido |
| Recoger | Junta materiales: las unidades sueltas, con `G`; los líquidos, con el frasco en la mano, solo lo que llega a media altura del cuerpo; arena y ceniza, con la bolsa mientras se mantiene `E`, de lo que toca los pies | [D-181](../07-audit/decision-log.md#d-181), [D-184](../07-audit/decision-log.md#d-184), [D-193](../07-audit/decision-log.md#d-193), [D-194](../07-audit/decision-log.md#d-194) |
| Equipar | Pone en la mano el frasco o la bolsa desde la pestaña *Inventario* del Codex | [D-181](../07-audit/decision-log.md#d-181), [D-184](../07-audit/decision-log.md#d-184) |
| Volcar | Mientras se mantiene el click izquierdo, vuelca el frasco o la bolsa de la mano hacia el cursor: sale un chorro de unas 150 gotas por segundo que cae donde está el jugador. Es gratis y solo funciona con el mundo andando; mientras vuelca, el recipiente no junta | [D-193](../07-audit/decision-log.md#d-193). A diferencia del `div` con material, no le da forma al material ni lo pone a distancia |
| Cargar | Lleva un objeto mientras se mueve | ¿Penaliza el salto si es pesado? → propuesta: sí, según `weight` |
| Empujar | Desplaza objetos `Movable`: lo liviano fácil, lo pesado cuesta y algunos no se mueven; sobre arena más lento, en agua flota ([D-189](../07-audit/decision-log.md#d-189)) | Cajas, bloques, carritos |
| **Patadita** | Ataque mínimo | Ver abajo |
| Interactuar | Usa terminales, botones, palancas | — |

### Patadita

- Baja un **mínimo** de vida a enemigos. **Desarma al Esqueleto** y **puede eliminar a Naranjoso**: patearlo mientras rueda le hace daño y lo desvía ([D-189](../07-audit/decision-log.md#d-189)).
- La **patada cargada empuja más** que la simple; gasta **aguante**, no Energy ([D-192](../07-audit/decision-log.md#d-192); el aguante, en [Q-191](../07-audit/open-questions.md#q-191)).
- La **patada cargada** (aguante) rompe objetos chicos de madera, como un `div` de madera, en una o dos patadas, y el objeto suelta su madera ([D-181](../07-audit/decision-log.md#d-181), [Q-180](../07-audit/open-questions.md#q-180)).
- Rompe solo objetos **muy débiles** (capacidad `Destructible` + `hardness` muy baja) y con **varias** patadas.
- No abre cualquier paso. Una ruta alternativa puede consistir en encontrar con el Scanner un punto débil y romperlo; las patadas contra superficies resistentes no acumulan daño ([D-125](../07-audit/decision-log.md#d-125), R-20).
- **Combinación interesante** (emergente, no prometida): bajar `hardness` con JS hasta el mínimo permitido **y después** romper con patadas. La pared de *Unbreakable Floor* gana una ruta híbrida (código + cuerpo).
- Nunca rompe objetos `Protected`.

## Inventario

- Guarda una **gran variedad** de elementos de distintas categorías, útiles para otras cosas.
- **Slots por categoría**, ampliables de forma incremental con el progreso **hasta un tope** ([D-020](../07-audit/decision-log.md#d-020)).
- **Cada material es su propia unidad** ([D-181](../07-audit/decision-log.md#d-181)): madera y piedra en unidades; los líquidos en un **frasco** y los granulares (arena, ceniza) en una **bolsa**, medidos en gotas. Un recipiente lleno alcanza para tres `div` y se ve de 0 a 100 %; lleva un material por vez.
- **Líquidos siempre en contenedor**; hay un **límite de contenedores** que se pueden llevar.
- Categorías propuestas:

| Categoría | Ejemplos | ¿Se usa en código? |
|---|---|---|
| Consumibles | Comida | Se comen → **Energy** ([D-019](../07-audit/decision-log.md#d-019)) |
| Materiales | Madera y piedra en unidades; agua en el frasco; arena y ceniza en la bolsa | Se fabrican con `data-material` y se derraman ([D-181](../07-audit/decision-log.md#d-181)) |
| Componentes | Cables, baterías, lentes, engranajes | Se colocan en máquinas |
| Llaves y datos | Llaves de acceso, fragmentos de código encontrados | Fragmentos → pegables en el editor |
| Fragmentos de memoria | Imágenes/recuerdos (*Forgotten Memories*) | Narrativa / The Codex |
| Herramientas | Mejoras de Scanner, inspección avanzada; el frasco y la bolsa | Desbloquean niveles de acceso; el frasco y la bolsa se conservan al morir, su contenido no |

- Conexión pedagógica: la quest *Inventory* (arrays) puede **leer** el inventario como un array real (`inventory.filter(...)`), pero **no escribirlo** — [R-18](../07-audit/game-breaking-risks.md#r-18).

## Pendiente

- Números: slots iniciales, tope, cómo se amplía (¿mejoras encontradas?, ¿recompensa de Mastery?), límite de contenedores.
- Checkpoints dentro de salas grandes.
- Enemigos comunes: tipos y comportamiento — [G-20](../07-audit/gaps.md#g-20)
