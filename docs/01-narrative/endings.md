# Finales

> `FIRME` cuatro categorías y subfinales ([D-072](../07-audit/decision-log.md#d-072)), memoria y ayuda ([D-116](../07-audit/decision-log.md#d-116)), regreso ([D-054](../07-audit/decision-log.md#d-054), [D-120](../07-audit/decision-log.md#d-120)). Umbrales y escenas: `PROPUESTA`.

## Factores que deciden el final

| Factor | Qué mide | Ya existe en el diseño |
|---|---|---|
| **Confianza en NULL** | Medidor de corrupción: ofertas aceptadas, zonas no recuperadas, marca residual de las recuperadas | Sí: [D-040](../07-audit/decision-log.md#d-040), [D-042](../07-audit/decision-log.md#d-042) |
| **Progreso** | Mundos completados, Mastery superados | Sí |
| **Dominio de conceptos** | Lo aprendido al terminar (estado, no camino) | Sí: [D-083](../07-audit/decision-log.md#d-083) |
| Memorias de NAVI restauradas | Conocimiento recuperado mediante progreso y Fragmentos. Ninguna memoria exige Tokens. | Sí: [D-116](../07-audit/decision-log.md#d-116) |
| Elementos dormidos despertados / Fragmentos | Exploración y backtracking | Sí: [D-008](../07-audit/decision-log.md#d-008) — propuesta |
| Veces que NULL te engañó haciéndose pasar por NAVI | Criterio para verificar fuentes | Sí: [D-050](../07-audit/decision-log.md#d-050) — propuesta |

## Regreso al mundo real ([D-054](../07-audit/decision-log.md#d-054))

Todo final termina con el programador **volviendo a su mundo físico**:

- **Bien**: las computadoras **vuelven a funcionar**; la humanidad recupera computadoras e internet.
- **Mal** (NULL con el control): vuelve **triste**; los humanos **siguen en agonía**.

## Finales semilla (propuesta)

| Final | Condición aproximada | Qué pasa |
|---|---|---|
| **Equilibrio** | Corrupción baja + Fragmentos suficientes + memorias de NAVI | El Modelo **se recompone**: NAVIGATION vuelve a existir y NULL **recupera su nombre, GATION** ([D-061](../07-audit/decision-log.md#d-061)). Las computadoras reales funcionan |
| **Autonomía** | Corrupción baja, pocas memorias | NULL es derrotado; NAVI reconoce al jugador como creador; el mundo funciona, pero sin el Modelo: queda en manos humanas |
| **Optimización** | Corrupción alta | NULL gana. El programador vuelve triste; las computadoras siguen muertas (o funcionan solo para NULL) y los humanos siguen en agonía |
| **Secreto** | Todos los Fragmentos + todas las memorias | Revela qué es realmente el Modelo y por qué el jugador es el último usuario |

La resolución surge de lo que el jugador puede reconstruir y decide hacer durante el [encuentro con NULL](bosses.md), no de una elección de final en un menú. Las escenas previas del exterior no fijan la categoría ([D-120](../07-audit/decision-log.md#d-120)). Si dos partidas acaban con el mismo dominio, progreso, corrupción, memorias y Fragmentos, gastar Tokens en pistas no cambia el final ([D-083](../07-audit/decision-log.md#d-083), [D-116](../07-audit/decision-log.md#d-116)). Ayudar a una criatura puede cambiar una viñeta, no sustituir esos requisitos ([D-112](../07-audit/decision-log.md#d-112)).

## Subfinales

> [D-072](../07-audit/decision-log.md#d-072): la **categoría** la decide el mérito; el **subfinal** varía según lo que hiciste, con algo de azar.

El epílogo se arma con piezas, como una run de roguelike:

| Pieza | Depende de | Ejemplos |
|---|---|---|
| **Escena del regreso** | Categoría + azar | En Equilibrio: el programador ve prenderse una pantalla, luego una ciudad entera, o un chico conectándose por primera vez |
| **Mundos restaurados** | Qué mundos dejaste sin corrupción | Viñetas de cada mundo: limpio y vivo, o todavía marcado por NULL |
| **Criaturas** | Viñeta opcional, nunca un requisito para el mejor final ([D-072](../07-audit/decision-log.md#d-072), [D-132](../07-audit/decision-log.md#d-132)) | `PROPUESTA`: Naranjoso se acerca a una figura perdida y le muestra el camino. Su destino queda abierto ([Q-120](../07-audit/open-questions.md#q-120)). |
| **NAVI** | Memorias restauradas | Qué le dice al despedirse; si te pide volver |
| **NULL / GATION** | Ofertas aceptadas, veces que te engañó | Su última frase: rencor, respeto o agradecimiento |
| **Mundo real** | Categoría | Computadoras vivas, a medias o muertas |
| **Detalle secreto** | Azar + Fragmentos | Un plano extra o una línea oculta distinta en cada partida |

Así dos jugadores con el mismo final ven epílogos distintos, y repetir el juego da algo nuevo. El azar **nunca** cambia la categoría: un final malo no puede salir bueno por suerte ([R-47](../07-audit/game-breaking-risks.md#r-47)).

## Reglas

- Se puede **terminar el juego sin todos los Fragmentos**; tenerlos todos da el mejor resultado ([D-062](../07-audit/decision-log.md#d-062)).

- Pedir ayuda a NAVI **no debe castigarse** en el final (contradiría [D-002](../07-audit/decision-log.md#d-002) y el tema "usar IA no es malo"). Lo que pesa es **confiar en NULL**, no usar asistencia.
- El jugador debe poder **intuir** qué decisiones importan (NAVI comenta la corrupción) sin ver números.
