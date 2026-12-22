# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-10/01-one-verdict
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-9-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | done |
| 6 | IFC in (own reader) | done |
| 7 | Constraints and options | done |
| 8 | Visualization (photoreal stills and video) | done |
| 9 | Structure | done |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | in progress |
| 11 | Productization | planned |

## Phase 10

| Step | Status | Commit |
| --- | --- | --- |
| [01-one-verdict](steps/phase-10/01-one-verdict.md) | pending | |
| [02-renderer-export](steps/phase-10/02-renderer-export.md) | pending | |
| [03-dwg-converter](steps/phase-10/03-dwg-converter.md) | pending | |
| [04-autolisp](steps/phase-10/04-autolisp.md) | pending | |
| [05-revit-bridge](steps/phase-10/05-revit-bridge.md) | pending | |
| [06-phase-11-plan](steps/phase-10/06-phase-11-plan.md) | pending | |

## Handoff notes (last 3)

### phase-9/06-phase-10-plan — done (PENDING906)
- What exists: docs/steps/phase-10/01…06, docs/reports/2026-12-22-phase-9-phase-end.md
- Next step will use: `fn test` and `fn clash` in crates/bimowl-cli/src/main.rs, `test` in crates/bimowl-mcp/src/lib.rs, docs/AGENT-PROMPT.md, scripts/eval-live.py
- Run: `cargo run -q --release -p bimowl-cli -- test examples/tower-30 --final`
- Decision: D-076
- Open: Revit, AutoCAD, Twinmotion, D5 and Lumion are not available here; formats of D5 and Lumion and the terms of the Revit preview are unconfirmed

### phase-9/05-structure-eval — done (0192eff)
- What exists: eval task office-frame (own start, `expect` with flags such as `structure --loads`), 1 reference and 4 live runs; `outcome` lines (`eval-live.py failed`); `edit --new` with several lines; `test` ends with the cost against its limit; size hints say to close gaps first; closed pipe ends quietly (exit 141)
- Next step will use: docs/PROJECT.md §5 phase 10 row, docs/reports/TEMPLATE.md (phase-end report)
- Run: `python3 scripts/eval.py office-frame --verbose`
- Decision: D-075
- Open: live runs pass 1 of 4 (Haiku 1/2, Sonnet 0/2). Every recorded or left model was right; three runs took 19 to 21 calls of 15, and sonnet-2 also edited outside `./bw`. The agents repeat check, test and clash after they are clean

### phase-9/04-analytical-model — done (944a17c)
- What exists: structure analytical.rs `analytical(p, g, path, down) -> Analytical` (nodes, members, surfaces, loads; `loose`, `csv`); ifc analytical.rs `write_analytical`; `build --analytical out.ifc` (CLI, MCP); `TakeDown.given`, `Foot.own`; oracle scripts/analytical-check.py (check.sh and CI)
- Next step will use: `structure`, `rule`, `require structure warnings = 0`; evals/tasks + `expect` in task.json, scripts/eval.py, eval-live.py
- Run: `python3 scripts/analytical-check.py examples/tower-30`
- Decision: D-074
- Open: no engineer's program has opened the IFC; openings in walls are not cut; PyNite only by hand (matplotlib licence)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
