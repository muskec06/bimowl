# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-9/03-pre-sizing
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-8-phase-end.md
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
| [02-tributary-areas](steps/phase-9/02-tributary-areas.md) | done | PENDING902 |
| [03-pre-sizing](steps/phase-9/03-pre-sizing.md) | pending | |
| [04-analytical-model](steps/phase-9/04-analytical-model.md) | pending | |
| [05-structure-eval](steps/phase-9/05-structure-eval.md) | pending | |
| [06-phase-10-plan](steps/phase-9/06-phase-10-plan.md) | pending | |

## Handoff notes (last 3)

### phase-9/02-tributary-areas — done (PENDING902)
- What exists: `load <use>|* live … dead … [on <levels>]` (core `Project.loads`), `density` on types (`Types.density`, `model::density(word)`); structure loads.rs `take_down(p, g) -> TakeDown{feet: Vec<Foot{element, area, area_above, load: Weight, on_ground}>, total, lost, bare, unknown}`; `bimowl structure --loads [--json]`, MCP `loads`
- Next step will use: `Foot.load.sum()` over the column's section, `Path.beams` ends for spans, `Path.slabs[].on` and `away` for slab spans, brief `Subject`
- Run: `cargo run -q --release -p bimowl-cli -- structure examples/residential-6 --loads`
- Decision: D-071 (no GPU, owner), D-072
- Open: overlaps of slab, beam and column count twice (a little high); no live load on stairs; tower-30 has no `load` lines (148 of <150 source lines); --loads takes 1.2 s there

### phase-9/01-load-path — done (eb7f671)
- What exists: crate `bimowl-structure` (`path(p, g) -> Path{columns, walls, beams, slabs}` with `On::Ground|Element(i)`, `findings`); W0504, W0515, W0516, W0517 in `check`; `bimowl structure [--json]` and the MCP tool
- Next step will use: `Path.slabs[].on`, `Path.columns`, geometry prisms with holes; new language line for loads and `density` on types (core lang + LANGUAGE.md)
- Run: `cargo run -q -p bimowl-cli -- structure examples/tower-30`
- Decision: D-070
- Open: doors under a beam end, slab voids' edges and foundations are not looked at; a bearing wall that touches one column counts as carried

### phase-8/08-phase-9-plan — done (f55fd07)
- What exists: docs/steps/phase-9/01…06; eval task residential-sales (balconies, looks, site, trees, two shots) with `expect` in task.json (scripts/eval.py `shows`), live runs haiku-1 and sonnet-1
- Next step will use: lint `W0504` (crates/bimowl-lint/src/lib.rs), geom element solids and `Obstacles` as a pattern, crate layout of bimowl-lint
- Run: `python3 scripts/eval.py residential-sales`
- Decision: none
- Open: owner's decisions: a GPU machine for final films, paid AI image enhancement; `bimowl show | head` panics on the closed pipe (phase-9/05)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
