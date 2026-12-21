# Phase 0 history

Older handoff notes, moved from STATUS.md.

### planning — done (45c9be6)
- What exists: session structure (CLAUDE.md, docs/), cargo workspace, `bimowl-core::diag`
  (`Diagnostic`, `Severity`, `Display` in the D-006 format), CLI `bimowl --version|--help`, CI.
- Next step will use: `bimowl_core::diag::Diagnostic::{error, warning, with_hint}`.
- Run: `bash scripts/check.sh`
- Decision: D-001 … D-013.
- Open: questions in docs/PROJECT.md §9 (none blocks phase 0).

### 01-model-core — done (5b8bb3a)
- What exists: `bimowl_core::model` — `Project` (`level`, `level_above`, `storey_height`, `element`,
  `elements_on`, `elements_of`, `count_by_kind`, `wall_endpoints`), `Grid` (`axis`, `point`, `resolve`,
  `intersections`), `GridRef::parse("A/1")`, `Anchor{grid,dx,dy}`, `Element{level,name,data}`, `Kind`,
  `ElementId` (`L03/column/C-2`), `ifc_global_id(ns, &id)`, `Types`, `ProjectBuilder`.
- Next step will use: `ProjectBuilder`/`Project` fields as the AST→model target; `Kind::parse`.
- Run: `cargo test -q -p bimowl-core model`
- Decision: D-018 (Mm alias), D-019 (GlobalId), D-020 (placement conventions).
- Open: builder does no validation; duplicate IDs and unknown refs are for 03-resolve-and-check.

