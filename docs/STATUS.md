# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-9/05-structure-eval
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-9-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8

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
| 9 | Structure | in progress |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 9

| Step | Status | Commit |
| --- | --- | --- |
| [01-load-path](steps/phase-9/01-load-path.md) | done | eb7f671 |
| [02-tributary-areas](steps/phase-9/02-tributary-areas.md) | done | 046152b |
| [03-pre-sizing](steps/phase-9/03-pre-sizing.md) | done | 2e44bb3 |
| [04-analytical-model](steps/phase-9/04-analytical-model.md) | done | PENDING904 |
| [05-structure-eval](steps/phase-9/05-structure-eval.md) | pending | |
| [06-phase-10-plan](steps/phase-9/06-phase-10-plan.md) | pending | |

## Handoff notes (last 3)

### phase-9/04-analytical-model — done (PENDING904)
- What exists: structure analytical.rs `analytical(p, g, path, down) -> Analytical` (nodes, members, surfaces, loads; `loose`, `csv`); ifc analytical.rs `write_analytical`; `build --analytical out.ifc` (CLI, MCP); `TakeDown.given`, `Foot.own`; oracle scripts/analytical-check.py (check.sh and CI)
- Next step will use: `structure`, `rule`, `require structure warnings = 0`; evals/tasks + `expect` in task.json, scripts/eval.py, eval-live.py
- Run: `python3 scripts/analytical-check.py examples/tower-30`
- Decision: D-074
- Open: no engineer's program has opened the IFC; openings in walls are not cut; PyNite only by hand (matplotlib licence)

### phase-9/03-pre-sizing — done (2e44bb3)
- What exists: `rule beam span/depth|slab span/thickness|column stress max … [min …] [for …]` (core `Project.rules`); structure presize.rs `check(p, g, path, down) -> Vec<Checked>`, `worst`, `DEFAULTS`; `warnings(p, g, origins)` = gaps + W0518/W0519, in `check`; brief `require structure warnings = 0`
- Next step will use: `path`, `take_down`, `Path.beams` ends, `Project.loads`; own IFC writer (crates/bimowl-ifc step.rs)
- Run: `cargo run -q --release -p bimowl-cli -- structure examples/tower-30`
- Decision: D-073
- Open: tower-30 got bigger columns (C105/C85, own rule max 24 for C60 concrete, +2.8 % cost, 149 of <150 lines); residential-6 states max 14 (C35); `check` on tower-30 takes 0.7 s (0.1 s before); slab span beside core walls is an estimate

### phase-9/02-tributary-areas — done (046152b)
- What exists: `load <use>|* live … dead … [on <levels>]` (core `Project.loads`), `density` on types (`Types.density`, `model::density(word)`); structure loads.rs `take_down(p, g) -> TakeDown{feet: Vec<Foot{element, area, area_above, load: Weight, on_ground}>, total, lost, bare, unknown}`; `bimowl structure --loads [--json]`, MCP `loads`
- Next step will use: `Foot.load.sum()` over the column's section, `Path.beams` ends for spans, `Path.slabs[].on` and `away` for slab spans, brief `Subject`
- Run: `cargo run -q --release -p bimowl-cli -- structure examples/residential-6 --loads`
- Decision: D-071 (no GPU, owner), D-072
- Open: overlaps of slab, beam and column count twice (a little high); no live load on stairs; tower-30 has no `load` lines (148 of <150 source lines); --loads takes 1.2 s there

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
