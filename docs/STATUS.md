# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-33/02-files-of-lamps.md
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-30-phase-32-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32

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
| 28 | Power one can wire (circuits from a board, ways of cables, sheets, IFC and works) | done |
| 29 | Air one can breathe (rooms without air, ways of extract, sheets, IFC and works) | done |
| 30 | Ceilings one looks up at (what hangs over a room, the plan of ceilings, ceilings with edges and light) | done |
| 31 | Light one can plan (how bright lamps make a room, lamps in rows, lamps one knows) | done |
| 32 | Shafts one need not search (waste judged along its way, casings, a place for a shaft, lamps left over) | done |
| 33 | Light one can measure (files of lamps, lux from place to place, curves and colours, a lamp from a folder) | in progress |

## Phase 33

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](steps/phase-33/01-what-the-runs-met.md) | done | 5caf65e |
| [02-files-of-lamps](steps/phase-33/02-files-of-lamps.md) | pending | |
| [03-lux-from-place-to-place](steps/phase-33/03-lux-from-place-to-place.md) | pending | |
| [04-curves-and-colours](steps/phase-33/04-curves-and-colours.md) | pending | |
| [05-a-lamp-from-a-folder](steps/phase-33/05-a-lamp-from-a-folder.md) | pending | |
| [06-tried-against-others](steps/phase-33/06-tried-against-others.md) | pending | |
| [07-phase-end](steps/phase-33/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-33/01-what-the-runs-met — done (5caf65e)
- What exists: `bimowl_ceilings::{words, lines}` and `Over::field` (a strip with a little ceiling beside it); shafts.rs `stands` (what is there does), places.rs `kept` (a shaft that leaves the pieces alone comes first); casings.rs `by_casing`/`reach` (casings of two shafts meet); `Steep::there`; `clear_of` in draw/ceilings.rs
- Next step will use: `Loader` in bimowl-core/src/resolve/files.rs, `lamp` in lang/parser.rs, `Types::lamps`
- Run: `bimowl furnish evals/tasks/house-ceilings/start house.shower --pipes`
- Open: a radiator written again where one stood already stood in `works`; the note of rooms removed says so now. Lamps, switches and cables are named as not in the cost of works, not priced

### phase-32/05-phase-end — done (3cc05e0)
- What exists: runs opus-3 and sonnet-3 of `house-ceilings`, opus-5 and sonnet-5 of `refit-pipes`; report, step files of phase 33
- Next step will use: `shafts::best` and the notes of crates/bimowl-pipes/src/waste.rs (`enough`), crates/bimowl-core/src/resolve/casings.rs, `bare_stacks` in bimowl-lint
- Run: `python3 scripts/eval.py house-ceilings`
- Open: files of lamps from the owner for 33/02 on; without them only our own test files

### phase-32/04-lamps-left-over — done (2d05cbe)
- What exists: `rule light watts max` parsed as `Rule { kind: Lamp, measure: "watts" | "watts/m2" }`, W0605 by `bimowl_light::watts`; `bimowl_light::strong` behind the note of `light`; `Around::beams` for rows; `bimowl_air::ways` places grilles beside lamps (`Hung`, `Floor::ends()` without arguments)
- Next step will use: `bimowl light`, `rule light watts`, `air --shaft` in the live runs
- Run: `cargo test -q -p bimowl-light -p bimowl-air -p bimowl-points -p bimowl-changes`
- Decision: D-265
- Open: `map … lamp measure count` counted 0 until now (no quantity in the rows), fixed; `works` tells a changed lamp to the electrician, the cost of works still leaves lamps out; the note of `light` is not in its JSON

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
