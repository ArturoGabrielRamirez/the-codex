# Contradicciones

> Afirmaciones de las fuentes que chocan entre sí o con un principio firme. Ver severidad en [README](README.md).

<a id="c-01"></a>
## C-01 ✅ Resuelta → [D-011](../07-audit/decision-log.md#d-011) — 🔴 CSS no afecta la física… pero las quests de CSS dependen de que sí

- **Afirmación A** [00 §6], [03 §2], [02 §5]: CSS solo cambia presentación/layout; no altera física. Unbreakable Floor enseña que "un cambio visual no necesariamente altera colisiones" [03 §10].
- **Afirmación B** [00 §12]: *Growing Bridge* (ajustar `width`/`height` de un puente), *Alignment Problem* (flex), *Grid Temple* (grid). Para que un puente "crecido" sirva, el jugador debe poder **pisarlo**. *The Shapeshifter* (jefe CSS) amenaza cambiando dimensiones y posiciones [01 §6].
- **Por qué importa**: es la regla que define todo World 2. Si se resuelve mal, o World 2 no tiene puzzles de plataformas, o CSS se vuelve un "modo dios" (ver [R-12](game-breaking-risks.md#r-12)).
- **Resolución sugerida**: distinguir **geometría** de **material** (como en la web real: el layout sí cambia tamaño y posición de cajas; lo que no cambia es el material). Entidades con capacidad `LayoutBound` usan su caja de layout como colisión; las de materia simulada (roca, agua) no. `transform` sería puramente visual (como en la web, no afecta el layout). → [Q-06](open-questions.md#q-06)

<a id="c-02"></a>
## C-02 ✅ Resuelta → [D-008](../07-audit/decision-log.md#d-008), [D-010](../07-audit/decision-log.md#d-010) — 🔴 HTML es "estructura y significado"… pero construye rutas físicas

- **A** [00 §6], [02 §4]: HTML enseña estructura y significado, "no estética ni lógica".
- **B** [03 §10]: ruta "Construir una ruta — HTML + capacidades de estructura". [00 §6]: "crear, agrupar, anidar, **duplicar** y conectar estructuras".
- **Problema**: si `<div>` crea una plataforma sólida, HTML confiere física. Además, en la web un `div` vacío mide 0×0 sin CSS: una "plataforma" HTML necesita tamaño, que es CSS.
- → [Q-07](open-questions.md#q-07)

<a id="c-03"></a>
## C-03 ✅ Resuelta → [D-090](../07-audit/decision-log.md#d-090) — 🟡 "Everything can be inspected/modified" vs. accesos restringidos

- **A** [00 §1]: frase de diseño absoluta.
- **B** [00 §7], [03 §9, §10]: "todo objeto **accesible**"; Root Access para sistemas protegidos; propiedades ocultas que requieren herramientas avanzadas.
- **Resolución sugerida**: mantener la frase como promesa narrativa ("todo *eventualmente*"), y definir que **todo objeto es inspeccionable al menos con Scanner** (aunque revele "acceso denegado — requiere X"). Nunca un objeto "mudo".

<a id="c-04"></a>
## C-04 ✅ Resuelta → [D-017](../07-audit/decision-log.md#d-017) — 🔴 Evaluación por resultado vs. demostrar conocimiento para progresar

- **A** [00 §7], [02 §8]: se evalúa el estado alcanzado, cualquier ruta válida.
- **B** [00 §9]: la ayuda no debe regalar "conocimientos críticos que el jugador **necesita demostrar** para progresar". [02 §10]: mastery = reutilizar con menos asistencia.
- **Problema**: si en World 3 el jugador resuelve todo con ácido (ruta física), cumple el objetivo sin haber escrito un `if`. ¿Avanza o no?
- → [Q-12](open-questions.md#q-12)

<a id="c-05"></a>
## C-05 ✅ Resuelta → [D-036](decision-log.md#d-036). Texto original: 🟠 NAVI construye y hackea vs. la ayuda no sustituye el aprendizaje

- **A** [00 §8], [04 §2, §6]: NAVI puede "construir un elemento completo" y "ejecutar un hack del mundo".
- **B** [00 §9], [04 §7]: la ayuda "debe ahorrar esfuerzo, no sustituir automáticamente el aprendizaje requerido para avanzar".
- **Problema**: con suficientes Tokens, NAVI resuelve los Challenge y Mastery por el jugador.
- → [Q-13](open-questions.md#q-13)

<a id="c-06"></a>
## C-06 ✅ Resuelta → [D-117](../07-audit/decision-log.md#d-117) — 🟡 NAVI falible vs. NAVI con feedback real del motor vs. "no debe sentirse injusto"

- **A** [04 §3]: NAVI comete errores (`<buttonn>`).
- **B** [05 §12]: NAVI opera con la misma API y **recibe feedback real del motor** (por lo tanto podría autocorregirse antes de entregar).
- **C** [04 §3]: el error no debe sentirse una trampa injusta — pero el jugador **pagó Tokens**.
- **Resolución:** diagnóstico gratuito y reintegro único ante error reconocido de NAVI. Ver [asistencia](../03-systems/tokens-and-assistance.md).
- → [Q-03](open-questions.md#q-03), [Q-13](open-questions.md#q-13)

<a id="c-07"></a>
## C-07 ✅ Resuelta → [D-018](../07-audit/decision-log.md#d-018) — 🟠 Cuatro "energías": Tokens, Energy, Electricity, Data

- Tokens = "**energía computacional** o capacidad de procesamiento" [04 §6].
- Energy = material/sistema que "alimenta máquinas y mecanismos" [03 §3].
- Electricity = "se propaga por conductores y activa mecanismos" [03 §3].
- Data = "alimenta sistemas digitales" [03 §3].
- Quest *Energy Core*: "administrar energía como estado" [00 §12].
- **Problema**: el jugador no podrá distinguir qué recurso es cuál; el código tampoco.
- → [Q-14](open-questions.md#q-14)

<a id="c-08"></a>
## C-08 ✅ Resuelta → [D-078](../07-audit/decision-log.md#d-078), [D-081](../07-audit/decision-log.md#d-081), [D-082](../07-audit/decision-log.md#d-082) — 🟡 Dos definiciones de MVP

- [00 §14]: 8–12 quests, 5 conocimientos, quest final de síntesis, zona HTML o híbrida.
- [05 §9]: 1 quest abierta, 1 entrada del Codex, subconjuntos de HTML+CSS+JS, 3–5 materiales.
- Ver propuesta de reconciliación en [mvp-and-vertical-slice](../06-production/mvp-and-vertical-slice.md). → [Q-25](open-questions.md#q-25)

<a id="c-09"></a>
## C-09 ✅ Resuelta → [D-082](../07-audit/decision-log.md#d-082) (la vertical slice incluye HTML) — 🟡 El roadmap de prototipos omite HTML

- [05 §13]: P3 CSS-like, P4 JS API — sin HTML.
- [00 §3], [05 §9]: World 1 es HTML; el MVP incluye subconjunto HTML.

<a id="c-10"></a>
## C-10 ✅ Resuelta → [D-093](../07-audit/decision-log.md#d-093) — 🟠 Orden pedagógico HTML→CSS→JS vs. la quest de referencia necesita todo

- [00 §3]: progresión por mundos.
- [03 §10], [05 §10]: la vertical slice y Unbreakable Floor usan materiales + HTML + CSS + JS API + loops simultáneamente.
- **Problema**: la slice no prueba la experiencia real de un jugador de World 1. Aceptable si la slice se declara como "prueba de sistemas", no de pedagogía. → [Q-25](open-questions.md#q-25)

<a id="c-11"></a>
## C-11 ✅ Resuelta → [D-089](../07-audit/decision-log.md#d-089) — 🟠 Determinismo/consistencia vs. simulación solo en regiones activas

- [03 §11]: reglas deterministas; el mundo reacciona de forma consistente.
- [00 §14], [03 §11]: simular en detalle solo regiones activas/visibles.
- **Problema**: un fuego que se "congela" fuera de pantalla rompe la consistencia y permite exploits ([R-13](game-breaking-risks.md#r-13)).
- **Resolución sugerida**: salas como unidad de simulación (todo lo de la sala activa se simula; al salir, la sala se "resuelve" hasta un estado estable o se pausa de forma explícita y diegética).

<a id="c-12"></a>
## C-12 ✅ Resuelta → [D-016](../07-audit/decision-log.md#d-016) — 🟠 Consecuencias significativas vs. reversión indefinida

- [02 §8]: las consecuencias colaterales son parte del aprendizaje.
- [04 §8], [05 §7]: deshacer "si el mundo lo permite", "cuando sea coherente".
- **Problema**: undo universal anula las consecuencias; sin undo, hay softlocks ([R-09](game-breaking-risks.md#r-09)).
- → [Q-11](open-questions.md#q-11)

<a id="c-13"></a>
## C-13 ✅ Resuelta en lo básico → [D-015](../07-audit/decision-log.md#d-015), [D-023](../07-audit/decision-log.md#d-023) — 🔴 Jefes, enemigos y proyectiles sin sistema de combate ni salud

- [01 §6]: jefes por mundo. [04 §4]: NULL inyecta lógica "en enemigos", cambia "proyectiles". [00 §1]: "criaturas".
- No existe: salud del jugador, daño, muerte, checkpoints, ataque, enemigos comunes.
- → [Q-10](open-questions.md#q-10)

<a id="c-14"></a>
## C-14 ✅ Resuelta → [D-037](decision-log.md#d-037). Texto original: 🟠 ¿Lo digital es material?

- [03 §3]: Data, Corruption, Energy y Virus en la misma tabla que Water y Sand.
- [00 §10], [03 §2]: capa física y capa digital separadas, con "puentes".
- **Problema**: define si la simulación de celdas tiene que manejar materiales digitales (partículas de virus) o si lo digital vive en el grafo de nodos/conexiones.
- → [Q-15](open-questions.md#q-15)

<a id="c-15"></a>
## C-15 ✅ Resuelta → [D-077](decision-log.md#d-077). Texto original: 🟡 `:hover` y media queries en un plataformero

- [02 §5]: `:hover` "ante puntero o interacción equivalente"; media queries "según viewport".
- No hay puntero ni viewport definidos en un juego de personaje. → [Q-24](open-questions.md#q-24)

<a id="c-16"></a>
## C-16 ✅ Resuelta → [D-008](../07-audit/decision-log.md#d-008), [D-035](../07-audit/decision-log.md#d-035), [D-043](../07-audit/decision-log.md#d-043) — 🟡 Mundos como etapas lineales vs. mundo abierto con regresos

- [00 §3]: tabla World 0→4.
- [00 §3], [01 §4]: "no compartimentos estancos", regresos y aplicaciones nuevas.
- No se contradicen del todo, pero la estructura de mapa no está decidida. → [Q-09](open-questions.md#q-09)

<a id="c-17"></a>
## C-17 ✅ Resuelta → [D-029](decision-log.md#d-029). Texto original: 🟠 Energy escasa vs. experimentar sin penalización

- **A** [D-002](decision-log.md#d-002), [02 §3]: equivocarse no debe castigarse de forma desproporcionada; la fase Experimentation es para probar variantes.
- **B** [D-018](decision-log.md#d-018), [D-019](decision-log.md#d-019): ejecutar código gasta Energy, que se consigue comiendo, peleando y resolviendo desafíos.
- **Problema**: un jugador sin Energy no puede probar código → no puede aprender → tiene que salir a buscar comida o pelear para poder pensar.
- **Resolución sugerida**: probar y editar es gratis; solo cuestan los cambios físicos vía `world.*`. Ver [resources](../03-systems/resources.md#energy-de-dónde-sale-y-qué-la-consume). → [Q-33](open-questions.md#q-33)

<a id="c-18"></a>
## C-18 ✅ Resuelta → [D-023](decision-log.md#d-023) (generación por plantillas + santuarios). Texto original: "Lógica roguelike" vs. mundo autorado y progresión pedagógica

- **A** [D-021](decision-log.md#d-021): lógica de tipo roguelike al morir.
- **B** [00 §3], [D-008](decision-log.md#d-008), [D-010](decision-log.md#d-010): mundo diseñado a mano, salas fijas, mapa persistente, conocimiento acumulativo, backtracking con elementos dormidos.
- **Problema**: "roguelike" suele implicar muerte permanente, niveles generados al azar y empezar de cero cada partida. Cualquiera de esas tres cosas rompe el diseño pedagógico (no se puede garantizar el orden de los conceptos ni que los elementos dormidos existan). Una versión **liviana** (perder consumibles, ir a buscar tus cosas) sí es compatible.
- → [Q-32](open-questions.md#q-32)

<a id="c-19"></a>
## C-19 ✅ Resuelta → [D-041](decision-log.md#d-041). Texto original: 🟠 Errores que generan bugs vs. experimentar sin castigo

- **A** [D-002](decision-log.md#d-002), [02 §3]: equivocarse produce feedback y no castigo desproporcionado.
- **B** Propuesta del diseñador: un error al compilar crea bugs (virus que atacan, caos en el mundo).
- **Problema**: los principiantes son los que más se equivocan; si cada error los ataca, dejan de probar. Además, morir por un bug lleva al santuario y regenera el tramo: un error de tipeo podría costar 30 minutos.
- **Resolución sugerida**: solo errores de ejecución, solo en zonas con influencia de NULL, nunca en fases de práctica, gravedad escalable. Ver [null](../01-narrative/null.md#bugs-de-compilación). → [Q-45](open-questions.md#q-45)

<a id="c-20"></a>
## C-20 ✅ Resuelta → [D-055](decision-log.md#d-055) (canales separados: errores de NAVI en el código, señales de NULL en la voz). Texto original: 🟠 Errores honestos de NAVI vs. señales de NULL suplantándola

- **A** [D-006](decision-log.md#d-006), [04 §3]: NAVI se equivoca a propósito, por ejemplo con un typo (`<buttonn>`).
- **B** [D-050](decision-log.md#d-050): una letra mal escrita es señal de que quien habla es NULL.
- **Problema**: si un typo puede ser un error honesto de NAVI o la firma de NULL, el jugador no puede distinguirlos; o desconfía siempre de NAVI, o nunca detecta a NULL.
- **Resolución sugerida**: separar canales. Los errores de NAVI están **en el código** y ella habla normal (y los admite si le preguntás). Las señales de NULL están **en la voz y el mensaje** (nombre mal escrito, tono, palabras, ofertas que NAVI nunca haría, `sender` inspeccionable). → [Q-51](open-questions.md#q-51)

<a id="c-21"></a>
## C-21 ✅ Resuelta → [D-082](decision-log.md#d-082). Texto original: 🟡 Vertical slice "inicial" vs. World 0 sin programación

- **A** [D-081](decision-log.md#d-081): la vertical slice son 1 o 2 pantallas del **inicio** del juego.
- **B** [01 §3] / [world-structure](../01-narrative/world-structure.md): en World 0 el jugador **todavía no puede programar**.
- **Problema**: si la slice son literalmente las dos primeras pantallas, no prueba lo central del juego (código ↔ mundo, materiales, varias soluciones).
- **Resolución sugerida**: pantalla 1 = final de World 0; pantalla 2 = primera sala de World 1, donde aparece el editor. → [Q-67](open-questions.md#q-67)

<a id="c-22"></a>
## C-22 ✅ Resuelta → [D-097](decision-log.md#d-097). Texto original: 🟡 Media queries según el estado del mundo vs. no inventar CSS

- **A** [D-077](decision-log.md#d-077): media queries según el estado del mundo (noche, poca Energy).
- **B** [D-009](decision-log.md#d-009): nada del juego se disfraza de sintaxis real; no se inventan features de CSS.
- **Problema**: `@media (energy: low)` no existe en CSS real; enseñarlo sería enseñar algo falso.
- **Resolución sugerida**: tamaño de sala → `@media (max-width)`; noche → `@media (prefers-color-scheme: dark)`; otros estados → **clases** que el juego pone en la raíz (`.low-energy .puente { … }`). Todo es CSS real. → [Q-78](open-questions.md#q-78), [editor-grammar](../05-technical/editor-grammar.md#estado-del-mundo-en-css-sin-inventar-sintaxis)

<a id="c-23"></a>
## C-23 ✅ Resuelta → [D-108](decision-log.md#d-108). Texto original: 🟡 NAVI "sabe mucho más que el jugador" vs. NAVI con amnesia

- **A** [04 §3] / [navi](../01-narrative/navi.md#arco): al inicio NAVI sabe mucho más que el jugador.
- **B** [D-058](decision-log.md#d-058): NAVI no recuerda ni su nombre.
- **Resolución sugerida**: la amnesia es de **identidad e historia** (quién es, qué pasó con NULL, el Modelo), no **técnica**: sigue sabiendo cómo funciona el mundo y el código. Por eso puede enseñar desde el principio, pero no puede explicar por qué el mundo está roto. → [Q-88](open-questions.md#q-88)

## Auditoría del timeline de la slice — 2026-12-19

Detectadas al cruzar `docs/`, el `CHANGELOG`, los planes de `docs/superpowers/`, las ramas y el código para armar el timeline de la vertical slice. La mayoría son **documentales**: se corrigen actualizando el texto, sin decidir reglas nuevas. Las que necesitan una decisión apuntan a su `Q-xx`. Los responsables siguen [D-107](decision-log.md#d-107): Horacio reglas y pedagogía, Arturo personajes, lore y arte.

<a id="c-24"></a>
## C-24 ✅ Resuelta (documental). Texto original: 🟡 `CLAUDE.md` dice que todavía no hay código

- **A** [`CLAUDE.md`](../../CLAUDE.md), «Estado del proyecto»: «Fase de **diseño**. Todavía no hay código. Motor decidido: **Rust** (Bevy candidato…)».
- **B** [`CHANGELOG`](../../CHANGELOG.md): siete crates, tests y la v0.16.0 publicada; el código usa Bevy 0.17.3.
- **Problema**: es lo primero que lee cualquier sesión nueva y describe un proyecto que ya no existe.
- **Resolución**: `CLAUDE.md` dice que es un prototipo con código en Rust y Bevy 0.17.3, y remite al team-plan para la fase en curso. Bevy sigue siendo el candidato de [D-013](decision-log.md#d-013).

<a id="c-25"></a>
## C-25 ✅ Resuelta → [D-160](decision-log.md#d-160). Texto original: 🟠 Dos flujos de ramas: `dev` o `main`

- **A** [`CLAUDE.md`](../../CLAUDE.md), [s1-simulation-plan](../06-production/s1-simulation-plan.md#pasos) y [art-workflow](../06-production/art-workflow.md): toda rama sale de `dev` y vuelve a `dev` por PR.
- **B** [team-plan](../06-production/team-plan.md#cómo-se-integra): «Cada rama corta sale de `main` actualizado y propone un PR hacia `main`. No se usan ramas por persona, `develop`…»; «Cómo trabajar juntos»: «`main` es la base estable».
- **Problema**: quien siga el team-plan abre el PR contra la rama equivocada.
- **Resolución** ([D-160](decision-log.md#d-160)): vale el flujo de `CLAUDE.md`, que es el que se usa desde la v0.2.0. El team-plan ya lo dice.

<a id="c-26"></a>
## C-26 ✅ Resuelta → [D-160](decision-log.md#d-160). Texto original: 🟡 `main` quedó en S0

- **A** [`CLAUDE.md`](../../CLAUDE.md): `main` «queda para versiones estables: se actualiza desde `dev` cuando hay algo para publicar».
- **B** git: `main` apunta al merge de `feat/s0-foundation`; las versiones v0.2.0 a v0.16.0 se etiquetaron en `dev` y ninguna llegó a `main`.
- **Problema**: no está dicho qué cuenta como «estable», así que `main` no refleja ninguna versión jugable.
- **Resolución** ([D-160](decision-log.md#d-160)): `main` se actualiza desde `dev` al cerrar cada fase del team-plan; la próxima vez, al terminar la fase 2. `CLAUDE.md` y el team-plan ya lo dicen.

<a id="c-27"></a>
## C-27 ✅ Resuelta → [D-159](decision-log.md#d-159). Texto original: 🟠 Dos esquemas de fases para la misma slice

- **A** [prototype-roadmap](../06-production/prototype-roadmap.md): cinco pasos (S0, S1, S3, Integración, Playtest).
- **B** [team-plan](../06-production/team-plan.md#fases): fases 0 a 4 (Aprender, Spikes, Sistemas de la slice, Armado, Playtest), con «Sistemas» y «Armado» separados y duraciones propias.
- **También**: S1 dura 1–2 semanas en [engine-evaluation](../05-technical/engine-evaluation.md#cómo-decidir-spikes-técnicos) y la fase 1 dura 2–4 en el team-plan. Las duraciones (11–18 semanas en total) ya no sirven para planificar: S0, S1, la parte HTML de S3 y media fase 2 se hicieron entre el 17 y el 19-12-2026.
- **Problema**: no hay una sola forma de decir «en qué fase estamos».
- **Resolución sugerida**: que manden las fases del team-plan (más detalladas) y que el roadmap mapee sus pasos sobre ellas: Integración = fases 2 y 3. Reestimar desde la fase 2. → [Q-141](open-questions.md#q-141)

<a id="c-28"></a>
## C-28 ✅ Resuelta → [D-159](decision-log.md#d-159). Texto original: 🟡 La spec asigna a S0 sistemas que el team-plan pone en la fase 2

- **A** [vertical-slice-spec](../06-production/vertical-slice-spec.md#sistemas-que-hay-que-construir), columna «Spike que lo valida»: santuario, muerte, reaparición y backup → **S0**; también Energy, vida, inventario, Mímico, Naranjoso y diálogo de NAVI.
- **B** [team-plan](../06-production/team-plan.md#fases): santuario, muerte, Energy, inventario, Mímico, Naranjoso y NAVI son de la **fase 2**. [prototype-roadmap](../06-production/prototype-roadmap.md): el santuario aparece en la **Integración** («W0 con Mímico y santuario»). En el código el santuario llegó con H5, en la fase 2.
- **Problema**: el mismo sistema figura en tres momentos distintos; la columna de la spec mezcla «spike que lo valida» con «cuándo se construye».
- **Resolución sugerida**: cambiar la columna de la spec por «Fase» con los valores del team-plan; el santuario básico es de la fase 2 y el santuario roto con cristales (Mastery de W0, [D-123](decision-log.md#d-123)) de la fase 3. → [Q-141](open-questions.md#q-141)

<a id="c-29"></a>
## C-29 ✅ Resuelta (documental). Texto original: 🟡 S0 definido de dos maneras

- **A** [engine-evaluation](../05-technical/engine-evaluation.md#cómo-decidir-spikes-técnicos): S0 es aprender (The Rust Book cap. 1–10, ejemplos de Bevy, mini plataformero), con el criterio de leer y modificar código Bevy sin bloquearse.
- **B** [prototype-roadmap](../06-production/prototype-roadmap.md): plataforma mínima, entrada, pausa y contrato común; seleccionar un objeto pausa y cerrar el editor devuelve el control.
- **Resolución**: la tabla de engine-evaluation da el criterio para validar el motor, y remite al roadmap para el alcance de cada spike en la slice y el criterio de paso de fase.

<a id="c-30"></a>
## C-30 ✅ Resuelta (documental). Texto original: 🟡 S1: materiales y resolución del criterio

- **A** [engine-evaluation](../05-technical/engine-evaluation.md#cómo-decidir-spikes-técnicos): S1 con arena, agua, fuego y **roca**; criterio de 60 FPS o más a **512×288**.
- **B** [prototype-roadmap](../06-production/prototype-roadmap.md) y [s1-simulation-plan](../06-production/s1-simulation-plan.md): agua, fuego y humo (la arena se sumó, la roca no). [D-136](decision-log.md#d-136) eligió **320×180**.
- **Resolución sugerida**: anotar en engine-evaluation que el criterio se cumplió a 512×288 y que la slice usa 320×180; la roca no hace falta para la slice (la piedra de la pared es un objeto rígido).

<a id="c-31"></a>
## C-31 ✅ Resuelta (documental). Texto original: 🟡 S3: con o sin CSS

- **A** [engine-evaluation](../05-technical/engine-evaluation.md#cómo-decidir-spikes-técnicos): S3 es HTML **y CSS** → mundo (`lightningcss`, `taffy`); criterio: cambiar `width` de un puente y caminar sobre él.
- **B** [prototype-roadmap](../06-production/prototype-roadmap.md): «Solo la parte HTML de S3»; criterio: crear un botón, observar un `id` incorrecto, corregirlo y accionar el panel. [team-plan](../06-production/team-plan.md#fases): `button`/`div` con `html5ever`.
- **Resolución sugerida**: partir S3 en «S3-HTML» (slice, hecho salvo el `div` con madera, piedra, metal o vidrio) y «S3-CSS» (después de la slice) en engine-evaluation.

<a id="c-32"></a>
## C-32 ✅ Resuelta (documental). Texto original: 🟡 El panel de luz: ¿S0 o S3?

- **A** [prototype-roadmap](../06-production/prototype-roadmap.md#pendientes-del-panel-de-luz): «El panel de luz **de S0**»; el `CHANGELOG` lo pone en v0.4.0.
- **B** sus ramas se llamaron `feat/s3-contract` y `feat/s3-light-panel`, y el criterio de S3 es accionarlo.
- **Resolución**: el roadmap describe el panel de luz por lo que tiene hoy, sin atribuirlo a un spike.

<a id="c-33"></a>
## C-33 ✅ Resuelta (documental). Texto original: 🟠 S0 sin cerrar formalmente y fases solapadas

- **A** [team-plan](../06-production/team-plan.md#fases): S0 se cierra después de repetir juntos la prueba en ambas máquinas; «solo entonces se cierra S0 y se separan S1 y S3». [prototype-roadmap](../06-production/prototype-roadmap.md): hasta la revisión del playtest no se hacen S2, CSS, generación, hub ni MVP.
- **B** `CHANGELOG` v0.3.0: S0 «queda armado a la espera de la prueba conjunta», sin registro posterior. Después se hicieron S1, S3 y sistemas de la fase 2 (vida, enemigos, santuario, Codex, cuerpos físicos) antes de cerrar S3 y antes de la Integración.
- **Problema**: el orden real no es el escrito, y no se sabe si la prueba de pausa y foco en las dos máquinas se hizo. Tampoco se repitió la medición de S1 en el equipo de Horacio ([D-136](decision-log.md#d-136)).
- → [Q-142](open-questions.md#q-142)
- **Resolución**: la prueba conjunta en las dos máquinas se hizo y la fase 0 está hecha ([team-plan](../06-production/team-plan.md#fases), [D-159](decision-log.md#d-159)); el orden de las fases lo fija [D-159](../07-audit/decision-log.md#d-159). La medición en el equipo de Horacio queda como pendiente en el [plan de S1](../06-production/s1-simulation-plan.md#rendimiento).

<a id="c-34"></a>
## C-34 ✅ Resuelta (documental). Texto original: 🟡 El roadmap lista como pendiente lo que ya está hecho

- **A** [prototype-roadmap](../06-production/prototype-roadmap.md): «Pendiente: escala de la ventana» con el arreglo previsto; y en el avance de S3, «Falta el `div` con material (`data-material`)».
- **B** `CHANGELOG` v0.11.0 y [D-136](decision-log.md#d-136): la escala entera y `F11` están hechas. v0.13.0 y [D-147](decision-log.md#d-147): el `div` de agua y arena existe; solo faltan madera, piedra, metal y vidrio (como dice la tabla de más abajo del mismo roadmap).
- **Resolución**: el roadmap ya no lista la escala de la ventana (la describe el [plan de S1](../06-production/s1-simulation-plan.md#resolución-y-escala)), y lo que falta de S3 está solo en «Pendientes del editor de HTML».

<a id="c-35"></a>
## C-35 ✅ Resuelta (documental). Texto original: 🟡 El plan de salud no refleja lo que se hizo

- **A** [health-plan](../06-production/health-plan.md#pasos): la tabla de alcance tiene solo H1, H2 y H3; «Lo que se queda afuera (por ahora)» lista ahogo y asfixia, curación, Energy y santuarios; «Decisiones propuestas» propone medios corazones y medio corazón cada ~0,7 s de fuego.
- **B** el mismo documento tiene después «Cómo quedó H4» (enemigos y ataques) y «Cómo quedó H5» (santuarios) sin fila en la tabla; la asfixia se hizo ([D-152](decision-log.md#d-152)); [D-150](decision-log.md#d-150) fijó cuartos de corazón y [D-148](decision-log.md#d-148) el período sin daño.
- **Resolución**: el health-plan describe el sistema en presente: una tabla de pasos H1 a H5 con su estado, una sección por parte del sistema y una sola lista de lo que falta. Lo superado se sacó; la historia queda en el CHANGELOG y en [D-148](../07-audit/decision-log.md#d-148) a [D-152](../07-audit/decision-log.md#d-152).

<a id="c-36"></a>
## C-36 ✅ Resuelta → [D-161](decision-log.md#d-161). Texto original: 🟠 La mordida de Naranjoso: un corazón o medio

- **A** [vertical-slice-spec](../06-production/vertical-slice-spec.md#naranjoso) («te sigue y muerde (1 corazón)») y [the-way-home](../04-content/quests/the-way-home.md) («Si muerde una vez, quedan 2 corazones», partiendo de 3).
- **B** el código y el [health-plan](../06-production/health-plan.md#naranjoso-y-mímico): medio corazón (2 cuartos) la mordida y un cuarto la rodada. El health-plan dice que los textos de la slice no cambian «hasta que se confirme el medio corazón», pero no hay `D-xxx` que lo confirme.
- → [Q-143](open-questions.md#q-143)
- **Resolución**: la mordida quita medio corazón y ningún golpe mata desde la vida llena ([D-161](decision-log.md#d-161)); la spec y *The Way Home* lo dicen así.

<a id="c-37"></a>
## C-37 🟡 Abierta — 🟡 Cuándo y cuánto muerde el Mímico

- **A** [vertical-slice-spec](../06-production/vertical-slice-spec.md#pantalla-1--final-de-world-0-el-despertar): «Si el Mímico muerde», sin decir qué lo dispara; la primera versión de H4 mordía al tocarlo.
- **B** la segunda versión de H4 muerde al intentar **abrirlo** con `E` a menos de 24 px (3 cuartos), y despierto sigue mordiendo.
- → [Q-132](open-questions.md#q-132) (sumar el disparo a la respuesta).

<a id="c-38"></a>
## C-38 🟡 Abierta — 🟡 La tecla del backup escribe en la línea

- **A** [vertical-slice-spec](../06-production/vertical-slice-spec.md#controles): restaurar backup = mantener `R` dentro del Hacker Mode.
- **B** [D-138](decision-log.md#d-138): con el Hacker Mode abierto `R` es una letra que se escribe.
- → [Q-125](open-questions.md#q-125)

<a id="c-39"></a>
## C-39 ✅ Resuelta (documental). Texto original: 🟡 El Codex: ¿dos clases de entrada o tres?

- **A** título de [D-155](decision-log.md#d-155) y [plan del Codex mínimo](../superpowers/plans/2026-12-18-codex-minimal.md): «dos clases de entrada» (Concepto y Hallazgo).
- **B** cuerpo de [D-155](../07-audit/decision-log.md#d-155) y `CHANGELOG` v0.15.0: **tres** clases (Habilidad, Concepto, Hallazgo).
- **También**: [D-155](../07-audit/decision-log.md#d-155) está escrita antes que [D-154](../07-audit/decision-log.md#d-154) en el log (se renumeró al fusionar), y dice que los textos son «un borrador mío, a revisar por Horacio» sin autor claro.
- **Resolución sugerida**: corregir el título y el plan, reordenar, y nombrar al autor del borrador.

<a id="c-40"></a>
## C-40 ✅ Resuelta → [D-162](decision-log.md#d-162). Texto original: 🟡 Planes ejecutados que parecen sin empezar

- **A** [`docs/superpowers/plans/`](../superpowers/plans/): `button-editor` (0 de 33 casillas), `codex-minimal` (0/42), `multi-element` (0/24), `scanner-selection` (0/25) y `sign-01` (0/22, todavía solo en la rama `feat/sign-01`) tienen todas las casillas sin marcar. `scanner-selection` dice además `←`/`→` para cambiar de objeto y que el Hacker Mode no se abre sin objeto cerca.
- **B** el `CHANGELOG` los da por hechos; [D-142](decision-log.md#d-142)/[D-144](decision-log.md#d-144) pasaron a `↓`/`↑` y [D-141](decision-log.md#d-141) abre el modo siempre. Los planes de S0 sí marcaron sus casillas.
- **Resolución**: los planes y diseños son registros ([D-162](decision-log.md#d-162)): no se corrigen, y cada uno lleva arriba su estado («ejecutado», lo vigente y lo que lo superó). El plan de `sign-01` recibe la misma línea al integrar su rama.

<a id="c-41"></a>
## C-41 🟡 Abierta — 🟡 El panel de luz sobrevive al reinicio de la sala

- **A** [D-151](decision-log.md#d-151): al morir la sala vuelve a su estado inicial.
- **B** el panel conserva su estado porque la [spec](../06-production/vertical-slice-spec.md#muerte-en-la-slice) pide conservar la práctica completada y [D-153](decision-log.md#d-153) dice que lo revelado queda revelado.
- → [Q-134](open-questions.md#q-134)

<a id="c-42"></a>
## C-42 🟡 Abierta (documental) — 🟡 Desprolijidades del `CHANGELOG`

- **A** [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/), que el `CHANGELOG` dice seguir: una sección por tipo de cambio y enlaces de comparación por versión.
- **B** v0.14.0 tiene dos secciones «Agregado»; H1 figura en v0.14.0 aunque su PR (#37) se integró después del PR de esa versión (#38); los enlaces de comparación al pie llegan solo hasta v0.2.0.
- **Resolución sugerida**: unificar las secciones, mover H1 a v0.15.0 o anotar la excepción, y completar los enlaces.

<a id="c-43"></a>
## C-43 ✅ Resuelta (documental). Texto original: 🟡 Restos de antes de [D-157](../07-audit/decision-log.md#d-157)

- **A** [Q-133](open-questions.md#q-133) sigue «Abierta» y figura entre las abiertas del [README de la auditoría](README.md#estado-actual); la fila **B1** del [plan de cuerpos y materiales](../03-systems/body-material-interaction.md#7-plan-por-pasos-propuesto) dice «Superficie por columna en `codex_core` + `element_position` la usa».
- **B** [Q-139](open-questions.md#q-139) reemplaza a Q-133 y [D-157](decision-log.md#d-157) la resuelve: «**No hay contrato de superficie**»; la sección 10 del mismo plan confirma que B1 se hizo así.
- **Resolución**: Q-133 queda resuelta por [D-157](../07-audit/decision-log.md#d-157), y el plan de cuerpos y materiales describe B1 como lo que es: los objetos creados tienen cuerpo, gravedad y soporte, sin contrato de superficie.

<a id="c-44"></a>
## C-44 ✅ Resuelta (documental). Texto original: 🟡 Las guías de arte dan la Q-16 por abierta

- **A** [art-style-guide](../00-overview/art-style-guide.md#resolución-y-escala): «La escala de la simulación sigue abierta (Q-16)… si S1 cambia el canvas, se revisa esta tabla». [art-direction](../00-overview/art-direction.md#pendiente): resolución base pendiente.
- **B** [D-136](decision-log.md#d-136): la grilla es 320×180, igual al canvas.
- **Resolución sugerida**: remitir a [D-136](../07-audit/decision-log.md#d-136) y dejar abierto solo lo que sigue provisorio (repetir la medición en el equipo de Horacio).

<a id="c-45"></a>
## C-45 🟡 Abierta — 🟡 ¿Escanear cuesta Energy?

- **A** [vertical-slice-spec](../06-production/vertical-slice-spec.md#lo-que-la-slice-usa-de-cada-borrador): «Energy: base 10; botón 1; patada cargada 1; **escaneo de área 1** (E1, E2, E3)».
- **B** [D-153](decision-log.md#d-153): `/scan` es **gratis**.
- **Problema**: no está dicho si `/scan` es el «escaneo de área» de E3 o una cosa distinta.
- → [Q-144](open-questions.md#q-144)

<a id="c-46"></a>
## C-46 ✅ Resuelta (documental). Texto original: 🟡 Los atributos del Mímico y de Naranjoso

- **A** [vertical-slice-spec](../06-production/vertical-slice-spec.md): el Scanner muestra `class="chest"` pero `type: mimic`; Naranjoso tiene `class="friendly"` pero «su script dice `bite`».
- **B** el código ([health-plan](../06-production/health-plan.md#naranjoso-y-mímico)): `data-type="mimic"` y `data-behavior="bite"`.
- **Resolución**: la spec, el bestiario y los documentos usan `data-type="mimic"` y `data-behavior="bite"`, alineados con el HTML real y el código.

<a id="c-47"></a>
## C-47 ✅ Resuelta → [D-163](decision-log.md#d-163) (documental). Texto original: 🟡 S1–S4 nombran dos cosas

- **A** [vertical-slice-spec](../06-production/vertical-slice-spec.md#las-4-soluciones-de-la-pared-v-4): las rutas de la pared se llaman S1 a S4.
- **B** S0 a S3 son los spikes técnicos, y la misma spec los usa en la tabla «Sistemas que hay que construir». El [roadmap](../06-production/prototype-roadmap.md) tiene que aclarar que «no nombran las rutas».
- **C** [world-map](../01-narrative/world-map.md) y [runs-and-death](../03-systems/runs-and-death.md): S1, S5… nombran **santuarios** («el santuario activo de W1 = S1», «un enlace S1 ↔ S5»).
- **Resolución**: las rutas de la pared se nombran R-S1 a R-S4 (de «ruta-solución»); los spikes quedan S0–S3; los santuarios se escriben «santuario 1», «santuario 5», etc. ([D-163](decision-log.md#d-163)).

<a id="c-48"></a>
## C-48 ✅ Resuelta → [D-165](decision-log.md#d-165). Texto original: 🟡 ¿El `div` sin material cuesta Energy dentro del andamio?

- **A** [vertical-slice-spec](../06-production/vertical-slice-spec.md#las-4-soluciones-de-la-pared-v-4): «un `div` sin material en su interior **consume Energy**».
- **B** [D-139](decision-log.md#d-139): el `div` sin material no tiene cuerpo y **no cuesta Energy**.
- **Resolución**: un `div` sin material no cuesta Energy, tampoco dentro del andamio. La spec se corrigió ([D-165](decision-log.md#d-165)).

<a id="c-49"></a>
## C-49 ✅ Resuelta (documental). Texto original: 🟠 Dos decisiones con el mismo número: [D-156](../07-audit/decision-log.md#d-156)

- **A** `dev` (v0.16.0): [D-156](decision-log.md#d-156) = «Los objetos tienen cuerpo físico; cavar empieza atravesando…»; [D-157](../07-audit/decision-log.md#d-157) también ya existe.
- **B** la rama `feat/sign-01` (sin integrar) usa [D-156](../07-audit/decision-log.md#d-156) para «La inscripción `SIGN_01` aparece con la luz…», y así la citan su `CHANGELOG`, el roadmap, el diseño y el plan.
- **Problema**: al integrar `feat/sign-01` quedarían dos [D-156](../07-audit/decision-log.md#d-156) y los enlaces apuntarían a la equivocada. Las decisiones son inmutables, así que no se puede renumerar la que ya está en `dev`.
- **Resolución**: la decisión de SIGN_01 es **[D-158](decision-log.md#d-158)** (renumerada en el commit `7f2924c`, con todas sus menciones), y [D-156](decision-log.md#d-156) queda una sola, la de los objetos con cuerpo físico.

<a id="c-50"></a>
## C-50 ✅ Resuelta (parcial; queda [Q-146](open-questions.md#q-146) para sonido y diálogos). Texto original: 🟡 El arte: ¿de Arturo o sin dueño fijo?

- **A** [D-107](decision-log.md#d-107) y [team-plan](../06-production/team-plan.md#reparto-d-107): Arturo es «dueño de personajes, lore y arte», incluida la guía de estilo y los prompts para generar sprites.
- **B** el mismo team-plan, «Tareas sin dueño fijo (cualquiera las toma)»: mapas de las dos pantallas, **arte** (personaje, tiles, Mímico, Naranjoso, NAVI), sonido básico y diálogos.
- **Resolución**: [D-107](../07-audit/decision-log.md#d-107) prevalece: el arte y los mapas son de Arturo. El team-plan se corrigió. Los diálogos y el sonido quedan pendientes ([Q-146](open-questions.md#q-146)).

## Auditoría completa de docs — 2026-12-19

Detectadas al revisar todo `docs/` después de cerrar las contradicciones altas del timeline. Casi todas son **documentales**.

<a id="c-51"></a>
## C-51 ✅ Resuelta (documental). Texto original: 🟡 Preguntas resueltas citadas como abiertas

- **A** [open-questions](open-questions.md): Q-01, Q-02, Q-04, Q-05, Q-06, Q-08, Q-09, Q-11, Q-87 y Q-91 están resueltas.
- **B** los documentos las citan como abiertas o sin su decisión: [hacker-mode](../03-systems/hacker-mode.md) («¿Hacker Mode pausa el tiempo? — Q-05», resuelta por [D-007](../07-audit/decision-log.md#d-007)), [glossary](../00-overview/glossary.md) (estructura de mapa `PENDIENTE`, Q-09), [architecture](../05-technical/architecture.md) (motor, Q-01; mundo como documento, Q-04), [runtime-security](../05-technical/runtime-security.md) (Q-01, Q-02, Q-11), [entity-model](../03-systems/entity-model.md) («¿Cuál manda?», Q-08), [editor](../05-technical/editor.md) (Q-02), [engine-evaluation](../05-technical/engine-evaluation.md) (Q-06), [team-plan](../06-production/team-plan.md#tareas-pendientes-por-responsable) (arte, Q-87 y Q-91) y [vertical-slice-spec](../06-production/vertical-slice-spec.md#arte-pendiente) («Q-87 resuelta…» y validar la resolución en S1, Q-16, ya decidida en parte por [D-136](../07-audit/decision-log.md#d-136)).
- **C** [entity-model](../03-systems/entity-model.md) (serialización) y [engine-evaluation](../05-technical/engine-evaluation.md) (librerías y plataforma de distribución) usan `PENDIENTE` sin pregunta asociada, y la [leyenda](../README.md#leyenda-de-estados) exige una.
- **Resolución**: cada lugar cita su decisión y dice en presente lo decidido; los temas ya resueltos se borraron de las listas de pendientes. La serialización remite a [G-05](gaps.md#g-05) y la plataforma de distribución a [G-14](gaps.md#g-14), y la [leyenda](../README.md#leyenda-de-estados) acepta para un `PENDIENTE` una pregunta o un hueco.

<a id="c-52"></a>
## C-52 ✅ Resuelta (documental). Texto original: 🟠 Restos de otros esquemas en las fases

- **A** [D-159](decision-log.md#d-159) y [D-160](decision-log.md#d-160): las fases del [team-plan](../06-production/team-plan.md#fases) son el único esquema, y toda rama sale de `dev`.
- **B** el mismo team-plan conserva la «Secuencia de entregas» A–D (ya hecha, parte de la fase 0), que pide «A integrada y verificada en `main`» y «dos ramas desde `main`»; la fila de la fase 1 pide 60 FPS «en 512×288» ([D-136](decision-log.md#d-136) fijó 320×180, ver C-30); el encabezado del team-plan dice `PROPUESTA` y el del [roadmap](../06-production/prototype-roadmap.md) «Secuencia técnica `PROPUESTA`. Sustituye el orden histórico de [05 §13]».
- **Problema**: quien lee el team-plan encuentra dos secuencias y dos ramas base, y las fases figuran como propuesta aunque [D-159](../07-audit/decision-log.md#d-159) las fijó.
- **Resolución**: el team-plan reemplaza la secuencia de entregas por «Cómo se integra» (ramas desde `dev`, el workspace con sus siete crates y los comandos antes de cada PR); las pruebas de mesa quedan fuera de la slice; la fase 1 pide 320×180 ([D-136](../07-audit/decision-log.md#d-136)); los encabezados del team-plan y del roadmap marcan como firmes las fases ([D-159](../07-audit/decision-log.md#d-159)) y el flujo de ramas ([D-160](../07-audit/decision-log.md#d-160)).

<a id="c-53"></a>
## C-53 ✅ Resuelta (documental). Texto original: 🟡 Índice de `docs/` desactualizado

- **A** el contenido actual: hay código, `s1-simulation-plan` se titula «Simulación de materiales (S1)», body-material-interaction y health-plan tienen reglas firmes, y existe `docs/superpowers/` con planes y diseños.
- **B** [docs/README](../README.md): el título «Concepto cerrado · 17 de diciembre de 2026», 07-audit descrito como «Qué falta decidir antes de construir», el índice con «Plan de S1», body-material y health-plan marcados como propuesta, y sin `superpowers/`.
- **Resolución**: [docs/README](../README.md) tiene la portada en presente (qué está en construcción y dónde se ordena), la carpeta `superpowers/` en la tabla y en el índice, las descripciones y estados al día, y la convención de [D-162](decision-log.md#d-162).

<a id="c-54"></a>
## C-54 ✅ Resuelta (documental). Texto original: 🟡 Ideas ya hechas que siguen como guardadas

- **A** el juego y los planes: la asfixia ([D-152](decision-log.md#d-152)), quemarse (H3 del [health-plan](../06-production/health-plan.md)), la gravedad de lo creado (B1 de [body-material-interaction](../03-systems/body-material-interaction.md)), los dos ataques de Naranjoso (H4) y el modelo único de cuerpos y materiales ([D-156](decision-log.md#d-156), [D-157](decision-log.md#d-157)) existe solo en parte: B0 y B1 están hechos, B2 a B5 no.
- **B** [ideas](ideas.md): I-18, I-19, I-22 e I-25 siguen como guardadas (e I-35 sin marcar su avance), con notas del tipo «depende de que exista HP; hasta entonces queda pendiente»; el README de la auditoría cuenta 37 guardadas.
- **Resolución**: I-18, I-19, I-22 e I-25 cerradas en ideas.md con la decisión o el paso que las implementó; I-35 queda **parcial**, porque solo B0 y B1 están hechos (corregido el 2026-12-19: se había cerrado por error).
