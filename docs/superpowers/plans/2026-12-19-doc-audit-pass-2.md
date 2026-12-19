# Segundo pase de auditoría documental

> Estado: ejecutado.

## Resumen

Segundo pase de auditoría sobre los 81 archivos de `docs/`. Complementa el primero (commit `41a7f02`) con tres ejes:

1. **Anchors en links internos**: ~1100 links a `decision-log.md`, `open-questions.md` e `ideas.md` ahora llevan directamente a la entrada (`#d-xxx`, `#q-xxx`, `#i-xx`). Se añadieron 135 anchors `<a id>` faltantes en `decision-log.md`. Se convirtieron 530+ referencias D-xxx en texto plano a links navegables.

2. **Contradicciones documentales cerradas**: C-30 (S1 resolución y roca), C-31 (S3 con/sin CSS), C-39 (D-155 dos→tres clases), C-44 (guías de arte y Q-16 → D-136). Conteos actualizados en `audit/README.md`.

3. **Arqueología residual**: slice-plan L271 ya dice «R-S1 a R-S4 (D-163)» en vez de describir el conflicto como abierto.

4. **Skill actualizada**: `.agents/skills/doc-audit/prompt.md` incluye paso de verificación de anchors.

## Archivos modificados

~76 archivos en `docs/`, `.agents/skills/doc-audit/prompt.md` y `CHANGELOG.md`.
