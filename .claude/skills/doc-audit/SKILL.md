---
name: doc-audit
description: Auditoría de documentación al cerrar una rama de THE CODEX (feat/..., fix/...). Usar antes de abrir o integrar el PR a dev, para listar qué documentos de docs/, CHANGELOG y decision-log hay que revisar según lo que cambió la rama.
---

# doc-audit — Auditoría de documentación al cerrar un feature

> Skill de THE CODEX para Claude Code y OpenHands. Se invoca al cerrar un feature o implementación para identificar qué documentos revisar según los cambios realizados.

## Cuándo usarla

Al terminar una rama de trabajo (`feat/...`, `fix/...`) y antes de abrir o integrar el PR, para verificar que la documentación refleja lo que el código hace.

## Instrucciones

### 1. Obtener los archivos cambiados

```sh
git diff --name-only dev...HEAD
```

Separar los cambios en dos listas:
- **Código**: archivos en `crates/`
- **Documentación**: archivos en `docs/`, `CHANGELOG.md`, `CLAUDE.md`

### 2. Para cada archivo de código cambiado

Extraer nombres de structs, componentes, constantes, features y mensajes. Buscar esos nombres en todos los `.md` de `docs/`:

```sh
grep -rl "NombreDelComponente" docs/
```

Listar cada documento encontrado con el motivo (p. ej. «menciona `Energy`; verificar que el valor coincide»).

### 3. Para cada `.md` cambiado

Buscar qué otros `.md` lo referencian (links internos):

```sh
grep -rl "nombre-del-archivo.md" docs/
```

### 4. Verificar el CHANGELOG

- `CHANGELOG.md` tiene una entrada `[Sin publicar]` que describe los cambios de la rama.
- Si se agregó una versión, el link de comparación al pie existe y apunta bien.

### 5. Verificar decisiones nuevas

Si se agregó una `D-xxx`:
- Tiene ancla `<a id="d-xxx">` en `decision-log.md`.
- Los documentos que la citan usan el link `decision-log.md#d-xxx`.
- Si resuelve una `Q-xx`, `C-xx` o `G-xx`, esos ítems están marcados como resueltos.

### 6. Verificar valores numéricos

Si se cambió un valor numérico (daño, Energy, constante, duración):

```sh
grep -rn "VALOR_ANTERIOR\|VALOR_NUEVO" docs/
```

Listar todos los documentos donde aparece ese valor para que el revisor compruebe la coherencia. La fuente canónica de valores de vida y daño es `health-plan.md`.

### 7. Presentar la lista

Para cada documento a revisar, indicar:
- Nombre del archivo
- Motivo de la revisión
- Qué buscar (un valor, una referencia, un estado)

### 8. Verificar anchors en links internos

Todos los links a registros de auditoría deben tener anchor:
- `[D-xxx](…decision-log.md#d-xxx)` — no `decision-log.md)` sin anchor.
- `[Q-xx](…open-questions.md#q-xx)`, `[C-xx](…contradictions.md#c-xx)`, `[I-xx](…ideas.md#i-xx)` igual.

Buscar links sin anchor:

```sh
grep -rn 'decision-log\.md)' docs/ --include='*.md' | grep '\[D-[0-9]' | grep -v '#d-'
```

Si se agregó una nueva entrada (D, Q, C, R, G, I), verificar que tiene `<a id="x-nnn">` antes de su heading.

### 9. Convenciones a verificar (D-162)

- Los documentos de `docs/` hablan en **presente**. La historia vive solo en registros aceptados: `CHANGELOG.md`, `decision-log.md`, `contradictions.md`, `open-questions.md`, `gaps.md`, `game-breaking-risks.md`, `known-issues.md`, `docs/superpowers/` y git.
- No usar ✅ como marcador histórico fuera de los registros aceptados.
- Todo `PENDIENTE` debe tener una `Q-xx` o un `G-xx` asociado.

### 10. No cerrar de más

Una idea (`I-xx`), pregunta o contradicción solo se marca **cerrada** si todo lo que pedía está hecho. Si el plan tiene pasos (B0 a B5, H1 a H5) y solo algunos están hechos, queda **Parcial** y dice cuáles faltan. Antes de cerrar, comprobar en el código que lo que se afirma existe.

### 11. No perder texto al reescribir

Al reescribir una fila de un registro (por ejemplo al cerrar una idea), comparar su largo con la versión anterior: si baja mucho, volver a incluir las tensiones y los enlaces que tenía.

```sh
git show dev:docs/07-audit/ideas.md | grep '^| I-35'
```

### 12. Las confirmaciones son de quien confirma

`Confirman: …` en una decisión solo se escribe si esa persona lo confirmó en una conversación, un PR o un comentario. Si lo propone un asistente, queda como `PROPUESTA` hasta que la persona lo confirme.

### 13. Prefijos del proyecto

| Prefijo | Significado | Dónde se define |
|---|---|---|
| `C-xx` | Contradicción | `contradictions.md` |
| `R-xx` | Riesgo | `game-breaking-risks.md` |
| `G-xx` | Hueco | `gaps.md` |
| `Q-xx` | Pregunta abierta | `open-questions.md` |
| `D-xxx` | Decisión tomada | `decision-log.md` |
| `I-xx` | Idea guardada | `ideas.md` |
| `K-xx` | Problema conocido | `known-issues.md` |
| `V-xx` | Validación de la slice | `validation-metrics.md` |

Tabla completa en `docs/README.md` → Nomenclatura de ítems.
