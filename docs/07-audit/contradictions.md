# Contradicciones

> Afirmaciones de las fuentes que chocan entre sí o con un principio firme. Ver severidad en [README](README.md).

<a id="c-01"></a>
## C-01 ✅ Resuelta → D-011 — 🔴 CSS no afecta la física… pero las quests de CSS dependen de que sí

- **Afirmación A** [00 §6], [03 §2], [02 §5]: CSS solo cambia presentación/layout; no altera física. Unbreakable Floor enseña que "un cambio visual no necesariamente altera colisiones" [03 §10].
- **Afirmación B** [00 §12]: *Growing Bridge* (ajustar `width`/`height` de un puente), *Alignment Problem* (flex), *Grid Temple* (grid). Para que un puente "crecido" sirva, el jugador debe poder **pisarlo**. *The Shapeshifter* (jefe CSS) amenaza cambiando dimensiones y posiciones [01 §6].
- **Por qué importa**: es la regla que define todo World 2. Si se resuelve mal, o World 2 no tiene puzzles de plataformas, o CSS se vuelve un "modo dios" (ver [R-12](game-breaking-risks.md#r-12)).
- **Resolución sugerida**: distinguir **geometría** de **material** (como en la web real: el layout sí cambia tamaño y posición de cajas; lo que no cambia es el material). Entidades con capacidad `LayoutBound` usan su caja de layout como colisión; las de materia simulada (roca, agua) no. `transform` sería puramente visual (como en la web, no afecta el layout). → [Q-06](open-questions.md)

<a id="c-02"></a>
## C-02 ✅ Resuelta → D-008, D-010 — 🔴 HTML es "estructura y significado"… pero construye rutas físicas

- **A** [00 §6], [02 §4]: HTML enseña estructura y significado, "no estética ni lógica".
- **B** [03 §10]: ruta "Construir una ruta — HTML + capacidades de estructura". [00 §6]: "crear, agrupar, anidar, **duplicar** y conectar estructuras".
- **Problema**: si `<div>` crea una plataforma sólida, HTML confiere física. Además, en la web un `div` vacío mide 0×0 sin CSS: una "plataforma" HTML necesita tamaño, que es CSS.
- → [Q-07](open-questions.md)

<a id="c-03"></a>
## C-03 ✅ Resuelta → D-090 — 🟡 "Everything can be inspected/modified" vs. accesos restringidos

- **A** [00 §1]: frase de diseño absoluta.
- **B** [00 §7], [03 §9, §10]: "todo objeto **accesible**"; Root Access para sistemas protegidos; propiedades ocultas que requieren herramientas avanzadas.
- **Resolución sugerida**: mantener la frase como promesa narrativa ("todo *eventualmente*"), y definir que **todo objeto es inspeccionable al menos con Scanner** (aunque revele "acceso denegado — requiere X"). Nunca un objeto "mudo".

<a id="c-04"></a>
## C-04 ✅ Resuelta → D-017 — 🔴 Evaluación por resultado vs. demostrar conocimiento para progresar

- **A** [00 §7], [02 §8]: se evalúa el estado alcanzado, cualquier ruta válida.
- **B** [00 §9]: la ayuda no debe regalar "conocimientos críticos que el jugador **necesita demostrar** para progresar". [02 §10]: mastery = reutilizar con menos asistencia.
- **Problema**: si en World 3 el jugador resuelve todo con ácido (ruta física), cumple el objetivo sin haber escrito un `if`. ¿Avanza o no?
- → [Q-12](open-questions.md)

<a id="c-05"></a>
## C-05 ✅ Resuelta → [D-036](decision-log.md). Texto original: 🟠 NAVI construye y hackea vs. la ayuda no sustituye el aprendizaje

- **A** [00 §8], [04 §2, §6]: NAVI puede "construir un elemento completo" y "ejecutar un hack del mundo".
- **B** [00 §9], [04 §7]: la ayuda "debe ahorrar esfuerzo, no sustituir automáticamente el aprendizaje requerido para avanzar".
- **Problema**: con suficientes Tokens, NAVI resuelve los Challenge y Mastery por el jugador.
- → [Q-13](open-questions.md)

<a id="c-06"></a>
## C-06 🟡 Parcial → D-006, D-036, D-055 — 🟡 NAVI falible vs. NAVI con feedback real del motor vs. "no debe sentirse injusto"

- **A** [04 §3]: NAVI comete errores (`<buttonn>`).
- **B** [05 §12]: NAVI opera con la misma API y **recibe feedback real del motor** (por lo tanto podría autocorregirse antes de entregar).
- **C** [04 §3]: el error no debe sentirse una trampa injusta — pero el jugador **pagó Tokens**.
- **Resolución sugerida**: los errores de NAVI son **deliberados y autorados** (no fallos reales), con probabilidad que depende del costo pagado (ayuda barata = más propensa a error) o del arco narrativo. Si NAVI falla, el diagnóstico es gratis.
- → [Q-03](open-questions.md), [Q-13](open-questions.md)

<a id="c-07"></a>
## C-07 ✅ Resuelta → D-018 — 🟠 Cuatro "energías": Tokens, Energy, Electricity, Data

- Tokens = "**energía computacional** o capacidad de procesamiento" [04 §6].
- Energy = material/sistema que "alimenta máquinas y mecanismos" [03 §3].
- Electricity = "se propaga por conductores y activa mecanismos" [03 §3].
- Data = "alimenta sistemas digitales" [03 §3].
- Quest *Energy Core*: "administrar energía como estado" [00 §12].
- **Problema**: el jugador no podrá distinguir qué recurso es cuál; el código tampoco.
- → [Q-14](open-questions.md)

<a id="c-08"></a>
## C-08 ✅ Resuelta → D-078, D-081, D-082 — 🟡 Dos definiciones de MVP

- [00 §14]: 8–12 quests, 5 conocimientos, quest final de síntesis, zona HTML o híbrida.
- [05 §9]: 1 quest abierta, 1 entrada del Codex, subconjuntos de HTML+CSS+JS, 3–5 materiales.
- Ver propuesta de reconciliación en [mvp-and-vertical-slice](../06-production/mvp-and-vertical-slice.md#propuesta-de-reconciliación-a-confirmar). → [Q-25](open-questions.md)

<a id="c-09"></a>
## C-09 ✅ Resuelta → D-082 (la vertical slice incluye HTML) — 🟡 El roadmap de prototipos omite HTML

- [05 §13]: P3 CSS-like, P4 JS API — sin HTML.
- [00 §3], [05 §9]: World 1 es HTML; el MVP incluye subconjunto HTML.

<a id="c-10"></a>
## C-10 ✅ Resuelta → D-093 — 🟠 Orden pedagógico HTML→CSS→JS vs. la quest de referencia necesita todo

- [00 §3]: progresión por mundos.
- [03 §10], [05 §10]: la vertical slice y Unbreakable Floor usan materiales + HTML + CSS + JS API + loops simultáneamente.
- **Problema**: la slice no prueba la experiencia real de un jugador de World 1. Aceptable si la slice se declara como "prueba de sistemas", no de pedagogía. → [Q-25](open-questions.md)

<a id="c-11"></a>
## C-11 ✅ Resuelta → D-089 — 🟠 Determinismo/consistencia vs. simulación solo en regiones activas

- [03 §11]: reglas deterministas; el mundo reacciona de forma consistente.
- [00 §14], [03 §11]: simular en detalle solo regiones activas/visibles.
- **Problema**: un fuego que se "congela" fuera de pantalla rompe la consistencia y permite exploits ([R-13](game-breaking-risks.md#r-13)).
- **Resolución sugerida**: salas como unidad de simulación (todo lo de la sala activa se simula; al salir, la sala se "resuelve" hasta un estado estable o se pausa de forma explícita y diegética).

<a id="c-12"></a>
## C-12 ✅ Resuelta → D-016 — 🟠 Consecuencias significativas vs. reversión indefinida

- [02 §8]: las consecuencias colaterales son parte del aprendizaje.
- [04 §8], [05 §7]: deshacer "si el mundo lo permite", "cuando sea coherente".
- **Problema**: undo universal anula las consecuencias; sin undo, hay softlocks ([R-09](game-breaking-risks.md#r-09)).
- → [Q-11](open-questions.md)

<a id="c-13"></a>
## C-13 ✅ Resuelta en lo básico → D-015, D-023 — 🔴 Jefes, enemigos y proyectiles sin sistema de combate ni salud

- [01 §6]: jefes por mundo. [04 §4]: NULL inyecta lógica "en enemigos", cambia "proyectiles". [00 §1]: "criaturas".
- No existe: salud del jugador, daño, muerte, checkpoints, ataque, enemigos comunes.
- → [Q-10](open-questions.md)

<a id="c-14"></a>
## C-14 ✅ Resuelta → [D-037](decision-log.md). Texto original: 🟠 ¿Lo digital es material?

- [03 §3]: Data, Corruption, Energy y Virus en la misma tabla que Water y Sand.
- [00 §10], [03 §2]: capa física y capa digital separadas, con "puentes".
- **Problema**: define si la simulación de celdas tiene que manejar materiales digitales (partículas de virus) o si lo digital vive en el grafo de nodos/conexiones.
- → [Q-15](open-questions.md)

<a id="c-15"></a>
## C-15 ✅ Resuelta → [D-077](decision-log.md). Texto original: 🟡 `:hover` y media queries en un plataformero

- [02 §5]: `:hover` "ante puntero o interacción equivalente"; media queries "según viewport".
- No hay puntero ni viewport definidos en un juego de personaje. → [Q-24](open-questions.md)

<a id="c-16"></a>
## C-16 ✅ Resuelta → D-008, D-035, D-043 — 🟡 Mundos como etapas lineales vs. mundo abierto con regresos

- [00 §3]: tabla World 0→4.
- [00 §3], [01 §4]: "no compartimentos estancos", regresos y aplicaciones nuevas.
- No se contradicen del todo, pero la estructura de mapa no está decidida. → [Q-09](open-questions.md)

<a id="c-17"></a>
## C-17 ✅ Resuelta → [D-029](decision-log.md). Texto original: 🟠 Energy escasa vs. experimentar sin penalización

- **A** [D-002](decision-log.md), [02 §3]: equivocarse no debe castigarse de forma desproporcionada; la fase Experimentation es para probar variantes.
- **B** [D-018](decision-log.md), [D-019](decision-log.md): ejecutar código gasta Energy, que se consigue comiendo, peleando y resolviendo desafíos.
- **Problema**: un jugador sin Energy no puede probar código → no puede aprender → tiene que salir a buscar comida o pelear para poder pensar.
- **Resolución sugerida**: probar y editar es gratis; solo cuestan los cambios físicos vía `world.*`. Ver [resources](../03-systems/resources.md#energy-de-dónde-sale-y-qué-la-consume). → [Q-33](open-questions.md)

<a id="c-18"></a>
## C-18 ✅ Resuelta → [D-023](decision-log.md) (generación por plantillas + santuarios). Texto original: "Lógica roguelike" vs. mundo autorado y progresión pedagógica

- **A** [D-021](decision-log.md): lógica de tipo roguelike al morir.
- **B** [00 §3], [D-008](decision-log.md), [D-010](decision-log.md): mundo diseñado a mano, salas fijas, mapa persistente, conocimiento acumulativo, backtracking con elementos dormidos.
- **Problema**: "roguelike" suele implicar muerte permanente, niveles generados al azar y empezar de cero cada partida. Cualquiera de esas tres cosas rompe el diseño pedagógico (no se puede garantizar el orden de los conceptos ni que los elementos dormidos existan). Una versión **liviana** (perder consumibles, ir a buscar tus cosas) sí es compatible.
- → [Q-32](open-questions.md)

<a id="c-19"></a>
## C-19 ✅ Resuelta → [D-041](decision-log.md). Texto original: 🟠 Errores que generan bugs vs. experimentar sin castigo

- **A** [D-002](decision-log.md), [02 §3]: equivocarse produce feedback y no castigo desproporcionado.
- **B** Propuesta del diseñador: un error al compilar crea bugs (virus que atacan, caos en el mundo).
- **Problema**: los principiantes son los que más se equivocan; si cada error los ataca, dejan de probar. Además, morir por un bug lleva al santuario y regenera el tramo: un error de tipeo podría costar 30 minutos.
- **Resolución sugerida**: solo errores de ejecución, solo en zonas con influencia de NULL, nunca en fases de práctica, gravedad escalable. Ver [null](../01-narrative/null.md#bugs-de-compilación-propuesta). → [Q-45](open-questions.md)

<a id="c-20"></a>
## C-20 ✅ Resuelta → [D-055](decision-log.md) (canales separados: errores de NAVI en el código, señales de NULL en la voz). Texto original: 🟠 Errores honestos de NAVI vs. señales de NULL suplantándola

- **A** [D-006](decision-log.md), [04 §3]: NAVI se equivoca a propósito, por ejemplo con un typo (`<buttonn>`).
- **B** [D-050](decision-log.md): una letra mal escrita es señal de que quien habla es NULL.
- **Problema**: si un typo puede ser un error honesto de NAVI o la firma de NULL, el jugador no puede distinguirlos; o desconfía siempre de NAVI, o nunca detecta a NULL.
- **Resolución sugerida**: separar canales. Los errores de NAVI están **en el código** y ella habla normal (y los admite si le preguntás). Las señales de NULL están **en la voz y el mensaje** (nombre mal escrito, tono, palabras, ofertas que NAVI nunca haría, `sender` inspeccionable). → [Q-51](open-questions.md)

<a id="c-21"></a>
## C-21 ✅ Resuelta → [D-082](decision-log.md). Texto original: 🟡 Vertical slice "inicial" vs. World 0 sin programación

- **A** [D-081](decision-log.md): la vertical slice son 1 o 2 pantallas del **inicio** del juego.
- **B** [01 §3] / [world-structure](../01-narrative/world-structure.md): en World 0 el jugador **todavía no puede programar**.
- **Problema**: si la slice son literalmente las dos primeras pantallas, no prueba lo central del juego (código ↔ mundo, materiales, varias soluciones).
- **Resolución sugerida**: pantalla 1 = final de World 0; pantalla 2 = primera sala de World 1, donde aparece el editor. → [Q-67](open-questions.md)

<a id="c-22"></a>
## C-22 ✅ Resuelta → [D-097](decision-log.md). Texto original: 🟡 Media queries según el estado del mundo vs. no inventar CSS

- **A** [D-077](decision-log.md): media queries según el estado del mundo (noche, poca Energy).
- **B** [D-009](decision-log.md): nada del juego se disfraza de sintaxis real; no se inventan features de CSS.
- **Problema**: `@media (energy: low)` no existe en CSS real; enseñarlo sería enseñar algo falso.
- **Resolución sugerida**: tamaño de sala → `@media (max-width)`; noche → `@media (prefers-color-scheme: dark)`; otros estados → **clases** que el juego pone en la raíz (`.low-energy .puente { … }`). Todo es CSS real. → [Q-78](open-questions.md), [editor-grammar](../05-technical/editor-grammar.md#estado-del-mundo-en-css-sin-inventar-sintaxis)

<a id="c-23"></a>
## C-23 ✅ Resuelta → [D-108](decision-log.md). Texto original: 🟡 NAVI "sabe mucho más que el jugador" vs. NAVI con amnesia

- **A** [04 §3] / [navi](../01-narrative/navi.md#arco): al inicio NAVI sabe mucho más que el jugador.
- **B** [D-058](decision-log.md): NAVI no recuerda ni su nombre.
- **Resolución sugerida**: la amnesia es de **identidad e historia** (quién es, qué pasó con NULL, el Modelo), no **técnica**: sigue sabiendo cómo funciona el mundo y el código. Por eso puede enseñar desde el principio, pero no puede explicar por qué el mundo está roto. → [Q-88](open-questions.md)
