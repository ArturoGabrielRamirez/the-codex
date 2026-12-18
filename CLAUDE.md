# THE CODEX

Videojuego educativo 2D (aventura/exploración/plataformas) que enseña HTML, CSS y JavaScript interviniendo un mundo digital con simulación de materiales tipo Noita.

## Estado del proyecto

Fase de **diseño**. Todavía no hay código. Motor decidido: **Rust** (Bevy candidato, D-013), a validar con spikes S0–S3. La documentación en `docs/` es la fuente de verdad; los PDFs en `THE_CODEX_Paquete_Documentacion/` son la fuente original (solo lectura).

## Equipo

Dos personas: **Horacio Gutierrez** (diseño y programación) y **Arturo Gabriel Ramirez** (programación). Al planificar implementación, separar el trabajo en frentes paralelos con contratos compartidos: ver [docs/06-production/team-plan.md](docs/06-production/team-plan.md).

## Pendientes para Arturo

Si quien trabaja es **Arturo** (dueño de personajes, lore y arte, [D-107](docs/07-audit/decision-log.md)), preguntarle al empezar:

- **Referencias de arte** para la vertical slice: juegos, artistas o imágenes cuyo estilo le guste (pixel art, paleta, tamaño de sprite) — [Q-87](docs/07-audit/open-questions.md). Con eso se arma la guía de estilo para generar sprites con IA ([team-plan](docs/06-production/team-plan.md#arte-con-ia)).

Al resolverlo, registrar la decisión y borrar el ítem de esta lista.

## Reglas de trabajo

- Empezar por [docs/README.md](docs/README.md) (índice, leyenda de estados, convenciones).
- Documentos en español; identificadores técnicos en inglés.
- Toda afirmación trazable: citar fuente `[00 §7]` o decisión `D-xxx`.
- No inventar reglas como si fueran firmes: lo nuevo entra como `PROPUESTA` o como pregunta `Q-xx` en `docs/07-audit/open-questions.md`.
- Al resolver una pregunta: registrar `D-xxx` en `docs/07-audit/decision-log.md`, actualizar documentos afectados y marcar `C/R/G` como resueltos.
- Al proponer mecánicas nuevas, revisarlas contra `docs/07-audit/game-breaking-risks.md`.
- Principio técnico firme (D-004): HTML = estructura, CSS = presentación/layout, JS = comportamiento vía API; la física/material solo cambia por simulación o World API.

## Flujo de ramas y versiones

- **`dev`** es la rama de integración y la rama por defecto. **Todas las ramas de trabajo salen de `dev`** (`feat/...`, `fix/...`, `docs/...`) y vuelven a `dev` por pull request.
- **`main`** queda para versiones estables: se actualiza desde `dev` cuando hay algo para publicar.
- **Versionado:** SemVer con tags `vX.Y.Z`, en `0.x` hasta el lanzamiento (`v1.0.0`). Se versiona **cuando se acepta un PR a `dev`**, no antes:
  - Algo nuevo (mecánica, escena, sistema): sube el **MENOR** (`v0.1.0` → `v0.2.0`).
  - Corrección o ajuste chico: sube el **PARCHE** (`v0.2.0` → `v0.2.1`).
  - Documentación sola no necesita versión; se anota en `[Sin publicar]`.
- **Al versionar:** pasar lo de `[Sin publicar]` a la nueva versión en [CHANGELOG.md](CHANGELOG.md), subir `version` en `[workspace.package]` de `Cargo.toml` (y `Cargo.lock`), y crear el tag sobre `dev`.
