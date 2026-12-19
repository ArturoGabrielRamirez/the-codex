# El Codex mínimo: diseño

> Estado: aprobado como [D-155](../../07-audit/decision-log.md#d-155); ejecutado · Frente B, Horacio · Parte del [Codex completo](../../02-pedagogy/codex.md) (`PROPUESTA`) y del punto 3 de los pendientes del panel de luz

## Intención

El Codex es la **memoria de aprendizaje** del jugador: un lugar al que vuelve cuando necesita recordar qué es algo o revisar lo que descubrió ([codex.md](../../02-pedagogy/codex.md)). La slice necesita su primera versión por tres motivos: registrar la **primera creación** al encender la luz ([vertical-slice-spec](../../06-production/vertical-slice-spec.md#la-primera-creación-d-114-d-125)), guardar la marca de `SIGN_01` ([D-126](../../07-audit/decision-log.md#d-126)) y darle al jugador **datos reales de HTML** (qué es un elemento, un atributo, un `id`, un `button`) justo cuando los encuentra. Se arma con la forma del Codex completo para que crecer no obligue a rehacerlo.

## Objetivos

- Un **menú** que se abre con `C`, gratis, y pausa el mundo.
- **Dos clases de entrada** (decidido con Horacio): **Concepto**, que enseña, y **Hallazgo**, que registra lo hecho.
- Contenido real de HTML, escrito como datos y no como código, con un campo **«En el juego»** que aclara en qué se diferencia el juego de la web ([D-004](../../07-audit/decision-log.md#d-004)).
- **Se desbloquea al encontrar el concepto.** Visible desde el inicio solo *Elemento y etiqueta* (decidido con Horacio: «muy mínimo, no spoilear»).
- **Aviso breve** de 2 s al desbloquear una entrada (decidido con Horacio).
- El registro **se conserva al morir y al reiniciar la sala** ([D-026](../../07-audit/decision-log.md#d-026), [D-151](../../07-audit/decision-log.md#d-151)).
- La estructura de datos admite `html`, `css`, `js` y `world`, aunque el contenido real de la slice sea solo HTML.

## No objetivos

- Las secciones Skills, Quests y References, la búsqueda, las Recetas y las notas propias.
- Contenido real de CSS y JS (solo una entrada de CSS bloqueada, ligada a `SIGN_01`).
- Entradas extra compradas con Tokens (T2) y cosméticos (T3).
- Guardado a disco: el prototipo no guarda nada todavía.
- Detección automática de descubrimientos no previstos ([G-18](../../07-audit/gaps.md#g-18)).
- El Codex como objeto del mundo (diegético): queda como pregunta abierta.

## Antiobjetivos

- Que el Codex spoilee: nada de lo que el jugador no encontró se ve, salvo marcadores `???` explícitos.
- Que enseñe algo falso en el juego: toda entrada con una regla propia del juego (`div` no sólido, `id` que escucha un panel) lo dice en «En el juego».
- Que el Hacker Mode o el jugador puedan modificarlo (regla ya firme: [hacker-mode](../../03-systems/hacker-mode.md)).
- Que abrirlo cueste algo ([resources](../../03-systems/resources.md): leer y abrir el Codex es gratis).
- Que un desbloqueo repetido duplique una entrada o repita el aviso.

## Restricciones

- Sin dependencias nuevas de terceros; documentos en español, identificadores en inglés.
- `codex_world` y `codex_hack` no dependen uno del otro; el Codex tampoco depende de `codex_world`.
- El contrato nuevo en `codex_core` solo **agrega** (no modifica nada existente) y se acuerda con Arturo.
- `C` está libre. Con la línea del Hacker Mode abierta todas las teclas escriben (spec, «Reglas» de controles): `C` ahí es una letra.

## Enfoques considerados

| Decisión | Alternativas | Elegida y por qué |
|---|---|---|
| Dónde vive | Módulo de `codex_hack` · crate nuevo · dentro de `codex_world` | **Crate nuevo `codex_book`**: tiene contenido, registro y pantalla propios, y no es parte del Hacker Mode. Depende de `codex_core` y `codex_hack` (necesita saber si el Hacker Mode está abierto); no toca `codex_world`. |
| Cómo se entera de un hallazgo | El Codex mira el mundo · cada sistema le avisa | **Cada sistema emite `Discovered`** (mensaje en `codex_core`), como `ControlPressed`/`ControlHandled`: el Codex no sabe de dónde vino. |
| Formato del contenido | Tabla en Rust · RON/JSON con `serde` · archivos de texto propios | **Archivos de texto propios**, embebidos con `include_str!`: se editan sin tocar Rust, no agregan dependencias y se revisan como documentos. |
| Entradas bloqueadas | Mostrarlas todas como `???` · ocultarlas | **Ocultas**, salvo las marcadas `teaser` (spoilear cuántas hay también es spoilear). |

## Diseño

**Contrato** (`codex_core`): mensaje `Discovered { id: Cow<'static, str> }`. El `id` coincide con el de una entrada del catálogo; uno desconocido se ignora.

**Catálogo** (`codex_book`): cada entrada es un archivo de texto en `crates/codex_book/content/` con cabecera `clave: valor` (`id`, `kind` = `concept`|`finding`, `lang` = `html`|`css`|`js`|`world`, `title`, `initial`, `teaser`) y secciones `## Qué es`, `## Sintaxis`, `## Ejemplo`, `## En el juego`, `## Errores frecuentes`, `## Relacionado`. Un Hallazgo usa solo `## Qué es`. El parser es propio y chico; una entrada mal formada es un error de arranque con el nombre del archivo, no un pánico a mitad de partida.

**Registro** (`codex_book`): recurso `Codex` con los `id` desbloqueados en orden y los aún no leídos. Se llena con `Discovered`, nunca se vacía (ni al morir ni al reiniciar la sala) y no tiene API para borrar. Desbloquear lo ya desbloqueado no hace nada.

**Menú** (`codex_book`): `C` lo abre con el Hacker Mode cerrado; `C` o `Esc` lo cierran. Abrirlo pone `Simulation::Paused` (y cerrarlo `Running`, solo al cambiar, como el Hacker Mode). Si el Hacker Mode se abre, el Codex se cierra. `↑`/`↓` eligen entrada. Dos columnas, estilo del panel del Hacker Mode:

```
┌ CODEX ──────────────────────────────────────┐
│ HTML                │ elemento y etiqueta   │
│ > elemento y etiqueta│ Un elemento es una    │
│   atributo           │ pieza de la página... │
│ CSS                  │ En el juego: ...      │
│   ???                │ Ejemplo: <div></div>  │
│ HALLAZGOS            │                       │
│   Primera creación   │        [C/Esc] Cerrar │
└─────────────────────────────────────────────┘
```

**Aviso**: al desbloquear una entrada, una línea abajo, `Codex: nueva entrada [C]`, dura 2 s (tiempo real), no pausa ni interrumpe, varias seguidas se funden en una y no aparece con el Codex abierto. Las no leídas llevan una marca en la lista.

**Quién emite `Discovered`:**

| Momento | `id` | Emite |
|---|---|---|
| Visible desde el inicio | `html.element` | (inicial, no emite) |
| Primera vez que se ve la fila `html:` con el modo abierto | `html.attribute` | `codex_hack` (`panel.rs`) |
| Primera vez que se ve la fila `escucha:` | `html.id` | `codex_hack` (`panel.rs`) |
| Crear un `button` | `html.button` | `codex_hack` (`editor.rs`) |
| Crear un `div` (con o sin material) | `html.div` | `codex_hack` (`editor.rs`) |
| Usar `data-material` | `html.data-attribute` | `codex_hack` (`editor.rs`) |
| Encender la luz | `finding.first-creation` | `codex_world` |
| Inspeccionar `SIGN_01` | `finding.sign-01` y `css.unknown-property` (`teaser`) | quien implemente `SIGN_01` (el Codex ya tiene las entradas) |

**Contenido inicial:** `html.element`, `html.attribute`, `html.id`, `html.button`, `html.div`, `html.data-attribute`, `finding.first-creation`, `finding.sign-01` y `css.unknown-property`. Los textos los escribe Claude como **borrador** (con palabras propias, no copiados de ninguna documentación) y los revisa Horacio antes de integrar, porque la exactitud y la pedagogía son suyas.

## Llamadas mías, a revisar

- **Crate `codex_book`**, formato de archivos de texto y nombres de los `id` (`html.element`, `finding.first-creation`).
- **Las entradas bloqueadas se ocultan**, salvo `teaser`.
- **Abrir el Hacker Mode cierra el Codex** (en vez de bloquear el `Tab`).
- **Las marcas de «no leído»** en la lista, que no se pidieron pero hacen que el aviso tenga adónde llevar.
- **Una única entrada `html.div`** (sin separar `div` con y sin material): el campo «En el juego» cuenta las dos formas.

## Riesgos y pendientes

- **Exactitud del contenido:** si un texto sobre HTML o sobre el juego es impreciso, el Codex enseña mal. Por eso pasa por revisión y «En el juego» es obligatorio en toda regla propia.
- **Persistencia y reinicio de la sala:** el registro vive fuera de la sala, pero la marca de `SIGN_01` y la [Q-134](../../07-audit/open-questions.md#q-134) se cruzan con el reinicio de Arturo.
- **Preguntas que quedan abiertas:** Codex diegético o menú, notas propias, guardado a disco, entradas con Tokens (T2).
- **Costo en V-8:** el aviso ayuda a que el jugador abra el Codex; si no lo abre, se mide en el playtest.

## Qué queda para quien construya

El orden de los sistemas, el diseño visual fino del menú (fuentes, colores, tamaños) dentro del estilo del Hacker Mode, los nombres internos y la forma de los tests. Los tests deben cubrir: parseo de una entrada válida y de una rota, desbloqueo único, que lo bloqueado no se vea, `C` con el Hacker Mode abierto y cerrado, pausa y reanudación, el aviso (2 s, fusión, no con el Codex abierto), conservación del registro y cada emisor de `Discovered`.
