# THE CODEX

Videojuego educativo 2D (aventura/exploración/plataformas) que enseña HTML, CSS y JavaScript interviniendo un mundo digital con simulación de materiales tipo Noita.

## Estado del proyecto

Prototipo de la vertical slice: hay código en **Rust** con Bevy 0.17.3 ([D-013](docs/07-audit/decision-log.md#d-013)). La fase en curso está en el [team-plan](docs/06-production/team-plan.md#fases). La documentación en `docs/` es la fuente de verdad; los PDFs en `THE_CODEX_Paquete_Documentacion/` son la fuente original (solo lectura).

## Equipo

Dos personas: **Horacio Gutierrez** (diseño y programación) y **Arturo Gabriel Ramirez** (programación). Al planificar implementación, separar el trabajo en frentes paralelos con contratos compartidos: ver [docs/06-production/team-plan.md](docs/06-production/team-plan.md).

## Reglas de trabajo

- Empezar por [docs/README.md](docs/README.md) (índice, leyenda de estados, convenciones).
- Documentos en español; identificadores técnicos en inglés.
- Toda afirmación trazable: citar fuente `[00 §7]` o decisión `D-xxx`.
- No inventar reglas como si fueran firmes: lo nuevo entra como `PROPUESTA` o como pregunta `Q-xx` en `docs/07-audit/open-questions.md`.
- Al resolver una pregunta: registrar `D-xxx` en `docs/07-audit/decision-log.md`, actualizar documentos afectados y marcar `C/R/G` como resueltos.
- Al proponer mecánicas nuevas, revisarlas contra `docs/07-audit/game-breaking-risks.md`.
- Cuando alguien cuente una idea de mecánica, anotarla en [docs/07-audit/ideas.md](docs/07-audit/ideas.md) como `I-xx` sin decidirla, con las tensiones que se vean. No se pierden y se revisan de a poco.
- Principio técnico firme (D-004): HTML = estructura, CSS = presentación/layout, JS = comportamiento vía API; la física/material solo cambia por simulación o World API.

## Flujo de ramas y versiones

- **`dev`** es la rama de integración y la rama por defecto. **Todas las ramas de trabajo salen de `dev`** (`feat/...`, `fix/...`, `docs/...`) y vuelven a `dev` por pull request. **Excepción ([D-166](docs/07-audit/decision-log.md#d-166)):** lo que sea **solo documentación** se commitea y sube directo a `dev`, sin rama ni PR; si mezcla código, va por PR.
- **`main`** queda para versiones estables: se actualiza desde `dev` al cerrar cada fase del [team-plan](docs/06-production/team-plan.md#fases) (la próxima: fin de la fase 2).
- **Versionado:** SemVer con tags `vX.Y.Z`, en `0.x` hasta el lanzamiento (`v1.0.0`). Se versiona **cuando se acepta un PR a `dev`**, no antes:
  - Algo nuevo (mecánica, escena, sistema): sube el **MENOR** (`v0.1.0` → `v0.2.0`).
  - Corrección o ajuste chico: sube el **PARCHE** (`v0.2.0` → `v0.2.1`).
  - Documentación sola no necesita versión; se anota en `[Sin publicar]`.
- **Al versionar:** pasar lo de `[Sin publicar]` a la nueva versión en [CHANGELOG.md](CHANGELOG.md), subir `version` en `[workspace.package]` de `Cargo.toml` (y `Cargo.lock`), y crear el tag sobre `dev`.
