# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-5/01-plan-cut
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-4-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | in progress |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 5

| Step | Status | Commit |
| --- | --- | --- |
| [01-plan-cut](steps/phase-5/01-plan-cut.md) | pending | |
| [02-plan-svg](steps/phase-5/02-plan-svg.md) | pending | |
| [03-dimensions](steps/phase-5/03-dimensions.md) | pending | |
| [04-dxf](steps/phase-5/04-dxf.md) | pending | |
| [05-sections-elevations](steps/phase-5/05-sections-elevations.md) | pending | |
| [06-phase-6-plan](steps/phase-5/06-phase-6-plan.md) | pending | |

## Handoff notes (last 3)

### phase-4/06-phase-5-plan — done (b67e239)
- What exists: docs/steps/phase-5/01–06 (plan cut, plan SVG, dimensions, DXF with ezdxf
  oracle, sections/elevations with a `section` statement, phase-6 plan); phase-4 report.
- Next step will use: `bimowl_geom::Geometry` prisms and `joins::spans`, qto rows for labels,
  the SVG style of bimowl-glb/src/svg.rs.
- Run: `cat docs/steps/phase-5/01-plan-cut.md`

### phase-4/05-live-eval — done (0e716eb)
- What exists: scripts/eval-live.py (`prepare`, `shim` = `./bw`, `finish`); eval.py replays
  `argv` calls and `read_file`, sums `total_tokens`; evals/runs/*/{haiku-1,sonnet-1}.jsonl;
  README table per task and agent. Haiku 5/5, Sonnet 5/5, median 7–8 `./bw` calls.
- Next step will use: README eval numbers and D-039 for the phase-4 report.
- Run: `python3 scripts/eval.py --readme-check`
- Decision: D-039 (owner: subagents, no paid API now; API later if needed). max_calls 15.
- Open: one run per task/agent; subagent token totals are mostly fixed overhead (~64k).

### phase-4/04-eval-harness — done (b15495e)
- What exists: evals/tasks/{house-new,house-clash,tower-storeys,tower-columns,
  residential-budget} (task.md, brief.req, task.json), evals/runs/*/reference.jsonl,
  scripts/eval.py (`replay`, `Mcp`, `write_file`, `table`), docs/EVALS.md, README eval table.
- Next step will use: run format in docs/EVALS.md (add `usage` records), `eval.py` scoring.
- Run: `python3 scripts/eval.py --verbose tower-columns` (needs a release build)
- Decision: D-038. Interim report written. Open: 4/05 needs the owner's API/budget decision.

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
