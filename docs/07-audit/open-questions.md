# Preguntas abiertas

> Prioridad: **P0** bloquea arquitectura · **P1** bloquea sistemas/contenido · **P2** se puede posponer.
> Se responden por **rondas**. Al responder: crear `D-xxx` en [decision-log](decision-log.md) y actualizar documentos.
> "Recomendación" = sugerencia del auditor, no decisión.

## Ronda 1 — Fundamentos (P0)

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
<a id="q-01"></a>
| Q-01 | **Plataforma y motor.** ¿PC/web/consola? ¿Motor (web nativo con TypeScript + Canvas/WebGL, Godot, Unity, otro)? | G-02, G-14 | **Web/TypeScript**: el juego enseña HTML/CSS/JS y un motor web permite parsear/ejecutar subconjuntos reales con herramientas existentes; PC (teclado) como plataforma primaria. | ✅ Resuelta → [D-013](../07-audit/decision-log.md#d-013), [D-014](../07-audit/decision-log.md#d-014) |
<a id="q-02"></a>
| Q-02 | **Realismo del código.** ¿El jugador escribe un subconjunto de **HTML/CSS/JS reales** (válido fuera del juego) o una gramática propia "parecida"? ¿La escalera A–F va por concepto o por mundo? | G-06, C-15 | Subconjunto **real** (todo lo que se escribe en el juego funciona en un navegador). Escalera **por concepto**. | ✅ Resuelta (en principio) → [D-009](../07-audit/decision-log.md#d-009) |
<a id="q-03"></a>
| Q-03 | **NAVI: ¿LLM real, autorada o híbrida?** | G-10, C-06, R-11 | **Autorada** (pistas y código escritos por diseño, errores deliberados). Opcional futuro: LLM solo para explicar. | ✅ Resuelta → [D-006](../07-audit/decision-log.md#d-006) |
<a id="q-04"></a>
| Q-04 | **El mundo como documento.** ¿Cada entidad es un nodo de un árbol tipo DOM (tag, `id`, `class`, padre/hijos)? ¿Un documento por sala? ¿World API = DOM real (`document.getElementById`) o API aparte (`world.getObject`)? | G-01, G-07 | **Un documento por sala**; entidades = elementos; el jugador usa **DOM real** (`querySelector`, `addEventListener`) + una extensión mínima `world.*` solo para física/materiales. | ✅ Resuelta (en principio) → [D-010](../07-audit/decision-log.md#d-010) |
<a id="q-05"></a>
| Q-05 | **El tiempo al editar.** ¿El mundo se pausa al abrir editor/Hacker Mode? | G-03, bosses | **Pausa** al editar; los desafíos de timing se resuelven escribiendo código que se ejecuta **después** (automatización), no tipeando rápido. | ✅ Resuelta → [D-007](../07-audit/decision-log.md#d-007) |
<a id="q-06"></a>
| Q-06 | **CSS y colisiones.** (A) CSS nunca afecta colisiones; rediseñar Growing Bridge/Alignment/Grid. (B) Entidades `LayoutBound` cuya colisión sigue su caja de layout; el resto (materia) no. (C) Otra. | C-01, R-12 | **(B)**, con `transform` puramente visual (fiel a la web: layout cambia geometría, nunca material). | ✅ Resuelta (en principio) → [D-011](../07-audit/decision-log.md#d-011) |
<a id="q-07"></a>
| Q-07 | **HTML y lo físico.** ¿Los elementos que crea el jugador existen físicamente (son pisables)? ¿Un `<button>` creado en World 1 "hace algo" sin JS? | C-02 | Los elementos creados aparecen dentro de **contenedores `LayoutBound`** existentes (paneles, andamios) que les dan forma. El `<button>` solo funciona porque el mecanismo **ya tiene** un listener esperando un botón con cierto `id` (se revela al inspeccionar) — en World 3 el jugador escribe ese listener. | ✅ Resuelta → [D-008](../07-audit/decision-log.md#d-008) |
<a id="q-08"></a>
| Q-08 | **Permisos de la World API.** ¿Qué propiedades son escribibles, en qué rangos, sobre qué objetos, y cuánto cuesta escribir? ¿`destructible` es propiedad o capacidad? | R-01–R-04, G-07 | Matriz por propiedad (lectura/escritura/rango/acceso/costo); jugador y objetivos de quest **sellados**; escribir cuesta **Energy**; alcance = sala actual. `Destructible` es capacidad, no propiedad. | ✅ Resuelta (en principio) → [D-012](../07-audit/decision-log.md#d-012) |

## Ronda 2 — Sistemas (P1)

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
<a id="q-09"></a>
| Q-09 | Estructura del mapa: ¿niveles lineales, hub, metroidvania interconectado? | C-16, R-17 | Hub + mundos semi-abiertos con atajos (metroidvania liviano). | ✅ Resuelta → [D-008](../07-audit/decision-log.md#d-008), [D-035](../07-audit/decision-log.md#d-035) |
<a id="q-10"></a>
| Q-10 | ¿Hay salud, daño, muerte, enemigos, ataque? ¿Qué verbos físicos tiene el jugador (agarrar, empujar, cargar, romper)? ¿Inventario? | C-13, G-04, G-16, G-20 | Muerte con respawn inmediato en checkpoint de sala; sin ataque directo (los enemigos se resuelven hackeando); verbos: agarrar/soltar/empujar contenedores. | ✅ Resuelta → [D-015](../07-audit/decision-log.md#d-015) |
<a id="q-11"></a>
| Q-11 | Reversión y softlocks: ¿undo universal, reset de sala, snapshots, objetos protegidos? | C-12, R-09 | **Reset de sala** diegético ("restaurar backup") siempre disponible + objetos críticos `Protected`. Sin undo granular. | ✅ Resuelta → [D-016](../07-audit/decision-log.md#d-016) |
<a id="q-12"></a>
| Q-12 | ¿Hay "puertas de conocimiento" que exigen usar el concepto del mundo para avanzar, o cualquier ruta vale siempre? | C-04, R-10 | Quests **abiertas** en general; las de **Mastery** (fin de cada mundo) exigen el concepto (evaluado por estado verificable que solo ese concepto produce). | ✅ Resuelta → [D-017](../07-audit/decision-log.md#d-017) |
<a id="q-13"></a>
| Q-13 | ¿NAVI puede actuar en Challenge/Mastery? ¿Hay reembolso si se equivoca? | C-05, C-06 | En Mastery solo pistas, no generación/ejecución. Diagnóstico de errores de NAVI gratis. | ✅ Resuelta → [D-036](../07-audit/decision-log.md#d-036), [D-117](../07-audit/decision-log.md#d-117) |
<a id="q-14"></a>
| Q-14 | Taxonomía de recursos: Tokens vs Energy vs Electricity vs Data. ¿Cuáles se fusionan o renombran? | C-07 | **Tokens** = moneda meta para NAVI (renombrar su "lore" a "ciclos de NAVI" o similar). **Energy** = recurso del jugador para ejecutar código/escribir propiedades. **Electricity** = fenómeno físico. **Data** = flujo en conexiones. | ✅ Resuelta → [D-018](../07-audit/decision-log.md#d-018) |
<a id="q-15"></a>
| Q-15 | ¿Data/Corruption/Virus/Energy son partículas en la cuadrícula o viven en el grafo de nodos? | C-14 | Viven en el **grafo** (nodos/conexiones); Corruption puede tener manifestación visual en celdas pero no es fluido. | ✅ Resuelta → [D-037](../07-audit/decision-log.md#d-037) |
<a id="q-16"></a>
| Q-16 | Escala de simulación: ¿píxel a píxel (tipo Noita) o tile/celda grande? ¿Todo el mundo es simulable o solo zonas? | sim, arte | Celdas pequeñas solo en **zonas de simulación** marcadas; resto tiles rígidos. | Parcial → [D-038](../07-audit/decision-log.md#d-038); resolución 320×180 → [D-136](../07-audit/decision-log.md#d-136) (provisoria hasta medir en el equipo de Horacio) |
<a id="q-17"></a>
| Q-17 | Tokens: ¿se compran con dinero real? ¿cap? ¿otros sumideros? ¿se recuperan? | G-09, R-06 | **Nunca con dinero real**. Cap por mundo; sumideros adicionales opcionales (entradas extra del Codex, cosméticos). | ✅ Resuelta → [D-039](../07-audit/decision-log.md#d-039) (sumideros → Q-46) |
<a id="q-18"></a>
| Q-18 | Ofertas de NULL: ¿mecánica concreta y costo oculto? ¿afectan el final? | G-11 | Ofertas en momentos de frustración; aceptar resuelve pero **NULL toma control** del objeto/zona (ya no es inspeccionable) y suma a un contador que altera el final. | ✅ Resuelta → [D-040](../07-audit/decision-log.md#d-040) (recuperación → Q-44) |

### Derivadas de la ronda 2

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
<a id="q-28"></a>
| Q-28 | ¿De dónde sale la Energy? ¿Se regenera sola, en cargadores, ambas? ¿Máximo? | resources, R-21 | Máximo ampliable; regeneración lenta fuera de combate + recarga rápida en cargadores | Parcial → [D-019](../07-audit/decision-log.md#d-019) (ver Q-33, Q-34) |
<a id="q-29"></a>
| Q-29 | Inventario: ¿capacidad (ilimitada, slots, peso)? ¿categorías? ¿los líquidos requieren contenedor? | player | Slots por categoría; líquidos siempre en contenedor | ✅ Resuelta → [D-020](../07-audit/decision-log.md#d-020) |
<a id="q-30"></a>
| Q-30 | Muerte: ¿penalidad? ¿checkpoints internos en salas grandes? | player, R-19 | Sin penalidad, solo reubicación; checkpoints en salas grandes | ✅ Resuelta → [D-021](../07-audit/decision-log.md#d-021), reemplazada parcialmente por [D-023](../07-audit/decision-log.md#d-023) |
<a id="q-31"></a>
| Q-31 | ¿Agregamos **Memory** (cupo de scripts activos) y **Fragmentos de memoria** (coleccionables)? | resources, R-07, R-14 | Sí a ambos | ✅ Resuelta (provisoria) → [D-022](../07-audit/decision-log.md#d-022) |
<a id="q-32"></a>
| Q-32 | ¿Qué significa "roguelike" acá? (a) solo perder algunos objetos al morir, (b) además ir a buscar tus cosas donde moriste, (c) niveles generados al azar, (d) muerte permanente / empezar de cero | C-18, R-23 | (a)+(b): compatibles con el diseño; (c) y (d) lo rompen | ✅ Resuelta → [D-023](../07-audit/decision-log.md#d-023) |
<a id="q-33"></a>
| Q-33 | ¿Qué acciones consumen Energy? | C-17 | Probar/editar y cambios CSS/HTML gratis; solo cuestan los cambios físicos vía `world.*` | ✅ Resuelta → [D-029](../07-audit/decision-log.md#d-029) |
<a id="q-34"></a>
| Q-34 | ¿Los monstruitos reaparecen? ¿Siempre dan Energy? | R-22, G-20 | Reaparecen al restaurar backup o tras mucho tiempo, pero solo dan Energy la primera vez (o cada vez menos) | ✅ Resuelta → [D-024](../07-audit/decision-log.md#d-024) |
<a id="q-35"></a>
| Q-35 | Al morir, ¿qué se pierde y qué se conserva? (inventario por categoría, Energy, Tokens, herramientas de acceso, Fragmentos) | R-25 | Se conservan Codex, herramientas, Fragmentos y llaves; se pierden consumibles y materiales; Energy vuelve a un valor base | ✅ Resuelta → [D-026](../07-audit/decision-log.md#d-026) |
<a id="q-36"></a>
| Q-36 | Santuarios: ¿cuántos por mundo? ¿se activan solos o hay que repararlos (p. ej. con el concepto del tramo)? | R-28 | Ajustar al tiempo de recorrido y reparar con lo aprendido | ✅ Resuelta → [D-030](../07-audit/decision-log.md#d-030), [D-114](../07-audit/decision-log.md#d-114) |
<a id="q-37"></a>
| Q-37 | Generación: ¿qué tan "al azar"? ¿solo orden de salas, o también parámetros dentro de cada puzzle? | R-27 | Ambas, dentro de rangos declarados por cada plantilla | ✅ Resuelta → [D-027](../07-audit/decision-log.md#d-027), [D-127](../07-audit/decision-log.md#d-127) |
<a id="q-38"></a>
| Q-38 | Al repetir un tramo, ¿las quests vuelven a dar Tokens/Energy? | R-26 | Tokens solo la primera vez por partida; en repeticiones, Energy reducida | ✅ Resuelta → [D-028](../07-audit/decision-log.md#d-028) |
<a id="q-39"></a>
| Q-39 | Duración objetivo por mundo y total (propuesta ~16–23 h) | santuarios | Medir el primer recorrido | ✅ Resuelta → [D-031](../07-audit/decision-log.md#d-031), [D-124](../07-audit/decision-log.md#d-124) |
<a id="q-40"></a>
| Q-40 | ¿Qué usos de Energy entran? (E1–E8, X1–X8) | [D-029](../07-audit/decision-log.md#d-029) | MVP: E1, E2, E3, X1, X2, X3 | ✅ Resuelta → [D-032](../07-audit/decision-log.md#d-032) |
<a id="q-41"></a>
| Q-41 | ¿Hay depósito en los santuarios? ¿De qué tamaño? | R-31 | Depósito chico (2–3 slots) | ✅ Resuelta → [D-033](../07-audit/decision-log.md#d-033) |
<a id="q-42"></a>
| Q-42 | ¿Cómo crece el valor base de Energy? (por mundo, por mejoras en santuario, por Mastery) | [D-026](../07-audit/decision-log.md#d-026) | Mejora en santuarios con recursos del tramo + salto al completar cada Mastery | ✅ Resuelta → [D-034](../07-audit/decision-log.md#d-034) |
<a id="q-43"></a>
| Q-43 | Si volvés a un mundo viejo desde el hub y morís, ¿dónde reaparecés? | R-34 | En el último santuario activado **del mundo en que moriste** | ✅ Resuelta → [D-043](../07-audit/decision-log.md#d-043) |
<a id="q-44"></a>
| Q-44 | ¿Cómo se recupera una zona tomada por NULL? | R-33, [D-040](../07-audit/decision-log.md#d-040) | Desafío propio: inspeccionar lo que NULL cambió y revertirlo, o purgar con Energy + antivirus; cuesta más que haberla resuelto | ✅ Resuelta → [D-042](../07-audit/decision-log.md#d-042) |
<a id="q-45"></a>
| Q-45 | Bugs de compilación: ¿qué errores los generan y dónde? | C-19, R-32 | Solo errores de ejecución, en zonas con influencia de NULL, nunca en práctica; sus virus no dan Energy | ✅ Resuelta → [D-041](../07-audit/decision-log.md#d-041) |
<a id="q-46"></a>
| Q-46 | ¿Qué sumideros de Tokens extra entran? (T4–T9) | [D-039](../07-audit/decision-log.md#d-039) | T4 (alternativa para memorias secundarias), T5 (planos), T6 (ampliaciones del laboratorio), T7 (pistas de secretos) | ✅ Resuelta → [D-044](../07-audit/decision-log.md#d-044), [D-111](../07-audit/decision-log.md#d-111), [D-116](../07-audit/decision-log.md#d-116) |

## Ronda 3 — Narrativa y producto (P2)

| ID | Pregunta | Resuelve | Estado |
|---|---|---|---|
<a id="q-19"></a>
| Q-19 | ¿Se confirma el origen compartido NAVI/NULL? | navi, null | ✅ Resuelta → [D-047](../07-audit/decision-log.md#d-047) |
<a id="q-20"></a>
| Q-20 | ¿Quién es el protagonista? ¿Qué causó la fragmentación? ¿Final(es)? | G-15 | ✅ Resuelta → [D-046](../07-audit/decision-log.md#d-046), [D-047](../07-audit/decision-log.md#d-047), [D-049](../07-audit/decision-log.md#d-049) (detalles → Q-48, Q-49, Q-52) |
<a id="q-21"></a>
| Q-21 | Público objetivo (edad, conocimiento previo), idioma(s) del juego (UI/diálogos; el código siempre en inglés), duración objetivo. | G-14 | ✅ Resuelta → [D-060](../07-audit/decision-log.md#d-060) |
<a id="q-22"></a>
| Q-22 | ¿Persisten los scripts del jugador entre salas/sesiones? | G-05, R-07 | ✅ Resuelta → [D-075](../07-audit/decision-log.md#d-075) |
<a id="q-23"></a>
| Q-23 | ¿Qué es Root Access y cuándo se obtiene? | G-12, R-15 | ✅ Resuelta → [D-074](../07-audit/decision-log.md#d-074), [D-076](../07-audit/decision-log.md#d-076) |
<a id="q-24"></a>
| Q-24 | ¿Qué significan `:hover` y media queries en el mundo? | C-15 | ✅ Resuelta → [D-077](../07-audit/decision-log.md#d-077) |
<a id="q-25"></a>
| Q-25 | ¿Separamos "Vertical Slice" (prueba de sistemas) y "MVP" (prueba de progresión)? | C-08, C-10 | ✅ Resuelta → [D-078](../07-audit/decision-log.md#d-078), [D-081](../07-audit/decision-log.md#d-081) |
<a id="q-26"></a>
| Q-26 | ¿Cómo se mide mastery y para qué se usa? | G-13 | ✅ Resuelta → [D-083](../07-audit/decision-log.md#d-083) |
<a id="q-27"></a>
| Q-27 | Estados de resultado: ¿agregar `SyntaxError` y `Denied`? ¿Qué significa "esperado" en `UnexpectedBehavior`? ¿Niveles de verbosidad del feedback? | R-16 | ✅ Resuelta → [D-084](../07-audit/decision-log.md#d-084) (→ Q-68) |

### Derivadas de la ronda 3

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
<a id="q-47"></a>
| Q-47 | El nombre **NAVI** coincide con un personaje compañero muy conocido de otra saga (un hada guía). ¿Lo mantenemos o buscamos variante? | [D-045](../07-audit/decision-log.md#d-045) | Evaluar: riesgo de comparación y posible conflicto de marca; alternativas que mantienen la idea de "navegar/guiar": **NAVA, NAVIS, NEVI, VEIA** | ✅ Resuelta → [D-052](../07-audit/decision-log.md#d-052) |
<a id="q-48"></a>
| Q-48 | ¿Qué pasó con el Modelo tras el split? ¿Lo fragmentó el split? ¿Es el objetivo final? | story | El split fragmentó al Modelo; sus pedazos son los Fragmentos de memoria; recomponerlo es el final "Equilibrio" | ✅ Resuelta → [D-053](../07-audit/decision-log.md#d-053) |
<a id="q-49"></a>
| Q-49 | ¿Cómo se conectan mundo real y digital? ¿El jugador vuelve al mundo real? | story, endings | Las computadoras reales murieron por la corrupción digital; según el final, reviven (libres o controladas por NULL) | ✅ Resuelta → [D-054](../07-audit/decision-log.md#d-054) |
<a id="q-50"></a>
| Q-50 | Niveles donde NAVI retiene a NULL: ¿cuántos y cómo se anuncian? | R-39 | 1–2 por mundo, anunciados por NAVI al entrar, nunca en Mastery | ✅ Resuelta → [D-070](../07-audit/decision-log.md#d-070) |
<a id="q-51"></a>
| Q-51 | Reglas de la suplantación de NULL | C-20, R-36, R-37 | Las de [null](../01-narrative/null.md#null-se-hace-pasar-por-navi) | ✅ Resuelta → [D-055](../07-audit/decision-log.md#d-055) |
<a id="q-52"></a>
| Q-52 | ¿Qué factores deciden el final y cuántos finales hay? | endings, R-38 | Los de [endings](../01-narrative/endings.md); uso de NAVI no penaliza | ✅ Resuelta → [D-072](../07-audit/decision-log.md#d-072) |
<a id="q-53"></a>
| Q-53 | ¿NAVIGATION era el nombre del **Modelo** o solo el de la pareja NAVI + GATION? ¿El final bueno reúne a NAVI y NULL? | story | NAVIGATION = el Modelo; al recomponerlo, NULL recupera su nombre (GATION) en el final Equilibrio | ✅ Resuelta → [D-061](../07-audit/decision-log.md#d-061) |
<a id="q-54"></a>
| Q-54 | ¿Qué acciones habilitan los Fragmentos de memoria? | [D-053](../07-audit/decision-log.md#d-053) | Restaurar memorias de NAVI, abrir puertas del Modelo, mejoras permanentes chicas; cuántos se juntan decide el final | ✅ Resuelta → [D-062](../07-audit/decision-log.md#d-062) |
<a id="q-55"></a>
| Q-55 | ¿Qué intensidad de terror tiene el bestiario? | R-42 | Inquietante, no gore; depende de Q-21 | ✅ Resuelta → [D-073](../07-audit/decision-log.md#d-073) |
<a id="q-56"></a>
| Q-56 | ¿Cuánto se adapta NULL al jugador (aprende tus rutas)? | R-40 | Solo elige variantes validadas, con tope, nunca en Mastery | ✅ Resuelta → [D-071](../07-audit/decision-log.md#d-071) |
<a id="q-57"></a>
| Q-57 | ¿Qué criaturas y situaciones del bestiario entran al MVP? | bestiary | Zombie, Gólem y Mímico (World 1, conceptos simples) | ✅ Resuelta → [D-063](../07-audit/decision-log.md#d-063) |
<a id="q-58"></a>
| Q-58 | ¿Cómo consigue el jugador las letras del nombre de NAVI? | [D-058](../07-audit/decision-log.md#d-058) | Una letra por Mastery de W0 a W3; recuerda su nombre al entrar a W4 | ✅ Resuelta → [D-069](../07-audit/decision-log.md#d-069) |
<a id="q-59"></a>
| Q-59 | ¿Qué hace exactamente la infección del zombie y cómo se cura? | R-45 | Estado temporal: NULL toma un poco de tu código; se cura en santuario, con antídoto o al morir | ✅ Resuelta → [D-065](../07-audit/decision-log.md#d-065) |
<a id="q-60"></a>
| Q-60 | ¿Cuántas veces se rearman el esqueleto y el zombie, y cómo se los termina para siempre? | R-44 | 3 rearmados; esqueleto: llevarse el cráneo; zombie: terminar su proceso | ✅ Resuelta → [D-064](../07-audit/decision-log.md#d-064) |
<a id="q-61"></a>
| Q-61 | ¿Naranjoso se llama igual en inglés? | R-46 | Sí: nombre propio, no se traduce (le da identidad) | ✅ Resuelta → [D-067](../07-audit/decision-log.md#d-067) |
<a id="q-62"></a>
| Q-62 | ¿Qué pasa con NULL cuando NAVI recuerda su nombre? | [D-058](../07-audit/decision-log.md#d-058) | Confrontación al final de W3 | ✅ Resuelta → [D-122](../07-audit/decision-log.md#d-122) |
<a id="q-63"></a>
| Q-63 | ¿Qué es Root Access en definitiva? Opciones A–G en [hacker-mode](../03-systems/hacker-mode.md#root-access) | [D-074](../07-audit/decision-log.md#d-074), R-15 | D + C + B | ✅ Resuelta → [D-076](../07-audit/decision-log.md#d-076) (F → Q-65) |
<a id="q-64"></a>
| Q-64 | ¿Se pueden pegar recetas del Codex en un Mastery? | R-48 | No: el Mastery evalúa que lo escribas vos | ✅ Resuelta → [D-080](../07-audit/decision-log.md#d-080) |
<a id="q-65"></a>
| Q-65 | ¿Cuándo y cómo se puede crear tipos nuevos de entidad (Root F)? | [D-076](../07-audit/decision-log.md#d-076) | En la sala laboratorio del hub (T6) después de terminar el juego (sin límites), y una versión limitada en World 4 (combinar capacidades existentes) | ⏸️ En ideas → [D-079](../07-audit/decision-log.md#d-079) (I-01) |
<a id="q-66"></a>
| Q-66 | ¿El primer prototipo a construir es una vertical slice (una sala completa)? | [D-078](../07-audit/decision-log.md#d-078), C-08, C-10 | Sí: la sala del "Unbreakable Floor" con Naranjoso de invitado | ✅ Resuelta → [D-081](../07-audit/decision-log.md#d-081) (→ Q-67) |
<a id="q-67"></a>
| Q-67 | ¿Qué 2 pantallas forman la vertical slice? | C-21, [D-081](../07-audit/decision-log.md#d-081) | Final de World 0 + primera sala de World 1 (ver [mvp-and-vertical-slice](../06-production/mvp-and-vertical-slice.md)) | ✅ Resuelta → [D-082](../07-audit/decision-log.md#d-082) |
<a id="q-68"></a>
| Q-68 | ¿Estado propio `Overloaded` cuando el código excede el presupuesto (loop infinito, demasiadas operaciones)? | [D-084](../07-audit/decision-log.md#d-084), R-14 | Sí: es frecuente, se arregla distinto que un `RuntimeError`, y encaja con el "sobrecalentamiento" diegético y el Loop Worm | ✅ Resuelta → [D-085](../07-audit/decision-log.md#d-085) |

## Ronda 4 — Exploits y sistemas pendientes

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
<a id="q-69"></a>
| Q-69 | ¿El código puede tocar los **objetivos de una quest** o **al propio jugador**? | R-02, R-03 | No: objetivos y jugador son `Protected` (solo lectura). El jugador se mejora con objetos y progreso, nunca con `setProperty` | ✅ Resuelta → [D-086](../07-audit/decision-log.md#d-086) |
<a id="q-70"></a>
| Q-70 | ¿Qué límite tienen las **reacciones en cadena** (fuego, explosiones, inundaciones)? | R-08 | Se detienen en los bordes de la sala, pierden fuerza con la distancia y tienen tope de entidades afectadas por segundo | ✅ Resuelta → [D-087](../07-audit/decision-log.md#d-087) |
<a id="q-71"></a>
| Q-71 | ¿Clonar un elemento (HTML) **duplica lo que tiene adentro**? | R-05, R-21 | Copia estructura y estilo, nunca recursos ni contenido de cofres; clonar cuesta Energy según el tamaño | ✅ Resuelta → [D-088](../07-audit/decision-log.md#d-088) |
<a id="q-72"></a>
| Q-72 | ¿Qué pasa con la simulación en salas donde **no está el jugador**? | C-11, R-13 | Solo simula la sala actual (y bordes de las vecinas); al salir, la sala se **congela** tal cual y sigue al volver | ✅ Resuelta → [D-089](../07-audit/decision-log.md#d-089) |
<a id="q-73"></a>
| Q-73 | ¿Todo se puede **inspeccionar** aunque no se pueda modificar? | C-03 | Sí: inspeccionar siempre ([D-005](decision-log.md#d-005)); modificar depende de permisos. Lo que requiere una herramienta futura se ve como `???` | ✅ Resuelta → [D-090](../07-audit/decision-log.md#d-090) |
<a id="q-74"></a>
| Q-74 | ¿El jugador tiene **habilidades de movimiento** (dash, doble salto)? ¿Se pagan con Energy? | R-29 | Habilidades permanentes ganadas por progreso (no por Energy); las salas generadas se validan con el set de habilidades que el jugador tiene en ese punto | ✅ Resuelta → [D-091](../07-audit/decision-log.md#d-091) |
<a id="q-75"></a>
| Q-75 | ¿Hay **modo asistido** para el plataformeo y otras opciones de accesibilidad? | G-17, R-41 | Sí: dificultad de plataformas separada de la de programación (tiempo más lento, más vida), paleta para daltonismo, tamaño de fuente del editor, desactivar flashes | ✅ Resuelta → [D-092](../07-audit/decision-log.md#d-092) |
<a id="q-76"></a>
| Q-76 | En la primera sala de World 1 (vertical slice) el jugador solo sabe HTML: ¿la pared se resuelve solo con HTML, materiales y física? | C-10 | Sí: CSS y JS llegan en mundos siguientes; *Unbreakable Floor* pasa a ser una quest de World 3, cuando ya se sabe todo | ✅ Resuelta → [D-093](../07-audit/decision-log.md#d-093) |
<a id="q-77"></a>
| Q-77 | ¿Los ganchos de retorno (elementos dormidos, puertas del Modelo, secretos) son nodos fijos que aparecen en todas las generaciones? | R-49, [D-094](../07-audit/decision-log.md#d-094) | Sí: varía el camino, no su existencia | ✅ Resuelta → [D-095](../07-audit/decision-log.md#d-095) |
<a id="q-78"></a>
| Q-78 | ¿Estado del mundo en CSS con `prefers-color-scheme` para la noche y **clases en la raíz** para lo demás? | C-22 | Sí: todo CSS real | ✅ Resuelta → [D-097](../07-audit/decision-log.md#d-097) |
<a id="q-79"></a>
| Q-79 | ¿`world.spawn` usa material de un contenedor (y sin contenedor, Energy alta con tope)? | R-50 | Sí | ✅ Resuelta → [D-098](../07-audit/decision-log.md#d-098) |
<a id="q-80"></a>
| Q-80 | ¿Los elementos HTML que crea el jugador heredan la solidez de su contenedor (no son plataformas por sí solos)? | R-51 | Sí, con tope de 40 nodos por sala | ✅ Resuelta → [D-100](../07-audit/decision-log.md#d-100) |
<a id="q-81"></a>
| Q-81 | ¿Qué features extra de CSS real entran y en qué mundo? | [D-097](../07-audit/decision-log.md#d-097) | Las de [editor-grammar](../05-technical/editor-grammar.md#más-css-real-integrable-al-mundo-d-101) | ✅ Resuelta → [D-101](../07-audit/decision-log.md#d-101) |
<a id="q-82"></a>
| Q-82 | ¿Crear HTML puramente informativo (texto, etiquetas, enlaces, botones que completan un mecanismo) también cuesta? | [D-099](../07-audit/decision-log.md#d-099) | No: solo cuesta lo que existe físicamente (sólido o de material). Cobrar el HTML básico castigaría aprender | ✅ Resuelta → [D-102](../07-audit/decision-log.md#d-102) |
<a id="q-83"></a>
| Q-83 | ¿Regla de conservación: descomponer devuelve como máximo los materiales usados, nunca Energy ni Tokens? | R-52 | Sí | ✅ Resuelta → [D-103](../07-audit/decision-log.md#d-103) |
<a id="q-84"></a>
| Q-84 | ¿Cómo recupera Energy un jugador sin Energy para construir lo obligatorio? A: el santuario recarga hasta la base · B: nodos de recarga lenta en algunas salas · C: el validador garantiza costo ≤ base y camino de vuelta al santuario | R-53 | A + C, con B ocasional | ✅ Resuelta → [D-104](../07-audit/decision-log.md#d-104) |

## Vertical slice

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
<a id="q-85"></a>
| Q-85 | ¿Te sirven los controles propuestos (teclado + mouse y joystick)? | G-02 | Los de [vertical-slice-spec](../06-production/vertical-slice-spec.md#controles) | ✅ Resuelta → [D-128](../07-audit/decision-log.md#d-128) |
<a id="q-86"></a>
| Q-86 | ¿Te gusta el tono y las líneas de NAVI? | — | Ajustar a tu gusto; son borrador | ✅ Resuelta → [D-128](../07-audit/decision-log.md#d-128) |
<a id="q-87"></a>
| Q-87 | ¿Qué estilo de arte y resolución usa la slice? | Q-16, art-direction | Pixel art con la paleta de [art-direction](../00-overview/art-direction.md); resolución base a definir en el spike S1 | ✅ Resuelta → [D-135](../07-audit/decision-log.md#d-135) (resolución de simulación sigue en Q-16) |
<a id="q-88"></a>
| Q-88 | ¿La amnesia de NAVI es solo de identidad e historia (sigue sabiendo programar)? | C-23 | Sí | ✅ Resuelta → [D-108](../07-audit/decision-log.md#d-108) |

## Equipo

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
<a id="q-89"></a>
| Q-89 | ¿Quién toma cada frente (A Mundo / B Código) y quién tiene la última palabra en diseño? | team-plan | Según la experiencia de cada uno; Horacio decide diseño (viene respondiendo las rondas) | ✅ Resuelta → [D-105](../07-audit/decision-log.md#d-105), [D-107](../07-audit/decision-log.md#d-107) |
<a id="q-90"></a>
| Q-90 | ¿Cuántas horas por semana puede cada uno? | team-plan | Define el calendario real | ✅ Resuelta → [D-105](../07-audit/decision-log.md#d-105) |
<a id="q-91"></a>
| Q-91 | ¿Alguno dibuja, o usamos packs de arte para la slice? | Q-87 | Packs o placeholders para la slice; arte propio después de validar | ✅ Resuelta → [D-105](../07-audit/decision-log.md#d-105) |
<a id="q-92"></a>
| Q-92 | ¿Armamos ya el repositorio git (y GitHub privado)? | team-plan | Sí, antes de empezar S0 | ✅ Resuelta → [D-106](../07-audit/decision-log.md#d-106) |
<a id="q-93"></a>
| Q-93 | ¿Reparto: Arturo frente A (Mundo) + dueño de personajes, lore y arte; Horacio frente B (Código) + última palabra en reglas y pedagogía? | Q-89 | Sí | ✅ Resuelta → [D-107](../07-audit/decision-log.md#d-107) |

## Cierre conceptual — 2026-12-17

| ID | Pregunta | Estado |
|---|---|---|
<a id="q-94"></a>
| Q-94 | ¿Qué tiene prioridad frente al temario? | ✅ Resuelta → [D-109](decision-log.md#d-109) |
<a id="q-95"></a>
| Q-95 | ¿Qué queda de una reparación al regenerar? | ✅ Resuelta → [D-110](decision-log.md#d-110) |
<a id="q-96"></a>
| Q-96 | ¿Qué puede construir el jugador en el hub? | ✅ Resuelta → [D-111](decision-log.md#d-111) |
<a id="q-97"></a>
| Q-97 | ¿Es posible resolver un encuentro sin destruir a la criatura? | ✅ Resuelta → [D-112](decision-log.md#d-112) |
<a id="q-98"></a>
| Q-98 | ¿Cómo volver sin repetir mundos enteros? | ✅ Resuelta → [D-113](decision-log.md#d-113) |
<a id="q-99"></a>
| Q-99 | ¿Cuánto debería costar un reintento? | ✅ Resuelta → [D-114](decision-log.md#d-114) |
<a id="q-100"></a>
| Q-100 | ¿Qué aprende NULL del jugador? | ✅ Resuelta → [D-115](decision-log.md#d-115) |
<a id="q-101"></a>
| Q-101 | ¿Pueden las pistas impedir un final? | ✅ Resuelta → [D-116](decision-log.md#d-116) |
<a id="q-102"></a>
| Q-102 | ¿Qué pasa si falla una ayuda paga? | ✅ Resuelta → [D-117](decision-log.md#d-117) |
<a id="q-103"></a>
| Q-103 | ¿Hace falta aprender toda la gramática? | ✅ Resuelta → [D-118](decision-log.md#d-118) |
<a id="q-104"></a>
| Q-104 | ¿Cómo se comprueba lo aprendido? | ✅ Resuelta → [D-119](decision-log.md#d-119) |
<a id="q-105"></a>
| Q-105 | ¿Cómo se muestra el efecto de la aventura? | ✅ Resuelta → [D-120](decision-log.md#d-120) |
<a id="q-106"></a>
| Q-106 | ¿Por qué respondió este programador? | ✅ Resuelta → [D-121](decision-log.md#d-121) |
<a id="q-107"></a>
| Q-107 | ¿Qué cambia con la última letra? | ✅ Resuelta → [D-122](decision-log.md#d-122) |
<a id="q-108"></a>
| Q-108 | ¿Se repite la prueba después del jefe? | ✅ Resuelta → [D-123](decision-log.md#d-123) |
<a id="q-109"></a>
| Q-109 | ¿Cuánto se espera para crear? | ✅ Resuelta → [D-124](decision-log.md#d-124) |
<a id="q-110"></a>
| Q-110 | ¿Cómo probar HTML sin imponerlo en la pared? | ✅ Resuelta → [D-125](decision-log.md#d-125) |
<a id="q-111"></a>
| Q-111 | ¿Cómo anticipar el regreso en dos pantallas? | ✅ Resuelta → [D-126](decision-log.md#d-126) |
<a id="q-112"></a>
| Q-112 | ¿Hay que garantizar seis partidas diferentes? | ✅ Resuelta → [D-127](decision-log.md#d-127) |
<a id="q-113"></a>
| Q-113 | ¿Qué se construye ahora? | ✅ Resuelta → [D-128](decision-log.md#d-128) |

## Aclaraciones del cierre

| ID | Pregunta | Estado |
|---|---|---|
<a id="q-114"></a>
| Q-114 | ¿Cuántas personas controlan al protagonista y qué motiva cada intervención? | ✅ Resuelta → [D-129](decision-log.md#d-129) |
<a id="q-115"></a>
| Q-115 | ¿Puede una intervención válida acabar en muerte? | ✅ Resuelta → [D-130](decision-log.md#d-130) |
<a id="q-116"></a>
| Q-116 | ¿Cuándo empezó el temor humano a las IA? | ✅ Resuelta → [D-131](decision-log.md#d-131) |
<a id="q-117"></a>
| Q-117 | ¿Naranjoso ya era hostil antes de corromperse? | ✅ Resuelta → [D-132](decision-log.md#d-132) |
<a id="q-121"></a>
| Q-121 | ¿`Tab` también cierra el Hacker Mode, o solo `Esc` como dice la [spec de controles](../06-production/vertical-slice-spec.md#controles)? El código de S0 acepta ambas como propuesta. | ✅ Resuelta → [D-134](decision-log.md#d-134) |
<a id="q-122"></a>
| Q-122 | Si el jugador escribe `<button>` sin cerrarlo, ¿el juego lo rechaza como `SyntaxError` o lo autocierra como hace un navegador (`<button></button>`)? Hoy el parser del editor lo rechaza ([D-138](../07-audit/decision-log.md#d-138)); `<button></button>` sí crea un botón inerte sin `id`. Tensión: fidelidad al HTML real ([D-009](../07-audit/decision-log.md#d-009)) frente a no frustrar al principiante; el reparo automático podría ocultar el concepto de etiqueta de cierre. | Resuelta: [D-143](decision-log.md#d-143) |
| Q-123 | <a id="q-123"></a>¿Hace falta un tope de elementos creados por sala o por jugador? **Por ahora sin tope** (decisión de Horacio, 2026-12-18, firme: [D-145](decision-log.md#d-145)). Hoy no hay ([D-139](decision-log.md#d-139)): los botones cuestan Energy (base 10, sin recarga en el prototipo) pero los `div` sin material son gratis y pueden acumularse sin límite. Tensiones: rendimiento de la sala, apilado infinito, ensuciar la sala sin poder borrar, y [R-53](game-breaking-risks.md#r-53) (una sala que exige construir debe poder terminarse). Revisar contra [game-breaking-risks](game-breaking-risks.md) antes de decidir. | Resuelta por ahora: [D-145](decision-log.md#d-145) |
| Q-124 | <a id="q-124"></a>¿Se pueden recoger, desarmar o borrar los elementos creados que no tienen material (el botón y el `div` sin material)? [D-098/D-103](decision-log.md) solo cubren lo construido con material (se desarma y recupera como máximo el material usado, nunca Energy) y los verbos de agarrar/soltar son del frente de Arturo ([D-015](decision-log.md#d-015)). Hoy lo creado se queda para siempre ([D-139](decision-log.md#d-139)). Tensiones: sin borrar, la sala se ensucia (ver Q-123); ¿se devuelve la Energy del botón? (R de exploit: crear y borrar en bucle). **Se decide con Arturo** (Horacio, 2026-12-18): se espera a su frente de agarrar y soltar antes de definirlo. | Abierta |
| Q-125 | <a id="q-125"></a>La especificación de controles pone "Restaurar backup: mantener `R` (dentro de Hacker Mode)", pero con la línea de código abierta `R` es una letra que se escribe ([D-138](decision-log.md#d-138)). ¿Qué tecla restaura el backup sin chocar con el texto (por ejemplo `Ctrl+R`, `Ctrl+Z`, o `R` solo con la línea vacía)? Detectado en la revisión de [D-142](../07-audit/decision-log.md#d-142); hay que resolverlo antes de implementar el backup. **PROPUESTA de Horacio:** un comando escrito en la línea, `/restore`, en vez de una tecla; no choca con el HTML porque una línea que empieza con `/` no es HTML. A definir: si `/restore` pide el mismo "mantener" de [D-016](../07-audit/decision-log.md#d-016) o basta escribirlo, qué costo tiene, y qué otros comandos admite la línea. | Abierta |
| Q-126 | <a id="q-126"></a>¿Cuánto cuesta derramar un material con `<div data-material="water">` o `"sand"`, y de dónde sale? Hoy cuesta **3 de Energy** por `div` de 48×48 px, provisional ([D-147](decision-log.md#d-147)). [D-103](decision-log.md#d-103) dice que el material no se crea de la nada y que se recupera como máximo lo usado, así que a futuro debería salir de un inventario recolectado; con Energy sola, la Energy sin recarga del prototipo es el único tope. Tensiones: agua o arena infinita ([R-53](game-breaking-risks.md#r-53)), inundar la sala, el tamaño del `div` (hoy fijo en 48×48, ¿`width`/`height` con CSS?), y qué pasa con `wood` y `stone`, que esperan la definición de `Material` de Arturo. | Abierta |
| Q-127 | <a id="q-127"></a>¿La vida del jugador se guarda en medios corazones (6 al empezar, mostrados como 3 corazones) o en corazones enteros? Afecta al daño continuo del fuego y al mordisco de Naranjoso (1 corazón). Propuesta: medios por dentro, enteros a la vista. Ver [health-plan](../06-production/health-plan.md). ✅ Resuelta → [D-150](../07-audit/decision-log.md#d-150) |
| Q-128 | <a id="q-128"></a>¿Cuánto dura el período sin recibir daño tras un golpe, y aplica al fuego? Propuesta: ~1 s, el fuego también lo respeta. ✅ Resuelta → [D-148](../07-audit/decision-log.md#d-148) |
| Q-129 | <a id="q-129"></a>¿La muerte se muestra con un fundido breve o es un corte? Propuesta: fundido; la animación de muerte llega con el arte. ✅ Resuelta → [D-149](../07-audit/decision-log.md#d-149) |
| Q-130 | <a id="q-130"></a>¿Los materiales de la sala (arena, agua, fuego, humo) se reinician al morir? Propuesta: sí, la sala vuelve a su estado inicial como en la plantilla de W0. ✅ Resuelta → [D-151](../07-audit/decision-log.md#d-151) |
| Q-131 | <a id="q-131"></a>¿Morir atrapado (por ejemplo, rodeado de arena sin poder moverse) cuenta como muerte? Propuesta: no hasta tener barra de aire ([I-18](ideas.md#i-18)). ✅ Resuelta → [D-152](../07-audit/decision-log.md#d-152) |
| Q-132 | <a id="q-132"></a>¿Cuánto daño hace la mordida del Mímico, que no se ve venir? Propuesta: más que la de Naranjoso, pero sin matar de golpe desde vida llena. Ver [health-plan](../06-production/health-plan.md). Aplicada provisoriamente en H4: 3 cuartos (la de Naranjoso, 2). | Abierta |
| Q-133 | <a id="q-133"></a>Un elemento creado en el editor (un botón) puede quedar **enterrado** en la arena, porque [`element_position`](../../crates/codex_hack/src/editor.rs) calcula dónde apoyarlo con los `Collider` y los elementos ya creados, sin mirar la grilla de la simulación. ¿Cómo sabe el editor dónde está la superficie del material? `codex_hack` no depende de `codex_world`, así que haría falta un contrato nuevo en `codex_core`, por ejemplo una consulta «altura de la superficie en esta columna» o un mensaje de pedido y respuesta, que implementa el frente de Arturo. A definir con él: si el elemento se apoya sobre la arena (y queda inclinado según la pendiente) o se desliza hasta estabilizarse (gravedad contra fricción; ver [I-22](ideas.md#i-22)), y qué pasa con el agua (¿flota?) y con un `div` sin cuerpo. Observado por Horacio el 2026-12-18. | ✅ Resuelta → [D-157](decision-log.md#d-157) |
| Q-134 | <a id="q-134"></a>Al morir o descansar en el santuario, ¿el panel de luz que el jugador ya reveló con `/scan` y `E` vuelve a quedar oculto? [D-151](decision-log.md#d-151) dice que al morir la sala vuelve a su estado inicial, materiales incluidos; [D-153](decision-log.md#d-153) dice que lo revelado queda revelado. Opciones: **(a)** vuelve a ocultarse y el jugador repite `/scan` y `E`, coherente con el reinicio pero castiga morir (V-10 mide si morir inhibe explorar); **(b)** se conserva revelado, fiel a «lo descubierto queda descubierto» pero contradice el estado inicial de la sala; **(c)** la sala se reinicia y el panel vuelve a ocultarse pero queda marcado como ya conocido (por ejemplo, sin necesitar el `/scan` y revelable con `E`). Se cruza con [D-126](decision-log.md#d-126), donde la marca local de `SIGN_01` sí se conserva tras backup o muerte, y con la regla del [health-plan](../06-production/health-plan.md) de no perder progreso confirmado al reiniciar la sala. Para hablar con Arturo, dueño del reinicio de la sala. Hasta decidirlo, el panel no vuelve a ocultarse. | Abierta |
| Q-135 | <a id="q-135"></a>¿Cuánto cura un santuario y cuántas veces? Hoy (H5, [health-plan](../06-production/health-plan.md)) cura **un corazón, una sola vez**, hasta que se muera y la sala se rehaga; la Energy vuelve a su base siempre. Alternativas: curar la vida entera; curar un corazón cada vez pero con un costo (por ejemplo, Energy); curar según el tramo recorrido. Pesa contra "curación escasa y descubrible" ([game-breaking-risks](game-breaking-risks.md): que descansar no trivialice los combates) y contra el santuario como paso obligatorio de [runs-and-death](../03-systems/runs-and-death.md). | Abierta |
| Q-136 | <a id="q-136"></a>Al estar enterrado en arena, ¿cavar mueve los granos o el cuerpo los atraviesa? **A:** fantasma, el cuerpo pasa sin mover nada (barato; se ve al jugador "dentro" de la arena). **B:** los granos se apartan al cavar (más físico y fiel a [D-004](decision-log.md#d-004); cuesta simulación y hay que conservar la arena). Propuesta: empezar con A y medir. Ver [body-material-interaction](../03-systems/body-material-interaction.md). ✅ Resuelta → [D-156](../07-audit/decision-log.md#d-156) |
| Q-137 | <a id="q-137"></a>¿Los objetos creados (botones, `div`) tienen gravedad y soporte? Si el material de abajo desaparece, ¿caen? Sobre agua, ¿flotan o se hunden (por material o `hardness`)? Propuesta: sin gravedad al principio; se quedan donde se colocaron, y la madera flota. Ver [body-material-interaction](../03-systems/body-material-interaction.md). ✅ Resuelta → [D-156](../07-audit/decision-log.md#d-156) |
| Q-138 | <a id="q-138"></a>¿El jugador puede **pararse** sobre un botón o un `div` creado? Hoy no (hay un test que lo exige: `the_player_does_not_stand_on_created_elements`). Darles `Collider` y `Solid` para que la arena los respete los haría pisables y empujaría al jugador. Opciones: **(a)** sólidos solo para la grilla, no para el jugador; **(b)** pisables también. Es del frente de Horacio y de Arturo. ✅ Resuelta → [D-156](../07-audit/decision-log.md#d-156) |
| Q-139 | <a id="q-139"></a>¿Cómo sabe `codex_hack` dónde está la superficie del material para apoyar un elemento? Contrato nuevo en `codex_core` (una consulta de altura por columna, un mensaje de pedido y respuesta, o un recurso con el mapa de alturas) que implementa `codex_world`. Reemplaza y amplía la pregunta de [Q-133](#q-133). **Cambia con [D-156](decision-log.md#d-156):** si los objetos tienen gravedad y soporte, la altura donde se coloca ya no hace falta calcularla. Opciones: **(A)** el editor crea el elemento delante del jugador y la física del mundo lo asienta (sin contrato nuevo de superficie, solo los componentes de cuerpo en `codex_core`); **(B)** consulta de superficie por columna en `codex_core`, para colocarlo ya apoyado o mostrar una vista previa; **(C)** mensaje de pedido y respuesta; **(D)** el jugador elige el lugar con el mouse (un tema de interfaz aparte, combinable con A); **(E)** un vínculo de apoyo: cada objeto guarda sobre qué descansa y cae si eso desaparece (es la parte de soporte de Q-137). Recomendación: A más E. ✅ Resuelta → [D-157](../07-audit/decision-log.md#d-157) |

## Propuestas para la revisión en papel

| ID | Pregunta y límites | Estado |
|---|---|---|
| Q-118 | <a id="q-118"></a>¿conviene comparar Normal y Hardcore variando solo cuánto camino se repite tras morir? Sigue vigente una sola regla de muerte (RP-1/4/7/8). No cambiar el backup ni implementar modos en la slice. | Abierta |
| Q-119 | <a id="q-119"></a>¿qué información recibe NULL al matar, reparar o evadir, cuándo se consolida y qué repercusión tendría en el epílogo? Separar adaptación táctica, pactos y corrupción; mantener los límites de [D-071](../07-audit/decision-log.md#d-071) y [D-115](../07-audit/decision-log.md#d-115). | Abierta |
| Q-120 | <a id="q-120"></a>¿Naranjoso guiaba a quienes se perdían o transportaba datos? ¿Qué destinos admite un encuentro posterior y qué huella conserva una reparación entre visitas? La viñeta es opcional; la patada de la slice sigue sin matarlo. | Abierta |

## Auditoría del timeline — 2026-12-19

Salen de las contradicciones [C-24 a C-50](contradictions.md#auditoría-del-timeline-de-la-slice--2026-12-19). Las contradicciones solo documentales no tienen pregunta: se corrigen actualizando el texto.

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
| Q-140 | <a id="q-140"></a>¿Cuál es el flujo de ramas vigente y cuándo se actualiza `main`? `CLAUDE.md` dice `dev` para todo y `main` para versiones estables; el team-plan dice `main` para todo y nada de `develop`. `main` sigue en S0 desde v0.1.0. | C-25, C-26 | Vale el de `CLAUDE.md`. `main` se actualiza desde `dev` al cerrar cada fase del team-plan (la próxima: fin de la fase 2), con su tag. Corregir el team-plan. | ✅ Resuelta → [D-160](decision-log.md#d-160) |
| Q-141 | <a id="q-141"></a>¿Qué esquema de fases manda: los pasos del roadmap (S0, S1, S3, Integración, Playtest) o las fases 0–4 del team-plan? ¿Y en qué fase entra cada sistema (la spec pone santuario, enemigos, Energy, inventario y NAVI en S0)? | C-27, C-28 | Las fases del team-plan; el roadmap las mapea (Integración = fases 2 y 3) y la columna de la spec pasa a «Fase». Reestimar la duración desde la fase 2. | ✅ Resuelta → [D-159](decision-log.md#d-159) |
| Q-142 | <a id="q-142"></a>¿Se hizo la prueba conjunta de S0 en las dos máquinas? Si no, ¿se hace ahora junto con repetir la medición de S1 en el equipo de Horacio ([D-136](decision-log.md#d-136)) y la de los cuerpos (B1), y se da S0 por cerrado? | C-33 | Hacer una sesión conjunta corta con la versión actual: pausa y foco del Hacker Mode, FPS en release y en debug ([K-03](../06-production/known-issues.md#k-03)), y registrar el resultado en el roadmap. | ✅ Resuelta (documental): la prueba se hizo; la medición en el equipo de Horacio queda como pendiente en el [plan de S1](../06-production/s1-simulation-plan.md#rendimiento) |
| Q-143 | <a id="q-143"></a>¿Cuánto quita la mordida de Naranjoso: un corazón (spec, *The Way Home*) o medio (código, propuesta del health-plan «nada mata de un golpe desde la vida llena»)? | C-36 | Medio corazón, como está; actualizar la spec y la misión. Es regla de juego: decide Horacio con Arturo ([D-107](decision-log.md#d-107)). | ✅ Resuelta → [D-161](decision-log.md#d-161) |
| Q-144 | <a id="q-144"></a>¿`/scan` es el «escaneo de área» que la spec cobra 1 de Energy (E3), o es otra cosa? Si es el mismo, ¿cuesta o es gratis como dice [D-153](decision-log.md#d-153)? | C-45 | Gratis en la slice: el Scanner es la herramienta de V-2 y cobrarlo desalienta inspeccionar. Quitar «escaneo de área 1» del recorte técnico o reservarlo para un escaneo ampliado futuro. | Abierta |
| Q-145 | <a id="q-145"></a>¿El andamio hace que un `div` sin material cueste Energy (spec) o sigue gratis como en todas partes ([D-139](decision-log.md#d-139))? | C-48 | Gratis, como en [D-139](../07-audit/decision-log.md#d-139): lo que cambia dentro del andamio es la solidez, no el costo. Corregir la spec. | ✅ Resuelta → [D-165](decision-log.md#d-165) |
| Q-146 | <a id="q-146"></a>¿Quién hace el arte, los mapas de las dos pantallas, el sonido básico y los textos de NAVI? [D-107](../07-audit/decision-log.md#d-107) hace a Arturo dueño del arte; el team-plan los lista como «sin dueño fijo». | C-50 | Arte y mapas: Arturo, con Horacio revisando la legibilidad de lo jugable. Textos de NAVI: Horacio escribe (pedagogía) y Arturo revisa el tono (personajes). Sonido: elegir uno al empezar la fase 3. | Abierta |

## Auditoría completa de docs — 2026-12-19

Salen de la revisión completa de `docs/` ([C-51 a C-54](contradictions.md#auditoría-completa-de-docs--2026-12-19)).

| ID | Pregunta | Resuelve | Recomendación | Estado |
|---|---|---|---|---|
| Q-147 | <a id="q-147"></a>¿Cuánta es la Energy base? Ningún documento le da número; el código usa 10 (`codex_hack/src/editor.rs`), y el validador de [D-104](decision-log.md#d-104) y las rutas de la pared dependen de ese valor. | Hueco | Fijar 10 para la slice como `PROPUESTA` en la spec y ajustarlo en el playtest. | ✅ Resuelta → [D-164](decision-log.md#d-164) |
| Q-148 | <a id="q-148"></a>¿Qué documentos pueden guardar historia? Hoy la historia vive en el `CHANGELOG`, el decision log, la auditoría y git; quedan dudas con [known-issues](../06-production/known-issues.md) (quién y cuándo se vio cada K-xx), `docs/superpowers/` (planes y diseños con fecha) y las filas tachadas de [endings](../01-narrative/endings.md) y [resources](../03-systems/resources.md). | Criterio | known-issues y `superpowers/` son registros, como el `CHANGELOG`: pueden tener fechas y autores. Las filas tachadas se borran y lo descartado queda solo en el decision log. | ✅ Resuelta → [D-162](decision-log.md#d-162) |
