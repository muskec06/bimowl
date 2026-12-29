# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-28/02b-how-much-a-circuit-takes.md
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-27-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27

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
| 18 | Buildings that change (doors that open, sheets in the model's language, what changed, standing buildings, 20,000 elements, walls that hold earth) | done |
| 19 | Rooms, doors and gardens one can use (a way to every door, doors where one means them, steps of terraces, walls of a room, works all round, large models on the page) | done |
| 20 | Fewer rounds, sheets for the site (say it once, see what one has drawn, plans with gardens, sheets for fitters, works to the end, guards of flights) | done |
| 21 | Fewer looks, a house one can heat (one answer, plans left over, landings and points, U-values and limits, the ground in the IFC) | done |
| 22 | Roofs, looks and warmth by room (what the runs met, looks from an IFC, water off the roof, dormers, heat by room) | done |
| 23 | What one sees (elevations that hide, plans and coats of attics, furniture from an IFC, pipes for heating) | done |
| 24 | Corners, names and water (corners under a roof, what the runs met, names on plans, water and waste pipes) | done |
| 25 | Pipes one can see (what the runs met, riser diagrams, stacks and vents, pipes in pictures, finishes from an IFC) | done |
| 26 | Works one can price (finishes by room, works that cost what they cost, pipes of works in 3D, beams, renders, rooms under a roof) | done |
| 27 | Pipes one need not look for (waste in sight, pipes that stand stay, radiators, crossings) | done |
| 28 | Power one can wire (circuits from a board, ways of cables, sheets, IFC and works) | in progress |

## Phase 28

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](steps/phase-28/01-what-the-runs-met.md) | done | 89e9cc5 |
| [02a-circuits](steps/phase-28/02a-circuits.md) | done | 89e9cc5 |
| [02b-how-much-a-circuit-takes](steps/phase-28/02b-how-much-a-circuit-takes.md) | pending | |
| [03-ways-of-cables](steps/phase-28/03-ways-of-cables.md) | pending | |
| [04-sheets-for-the-electrician](steps/phase-28/04-sheets-for-the-electrician.md) | pending | |
| [05-circuits-in-ifc-and-works](steps/phase-28/05-circuits-in-ifc-and-works.md) | pending | |
| [06-phase-end](steps/phase-28/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-28/02a-circuits — done (89e9cc5)
- What exists: crate `bimowl-power` (`circuits`, `Found`, `Board`, `Circuit`, `LIGHTS`, `SOCKETS`), `bimowl circuits [--json]` in bimowl-cli/src/circuits.rs, shape `fuseboard` (IfcElectricDistributionBoard)
- Next step will use: `fill` and the two numbers; `StmtKind` of `rule … max` in lang/parser.rs near line 1806; assets/rules
- Run: `bimowl circuits examples/villa` (13 circuits), `cargo test -p bimowl-power`
- Decision: D-243
- Open: article 52 not read, only quoted by a commentary; no example has a `fuseboard` yet (28/04)

### phase-28/01-what-the-runs-met — done (89e9cc5)
- What exists: `waste::{under, loose}` (metres of waste over each room, stubs under 300 mm left out, ceilings lower than need be), `Seen.long`, `Seen.from`; the note of `check` has the drop; `works` says where a door was and sums pipes by what they carry (`gone`, `listed`)
- Next step will use: `bimowl_points::points`, `bimowl_homes::homes`
- Run: `cargo test -p bimowl-cli --test cli waste_in_sight`
- Open: crowded sizes of pipes on plans go to 28/04

### phase-27/05-phase-end — done (8746347)
- What exists: runs `refit-pipes` and `house-pipes` opus-3, sonnet-3 (clean after 21, 13, 26, 18 calls); docs/steps/phase-28; `region … east 500 south 500`; pipes keep off the face of a wall (`FACE` in bimowl-pipes/src/way.rs), uprights have their place (`feet` in crossing.rs)
- Next step will use: `bimowl_pipes::{seen, cover}`, the note `waste pipes hang in sight` in bimowl-cli/src/main.rs, crates/bimowl-cli/src/works.rs (`listed`); then `bimowl_points::points` for 28/02
- Run: `python3 scripts/eval.py house-pipes`
- Decision: D-242
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
