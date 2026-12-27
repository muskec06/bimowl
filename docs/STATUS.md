# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-18/01-doors-that-open
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-27-phase-17-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17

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
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | done |
| 11 | Building services (room for them, main runs) | done |
| 12 | Productization | done |
| 13 | Real buildings (stairs, ways out, angles, half storeys, foundations) | done |
| 14 | Whole buildings, fewer mistakes (round trips, foundations, loads of services, schedule, round roofs) | done |
| 15 | To show and to sell (homes, sales plans, PDF, catalogue, boards, a villa, prices and sun, a page to choose on) | done |
| 16 | Checks and shapes left over (size before shape, footings at two depths, holes in slopes, the garden on plans) | done |
| 17 | The plot and a set of drawings (unnoticed mistakes, what the plot allows, lists, one numbered set, ground that falls) | done |
| 18 | Buildings that change (doors that open, sheets in the model's language, what changed, standing buildings, 20,000 elements, walls that hold earth) | in progress |

## Phase 18

| Step | Status | Commit |
| --- | --- | --- |
| [01-doors-that-open](steps/phase-18/01-doors-that-open.md) | pending | |
| [02-sheets-in-turkish](steps/phase-18/02-sheets-in-turkish.md) | pending | |
| [03-what-changed](steps/phase-18/03-what-changed.md) | pending | |
| [04-standing-and-new](steps/phase-18/04-standing-and-new.md) | pending | |
| [05-twenty-thousand](steps/phase-18/05-twenty-thousand.md) | pending | |
| [06-walls-that-hold-earth](steps/phase-18/06-walls-that-hold-earth.md) | pending | |
| [07-phase-end](steps/phase-18/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-17/07-phase-end — done (83d3038)
- What exists: agent task plot-new (house on a narrow plot, limits of a town) with a reference and two live runs, fourth runs of homes-new; steps of phase 18
- Found by looking: three of the four runs pass and have stairs one cannot get on or a door under a landing (docs/EVALS.md, step phase-18/01)
- Next step will use: `paint` and `foot` in crates/bimowl-lint/src/access.rs, rooms.rs `Plan`, runs homes-new/haiku-4, plot-new/haiku-1, plot-new/sonnet-1
- Run: `python3 scripts/eval.py plot-new homes-new`
- Decision: D-178 (what phase 18 is)
- Open: docs/RELEASE.md (owner); AutoCAD, Revit and phone trials (owner)

### phase-17/06-shown-to-a-buyer — done (27730ed)
- What exists: bimowl-draw offer.rs `Offer` (sun, prices) in catalogue.rs and board.rs, `--sun --prices` of `catalogue` and `board`; bimowl-homes `under` (room below a skylight), `Light.up`, side `up`; bimowl-geom site.rs `WATER`, `pool.N.basin`; section.rs `out_to_pools`
- Goldens: examples/villa has a pool 1400 deep and a section through it (two more lines); nothing else changed
- Looked at: villa (garden, section S, site plan) and bend (catalogue and board with prices)
- Fixed: rooms in pictures failed in CI since 05c (`laid` twice in the scripts for Blender); a test refuses two functions of one name
- Next step will use: docs/PROJECT.md §5, docs/RELEASE.md
- Run: `bimowl catalogue examples/bend --sun --prices examples/homes.prices -o flats.pdf`
- Decision: D-177

### phase-17/05c-slopes-in-pictures — done (5172254)
- What exists: crates/bimowl-render: `Around.fall` and `Lawn` in around.rs; `earth(x, y)` and `laid` (flat pieces parted where the slope begins and ends) in outside.py; blocks and neighbours have a base down to the lowest ground
- Looked at: slope, shots low and high; villa `evening` as a draft is the same picture as before, pixel by pixel
- Heights on the site plan now read `-6.15 m` and stand clear of trees
- Next step will use: `homes` (daylight), bimowl-draw catalogue.rs and sales.rs, `Patch` in site.rs (depth of a pool)
- Run: `target/release/bimowl render tests/fixtures/slope --shot high --draft -o high.png`
- Open: past the plot the land is level, so a street and the houses along it stand level there too; no retaining walls

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
