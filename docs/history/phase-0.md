# Phase 0 history

Older handoff notes, moved from STATUS.md.

### planning — done (45c9be6)
- What exists: session structure (CLAUDE.md, docs/), cargo workspace, `bimowl-core::diag`
  (`Diagnostic`, `Severity`, `Display` in the D-006 format), CLI `bimowl --version|--help`, CI.
- Next step will use: `bimowl_core::diag::Diagnostic::{error, warning, with_hint}`.
- Run: `bash scripts/check.sh`
- Decision: D-001 … D-013.
- Open: questions in docs/PROJECT.md §9 (none blocks phase 0).

