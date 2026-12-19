# Huecos (sistemas no definidos)

> Cosas que el juego necesita y que las fuentes no mencionan o solo nombran.

<a id="g-01"></a>
## G-01 ✅ Resuelto → [D-010](../07-audit/decision-log.md#d-010) — 🔴 Modelo "mundo como documento"

¿Cómo se mapean las entidades a un árbol tipo DOM? ¿Cada entidad tiene `tagName`, `class`, padre/hijos? ¿Qué selecciona `.platform` o `#STONE_WALL_042` en CSS? ¿Qué es `document` en el JS del jugador? ¿Hay un documento por sala? Es la pieza que une HTML, CSS y JS con el mundo. → [Q-04](open-questions.md#q-04)

<a id="g-02"></a>
## G-02 ✅ Resuelto para la slice → [D-014](../07-audit/decision-log.md#d-014), [D-128](../07-audit/decision-log.md#d-128) — 🔴 Plataforma, input y controles

Teclado+mouse, gamepad, táctil. Escribir código requiere teclado; un plataformero suele jugarse con gamepad. → [Q-01](open-questions.md#q-01)

<a id="g-03"></a>
## G-03 ✅ Resuelto → [D-007](../07-audit/decision-log.md#d-007) — 🔴 El tiempo mientras se edita

¿Se pausa el mundo al abrir el editor / Hacker Mode? ¿Cámara lenta? ¿Tiempo real (presión)? Define si existen puzzles de timing con código y cómo son los jefes. → [Q-05](open-questions.md#q-05)

<a id="g-04"></a>
## G-04 ✅ Resuelto en lo básico → [D-015](../07-audit/decision-log.md#d-015), [D-023](../07-audit/decision-log.md#d-023), [D-043](../07-audit/decision-log.md#d-043) — 🔴 Salud, daño, muerte, checkpoints, combate

No existe nada. Necesario para jefes, peligros materiales (fuego, ácido, electricidad) y enemigos. → [Q-10](open-questions.md#q-10)

<a id="g-05"></a>
## G-05 🟡 Parcial → [D-026](../07-audit/decision-log.md#d-026), [D-075](../07-audit/decision-log.md#d-075) — 🟠 Guardado y persistencia

¿Se guardan las modificaciones del mundo? ¿El código del jugador persiste por sala? ¿Qué pasa con scripts activos al guardar/cargar? → [Q-22](open-questions.md#q-22)

<a id="g-06"></a>
## G-06 🟡 Borrador → [editor-grammar](../05-technical/editor-grammar.md) — 🔴 Gramática exacta del editor

Qué subconjunto de HTML/CSS/JS existe por mundo. Declarado como pendiente en [00 §17]. → [Q-02](open-questions.md#q-02)

<a id="g-07"></a>
## G-07 🟡 Borrador → [world-api](../05-technical/world-api.md) — 🔴 World API concreta

Solo existen `getObject` y `setProperty`. Faltan eventos, lectura, acciones, permisos y alcance. Ver [world-api](../05-technical/world-api.md). → [Q-08](open-questions.md#q-08)

<a id="g-08"></a>
## G-08 🟡 Borrador → [materials-matrix](../03-systems/materials-matrix.md) — 🟠 Matriz de interacciones y unidades

Matriz material×material y material×capacidad completa; unidades y rangos (temperatura, `hardness`, conductividad, intensidad); umbrales (¿a qué temperatura arde la madera?).

<a id="g-09"></a>
## G-09 🟡 Parcial → [D-039](../07-audit/decision-log.md#d-039), [D-044](../07-audit/decision-log.md#d-044) (faltan números) — 🟠 Números de la economía de Tokens

Ingresos por quest/exploración, costos por acción, cap, ritmo esperado. → [Q-17](open-questions.md#q-17)

<a id="g-10"></a>
## G-10 ✅ Resuelto → [D-006](../07-audit/decision-log.md#d-006) — 🔴 Implementación de NAVI

LLM real, autorada o híbrida. Impacta costo, offline, balance, contenido. → [Q-03](open-questions.md#q-03)

<a id="g-11"></a>
## G-11 ✅ Resuelto → [D-040](../07-audit/decision-log.md#d-040), [D-042](../07-audit/decision-log.md#d-042) — 🟠 Mecánica de las ofertas de NULL

Cuándo aparecen, qué resuelven, cuál es el costo oculto en términos de sistemas, efecto narrativo. → [Q-18](open-questions.md#q-18)

<a id="g-12"></a>
## G-12 ✅ Resuelto → [D-074](../07-audit/decision-log.md#d-074), [D-076](../07-audit/decision-log.md#d-076) — 🟡 Root Access

Qué desbloquea, riesgos, cuándo se obtiene. → [Q-23](open-questions.md#q-23)

<a id="g-13"></a>
## G-13 ✅ Resuelto → [D-083](decision-log.md#d-083) — 🟠 Modelo de mastery

Qué se mide (intentos, uso de NAVI, tiempo, transferencia), dónde se guarda, qué efecto tiene (¿desbloquea algo? ¿solo informa?). → [Q-26](open-questions.md#q-26)

<a id="g-14"></a>
## G-14 🟡 Parcial → [D-013](../07-audit/decision-log.md#d-013), [D-014](../07-audit/decision-log.md#d-014), [D-031](../07-audit/decision-log.md#d-031), [D-039](../07-audit/decision-log.md#d-039), [D-060](../07-audit/decision-log.md#d-060) (falta precio/monetización del juego) — 🔴 Datos de producto

Público objetivo (edad, conocimientos previos), idioma(s) del juego, duración, plataforma, motor, monetización. → [Q-01](open-questions.md#q-01), [Q-21](open-questions.md#q-21)

<a id="g-15"></a>
## G-15 ✅ Resuelto → [D-046](../07-audit/decision-log.md#d-046), [D-047](../07-audit/decision-log.md#d-047), [D-051](../07-audit/decision-log.md#d-051) — 🟠 Protagonista y trama

Identidad del jugador, causa de la fragmentación, final(es). → [Q-20](open-questions.md#q-20)

<a id="g-16"></a>
## G-16 ✅ Resuelto → [D-015](../07-audit/decision-log.md#d-015), [D-020](../07-audit/decision-log.md#d-020) — 🔴 Verbos físicos del jugador e inventario

Además de caminar/saltar/inspeccionar: ¿puede agarrar, empujar, cargar líquidos, romper, lanzar? ¿Tiene inventario? (La quest *Inventory* y la ruta de ácido lo presuponen.) → [Q-10](open-questions.md#q-10)

<a id="g-17"></a>
## G-17 ✅ Resuelto en lo básico → [D-092](../07-audit/decision-log.md#d-092) — 🟡 Accesibilidad

Lectura de código (fuentes, contraste), daltonismo (el feedback usa colores menta/violeta/magenta), velocidad de lectura, dificultad de plataformeo separada de la dificultad de programación.

<a id="g-18"></a>
## G-18 🟡 Detección automática de Discoveries

Cómo sabe el juego que una interacción emergente no prevista merece registrarse en The Codex. Propuesta en [codex](../02-pedagogy/codex.md#pendiente).

<a id="g-19"></a>
## G-19 🟠 Historial causal

Se pide "registrar causas y eventos" [03 §11] e "historial de eventos" [03 §12], pero no hay formato, alcance ni UI.

<a id="g-20"></a>
## G-20 🟡 Parcial → [D-057](../07-audit/decision-log.md#d-057), [D-059](../07-audit/decision-log.md#d-059), [D-063](../07-audit/decision-log.md#d-063) (faltan NPCs) — 🟡 Habitantes del mundo

Criaturas, enemigos, NPCs. Mencionados ("criaturas" [00 §1], "enemigos" [04 §4]) pero no diseñados.
