# Phase 9 history

### phase-9/01-load-path — done (eb7f671)
- What exists: crate `bimowl-structure` (`path(p, g) -> Path{columns, walls, beams, slabs}` with `On::Ground|Element(i)`, `findings`); W0504, W0515, W0516, W0517 in `check`; `bimowl structure [--json]` and the MCP tool
- Next step will use: `Path.slabs[].on`, `Path.columns`, geometry prisms with holes; new language line for loads and `density` on types (core lang + LANGUAGE.md)
- Run: `cargo run -q -p bimowl-cli -- structure examples/tower-30`
- Decision: D-070
- Open: doors under a beam end, slab voids' edges and foundations are not looked at; a bearing wall that touches one column counts as carried

### phase-9/02-tributary-areas — done (046152b)
- What exists: `load <use>|* live … dead … [on <levels>]` (core `Project.loads`), `density` on types (`Types.density`, `model::density(word)`); structure loads.rs `take_down(p, g) -> TakeDown{feet: Vec<Foot{element, area, area_above, load: Weight, on_ground}>, total, lost, bare, unknown}`; `bimowl structure --loads [--json]`, MCP `loads`
- Next step will use: `Foot.load.sum()` over the column's section, `Path.beams` ends for spans, `Path.slabs[].on` and `away` for slab spans, brief `Subject`
- Run: `cargo run -q --release -p bimowl-cli -- structure examples/residential-6 --loads`
- Decision: D-071 (no GPU, owner), D-072
- Open: overlaps of slab, beam and column count twice (a little high); no live load on stairs; tower-30 has no `load` lines (148 of <150 source lines); --loads takes 1.2 s there

### phase-9/03-pre-sizing — done (2e44bb3)
- What exists: `rule beam span/depth|slab span/thickness|column stress max … [min …] [for …]` (core `Project.rules`); structure presize.rs `check(p, g, path, down) -> Vec<Checked>`, `worst`, `DEFAULTS`; `warnings(p, g, origins)` = gaps + W0518/W0519, in `check`; brief `require structure warnings = 0`
- Next step will use: `path`, `take_down`, `Path.beams` ends, `Project.loads`; own IFC writer (crates/bimowl-ifc step.rs)
- Run: `cargo run -q --release -p bimowl-cli -- structure examples/tower-30`
- Decision: D-073
- Open: tower-30 got bigger columns (C105/C85, own rule max 24 for C60 concrete, +2.8 % cost, 149 of <150 lines); residential-6 states max 14 (C35); `check` on tower-30 takes 0.7 s (0.1 s before); slab span beside core walls is an estimate

### phase-9/04-analytical-model — done (944a17c)
- What exists: structure analytical.rs `analytical(p, g, path, down) -> Analytical` (nodes, members, surfaces, loads; `loose`, `csv`); ifc analytical.rs `write_analytical`; `build --analytical out.ifc` (CLI, MCP); `TakeDown.given`, `Foot.own`; oracle scripts/analytical-check.py (check.sh and CI)
- Next step will use: `structure`, `rule`, `require structure warnings = 0`; evals/tasks + `expect` in task.json, scripts/eval.py, eval-live.py
- Run: `python3 scripts/analytical-check.py examples/tower-30`
- Decision: D-074
- Open: no engineer's program has opened the IFC; openings in walls are not cut; PyNite only by hand (matplotlib licence)

### phase-9/05-structure-eval — done (0192eff)
- What exists: eval task office-frame (own start, `expect` with flags such as `structure --loads`), 1 reference and 4 live runs; `outcome` lines (`eval-live.py failed`); `edit --new` with several lines; `test` ends with the cost against its limit; size hints say to close gaps first; closed pipe ends quietly (exit 141)
- Next step will use: docs/PROJECT.md §5 phase 10 row, docs/reports/TEMPLATE.md (phase-end report)
- Run: `python3 scripts/eval.py office-frame --verbose`
- Decision: D-075
- Open: live runs pass 1 of 4 (Haiku 1/2, Sonnet 0/2). Every recorded or left model was right; three runs took 19 to 21 calls of 15, and sonnet-2 also edited outside `./bw`. The agents repeat check, test and clash after they are clean

### phase-9/06-phase-10-plan — done (a67f370)
- What exists: docs/steps/phase-10/01…06, docs/reports/2026-12-22-phase-9-phase-end.md
- Next step will use: `fn test` and `fn clash` in crates/bimowl-cli/src/main.rs, `test` in crates/bimowl-mcp/src/lib.rs, docs/AGENT-PROMPT.md, scripts/eval-live.py
- Run: `cargo run -q --release -p bimowl-cli -- test examples/tower-30 --final`
- Decision: D-076
- Open: Revit, AutoCAD, Twinmotion, D5 and Lumion are not available here; formats of D5 and Lumion and the terms of the Revit preview are unconfirmed

## Phase 9 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-load-path](../steps/phase-9/01-load-path.md) | done | eb7f671 |
| [02-tributary-areas](../steps/phase-9/02-tributary-areas.md) | done | 046152b |
| [03-pre-sizing](../steps/phase-9/03-pre-sizing.md) | done | 2e44bb3 |
| [04-analytical-model](../steps/phase-9/04-analytical-model.md) | done | 944a17c |
| [05-structure-eval](../steps/phase-9/05-structure-eval.md) | done | 0192eff |
| [06-phase-10-plan](../steps/phase-9/06-phase-10-plan.md) | done | a67f370 |
