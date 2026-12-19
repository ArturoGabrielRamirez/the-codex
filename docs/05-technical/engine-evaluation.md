# Evaluación de motor y stack

> Estado: `FIRME` en dirección (**Rust**, [D-013](../07-audit/decision-log.md#d-013)) · Librerías en uso: Bevy 0.17.3 y `html5ever`; el motor JS (S2) y las de CSS (`lightningcss`, `taffy`) se validan después de la slice · Plataforma de distribución `PENDIENTE` ([G-14](../07-audit/gaps.md#g-14))

## Qué tiene que soportar el motor (requisitos derivados de la documentación)

| # | Requisito | Dificultad | Origen |
|---|---|---|---|
| E1 | Plataformero 2D (movimiento, salto, colisiones, cámara) | Baja | [00 §1] |
| E2 | Simulación de celdas tipo Noita en zonas (miles a cientos de miles de celdas por frame) | **Alta en rendimiento** | [03 §1, §11] |
| E3 | Modelo de entidades con propiedades, capacidades y componentes | Media | [03 §5] |
| E4 | **Parsear HTML y CSS** escritos por el jugador | Media | [05 §3] |
| E5 | **Layout CSS real** (block, flex, grid) para entidades `LayoutBound` | **Alta** si se hace a mano | [D-011](../07-audit/decision-log.md#d-011) |
| E6 | **Ejecutar JavaScript del jugador en un sandbox** con límite de instrucciones/memoria y una API propia | **Alta** | [05 §7] |
| E7 | Editor de código dentro del juego (resaltado, autocompletado, errores) | Media-alta | [05 §8] |
| E8 | UI rica: Hacker Mode, The Codex con búsqueda, diálogos de NAVI | Media | [00 §4, §11] |
| E9 | Guardado del estado del mundo (incluido el código del jugador) | Media | [G-05](../07-audit/gaps.md#g-05) |
| E10 | Plataforma de distribución (PC nativo, web, ambos) | — | [G-14](../07-audit/gaps.md#g-14) |

**Lo que define la elección no es el rendimiento gráfico, sino E4–E7**: el juego tiene que *entender* HTML, CSS y JS. El rendimiento solo importa en E2.

## Rust frente a cada requisito

| Req. | En Rust | Evaluación |
|---|---|---|
| E1 | **Bevy** (ECS, el más activo), **Macroquad** (simple), **Fyrox** | Resuelto |
| E2 | Rust es ideal: sin GC, control de memoria, fácil paralelizar por chunks. Hay simulaciones "falling sand" conocidas hechas en Rust | **Punto fuerte** |
| E3 | El ECS de Bevy encaja casi 1:1 con entidad/capacidad/componente | **Punto fuerte** |
| E4 | `html5ever` (parser HTML de Servo), `cssparser` / `lightningcss` | Crates maduros |
| E5 | **`taffy`**: implementa layout CSS **block, flexbox y grid** en Rust (lo usa la UI de Bevy) | **Muy fuerte**: resuelve el problema más difícil del proyecto |
| E6 | `boa_engine` (motor JS escrito en Rust) o `rquickjs` (QuickJS embebido, con *interrupt handler* para cortar loops infinitos) | ⚠️ Viable, pero es lo que más hay que validar |
| E7 | `egui`/`bevy_egui` tienen editor de texto básico; un editor de código bueno hay que construirlo | ⚠️ **Punto débil** |
| E8 | `bevy_egui` o UI de Bevy; funciona, pero cuesta más que HTML real | ⚠️ Trabajo extra |
| E9 | `serde` + ECS: muy cómodo | Sí |
| E10 | Nativo (Windows/Mac/Linux) + exportación a **WebAssembly** | Sí |

### Riesgos de Rust

- **Bevy no llegó a 1.0**: cada versión rompe APIs; hay que fijar versión y aceptar migraciones.
- **Iteración más lenta**: tiempos de compilación y curva de aprendizaje (borrow checker), sobre todo si no se tiene experiencia previa.
- **Herramientas de diseño**: no hay editor visual de niveles maduro como en Godot/Unity (se usaría **LDtk** o **Tiled** como editor externo; ambos tienen crates para Bevy).
- **Editor de código in-game**: es la pieza con menos soporte listo.

## Alternativas para comparar

| Stack | A favor | En contra |
|---|---|---|
| **Rust + Bevy** | Rendimiento de la simulación, ECS natural, `taffy` para CSS real, JS embebible, nativo + web | Editor de código y UI con más trabajo, Bevy inestable, iteración lenta |
| **Web (TypeScript)** | HTML/CSS/JS del jugador se interpretan "gratis"; editor (CodeMirror/Monaco) y UI listos | Simulación de celdas grande es más lenta en JS; sandbox de JS requiere cuidado |
| **Híbrido: núcleo Rust → WASM + interfaz web** | Simulación y mundo en Rust (rápido); editor, Hacker Mode y Codex en web (fácil) | Dos lenguajes, frontera Rust↔JS que hay que diseñar bien |
| **Godot (GDScript/C#)** | Editor visual, plataformero rápido de armar | Habría que integrar parser de HTML/CSS, layout y JS externos; simulación de celdas necesita GDExtension (C++/Rust) |

## Cómo decidir: spikes técnicos

Cuatro spikes atacan los riesgos reales del motor; cada uno tiene un criterio de éxito medible.

| Spike | Qué construir | Éxito si… |
|---|---|---|
| **S0 — Aprendizaje** | Leer *The Rust Book* (cap. 1–10), hacer los ejemplos oficiales de Bevy (2D, input, colisiones) y un mini plataformero de una pantalla | Entender ownership/borrowing lo suficiente para leer y modificar código Bevy sin bloquearse |
| **S1 — Simulación** | Grilla de celdas con agua, fuego y humo en una sala; personaje que se mueve | ≥ 60 FPS con una sala de 512×288 celdas activas, en la PC objetivo. Criterio cumplido ([s1-simulation-plan § rendimiento](../06-production/s1-simulation-plan.md#rendimiento)). La slice usa 320×180 ([D-136](../07-audit/decision-log.md#d-136)); la piedra de la pared es un objeto rígido, no un material de celda. |
| **S2 — Sandbox JS** | Embeber `rquickjs` o `boa`; exponer `world.getObject(id).setProperty(...)`; ejecutar `while(true){}` | El loop infinito se corta solo, devuelve `RuntimeError` y el juego no se congela; la API modifica una entidad del ECS |
| **S3 — HTML+CSS → mundo** | Parsear `<div class="bridge">` + `.bridge { width: 200px }` con `html5ever`/`lightningcss`, calcular layout con `taffy`, convertir la caja en colisión de una plataforma | El jugador cambia `width` y puede caminar sobre el puente más largo. S3-HTML (button y div sin material) hecho; falta div con madera/piedra/metal/vidrio. S3-CSS postergado a después de la slice. |

En la slice, el alcance de cada spike y el criterio para pasar de fase los da el [roadmap](../06-production/prototype-roadmap.md); la duración, su fase en el [team-plan](../06-production/team-plan.md#fases) ([D-159](../07-audit/decision-log.md#d-159)).

Si S1, S2 y S3 pasan en Rust, Rust queda decidido y la parte débil (editor de código) se resuelve con `egui` o con el modelo híbrido. Si **S2** falla o es muy costoso, el híbrido (Rust para el mundo, web para el código) es el plan B natural.

## Qué significa "rápido" en este proyecto

| Tipo de velocidad | Rust | Comentario |
|---|---|---|
| **Ejecución** (FPS, simulación) | Excelente | Es donde el juego lo necesita: la grilla de materiales. |
| **Código del jugador** (JS embebido) | ≈ Neutral | QuickJS/Boa son más lentos que V8, pero los scripts del jugador son chicos: no es cuello de botella. |
| **Desarrollo** (iterar, compilar, aprender) | ⚠️ Más lento | Curva de aprendizaje sin experiencia previa; compilaciones largas. Mitigación: S0, *dynamic linking* de Bevy en desarrollo, prototipos chicos. |

## Compatibilidad futura con navegador

Plataforma decidida: **PC primero** ([D-014](../07-audit/decision-log.md#d-014)). Bevy compila a WebAssembly (`wasm32-unknown-unknown`, con WebGL2/WebGPU), así que **no hace falta arrancar distinto**. Sí conviene respetar desde el principio unas reglas baratas, para no cerrarse la puerta:

| Regla | Por qué |
|---|---|
| Preferir crates **100% Rust** (`boa` antes que `rquickjs`) cuando la diferencia sea chica | Las librerías en C compilan a web con dificultad |
| No depender de **hilos** para que el juego funcione (que sean una optimización) | En el navegador los hilos están muy limitados |
| Guardado detrás de una interfaz propia (`SaveStorage`), no acceso directo a archivos | En web se guarda en `localStorage`/IndexedDB |
| No asumir sistema de archivos ni rutas para cargar assets | Bevy los abstrae; no saltearse esa capa |
| (Opcional) un chequeo de compilación a web cada tanto | Detecta temprano una dependencia incompatible |

Costo esperado del port: rendimiento algo menor (sobre todo la simulación sin hilos) y ajustes de input. No implica reescribir el juego.

## Orden recomendado

S0 (aprender) → S1 (simulación) → S3 (HTML/CSS → mundo) → S2 (sandbox JS). S2 va último porque es el que puede activar el plan B (híbrido).
