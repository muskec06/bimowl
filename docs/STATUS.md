# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-6/02-ifclite-adapter
**Report counter:** 1 completed step (interim report at 4; phase report at phase end)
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
| [01-step-reader](steps/phase-6/01-step-reader.md) | done | a3dbe7f |
| [02-ifclite-adapter](steps/phase-6/02-ifclite-adapter.md) | pending | |
| [03-ifc-to-model](steps/phase-6/03-ifc-to-model.md) | pending | |
| [04-foreign-takeoff-checks](steps/phase-6/04-foreign-takeoff-checks.md) | pending | |
| [05-foreign-fixtures](steps/phase-6/05-foreign-fixtures.md) | pending | |
| [06-phase-7-plan](steps/phase-6/06-phase-7-plan.md) | pending | |

## Handoff notes (last 3)

### phase-6/01-step-reader — done (a3dbe7f)
- What exists: crate bimowl-ifcin, src/step.rs (`parse(file, text) -> Result<StepFile,
  Diagnostic>`, `StepFile::{get, follow, of_type, counts, schema}`, `Entity{id, name, args,
  line}`, `Value::{as_id, as_str, as_f64, as_list, as_enum}`), E0601–E0604.
- Next step will use: `StepFile` as the reference the IFClite adapter must match.
- Run: `STEP_TIMES=1 cargo test -q --release -p bimowl-ifcin -- --nocapture` (tower 0.19 s)
- Decision: D-046. Complex instances `#1=(A()B())` give E0601 (none in IFC4 from common tools).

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

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
