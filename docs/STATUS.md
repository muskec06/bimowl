# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-6/01-step-reader
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-5-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | done |
| 6 | IFC in (reader adapter) | in progress |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 6

| Step | Status | Commit |
| --- | --- | --- |
| [01-step-reader](steps/phase-6/01-step-reader.md) | pending | |
| [02-ifclite-adapter](steps/phase-6/02-ifclite-adapter.md) | pending | |
| [03-ifc-to-model](steps/phase-6/03-ifc-to-model.md) | pending | |
| [04-foreign-takeoff-checks](steps/phase-6/04-foreign-takeoff-checks.md) | pending | |
| [05-foreign-fixtures](steps/phase-6/05-foreign-fixtures.md) | pending | |
| [06-phase-7-plan](steps/phase-6/06-phase-7-plan.md) | pending | |

## Handoff notes (last 3)

### phase-5/06-phase-6-plan — done (607ac7b)
- What exists: docs/steps/phase-6/01–06 (own STEP reader, IFClite adapter decision, IFC to
  geometry, takeoff/checks/drawings on .ifc, foreign fixtures from IfcOpenShell, phase-7
  plan); phase 5 report; phase 5 table and notes in docs/history/phase-5.md.
- Next step will use: our IFC writer output (crates/bimowl-ifc) as the first parser input.
- Run: `cat docs/steps/phase-6/01-step-reader.md`

### phase-5/05b-elevations — done (5dd5594)
- What exists: section.rs `elevation(p, g, Look)` (every element projected, outline unless a
  strictly nearer wall/column/slab covers it; ground line, levels, axes); `axes(p, family, …)`;
  CLI/MCP `draw --elevation north|south|east|west`; `--all` = plans + sections + 4 elevations.
- Next step will use: phase 5 is complete: docs/PROJECT.md §5 phase 6 for the step files.
- Run: `cargo run -q -p bimowl-cli -- draw examples/tower-30 --elevation south -o /tmp/e.svg`
- Decision: D-045. Open: interior seen through glazing is not drawn (cover ignores openings).

### phase-5/05a-sections — done (0615716)
- What exists: core `section` statement (ast `StmtKind::Section`, `Project.sections:
  Vec<SectionCut>`, `Look`, E0117–E0120); bimowl-draw/src/section.rs (`section(p, g, name)`,
  `Plane` cut/extent, `rect_minus`, `Behind::project`, `levels`, `axes`); CLI `--section`.
- Next step will use: `Plane` with look = −facade normal for elevations, `levels`, `axes`.
- Run: `cargo run -q -p bimowl-cli -- draw examples/house --section S1 -o /tmp/s.svg`
- Decision: D-044. Step 05 split into 05a/05b (elevations). Examples declare S1 at file end
  (eval runs edit by line number). Open: cut stair shows one step only.

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
