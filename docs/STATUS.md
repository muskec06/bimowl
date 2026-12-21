# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** 01-model-core
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** none
**Completed phases:** none

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | in progress |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | planned |
| 2 | Quantities and cost | planned |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | planned |
| 4 | Agent tooling (MCP, prompt, evals) | planned |
| 5 | Drawings (SVG, DXF) | planned |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 0

| Step | Status | Commit |
| --- | --- | --- |
| [01-model-core](steps/phase-0/01-model-core.md) | pending | |
| [02-language-v0](steps/phase-0/02-language-v0.md) | pending | |
| [03-resolve-and-check](steps/phase-0/03-resolve-and-check.md) | pending | |
| [04-example-buildings](steps/phase-0/04-example-buildings.md) | pending | |
| [05-phase-1-plan](steps/phase-0/05-phase-1-plan.md) | pending | |

## Handoff notes (last 3)

### planning — done (45c9be6)
- What exists: session structure (CLAUDE.md, docs/), cargo workspace, `bimowl-core::diag`
  (`Diagnostic`, `Severity`, `Display` in the D-006 format), CLI `bimowl --version|--help`, CI.
- Next step will use: `bimowl_core::diag::Diagnostic::{error, warning, with_hint}`.
- Run: `bash scripts/check.sh`
- Decision: D-001 … D-013.
- Open: questions in docs/PROJECT.md §9 (none blocks phase 0).

## Tried and rejected
- (none yet)
