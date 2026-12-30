# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-30/02-what-hangs-over-a-room.md
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-30-phase-29-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29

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
| 30 | Ceilings one looks up at (what hangs over a room, the plan of ceilings, ceilings with edges and light) | in progress |

## Phase 30

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](steps/phase-30/01-what-the-runs-met.md) | done | HASH49 |
| [02-what-hangs-over-a-room](steps/phase-30/02-what-hangs-over-a-room.md) | pending | |
| [03-the-plan-of-ceilings](steps/phase-30/03-the-plan-of-ceilings.md) | pending | |
| [04-ceilings-one-shows](steps/phase-30/04-ceilings-one-shows.md) | pending | |
| [05-phase-end](steps/phase-30/05-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-30/01-what-the-runs-met — done (HASH49)
- What exists: `Ground::Touch` and `HALF_IN` in bimowl-pipes/src/way.rs (ducts keep 120 mm off walls), `shafts` and `boxed` in bimowl-lint/src/usable.rs (W0541 and W0542 know shafts without walls of their own), `unheated` in bimowl-cli/src/main.rs, `air::told`
- Found on the way: a toilet in the shaft of the villa and doors that open into one in four tasks, put right; house-pipes/sonnet-1 now fails for its basin in the shaft
- Next step will use: `bimowl_pipes::{seen, least, may, parts_of}`, `bimowl_air::{passed, untold, parts_of}`, `waste_seen` in bimowl-cli/src/main.rs
- Run: `cargo test -p bimowl-air ducts_do_not`, `bimowl test examples/residential-6 --final`
- Open: no list of plans that changed since they were drawn: a command knows nothing of the one before it

### phase-29/05-phase-end — done (1caeec8)
- What exists: task `house-air` with its reference run; runs opus-1, sonnet-1 of it and opus-4, sonnet-4 of `house-pipes` (clean after 31, 30, 27 and 34 calls); docs/steps/phase-30; docs/reports/2026-12-30-phase-29-phase-end.md
- Mended: `looks` in bimowl-homes/src/area.rs gives a window to the nearest room, also to one that no rule or home names
- Next step will use: `Runs::Duct` and the lattice in bimowl-pipes/src/way.rs, the lint of W0542, `not_again` and the line for circuits of `test --final` in bimowl-cli/src/main.rs
- Run: `python3 scripts/eval.py house-air`
- Decision: D-250
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md

### phase-29/04b-ducts-of-works — done (de7393a)
- What exists: ducts in `Laid` of bimowl-changes/src/works.rs (what stands, comes down, is new; takeoff, cost, plan and 3D of works), crates/bimowl-draw/src/airs.rs (`draw --risers`, sheet `air`)
- Seen: a new bath in the refit adds one duct and prices none that stands, as long as sizes stay the same
- Next step will use: `evals/tasks/house-power` as the pattern of a task, scripts/eval-live.py
- Run: `bimowl draw examples/residential-6 --risers -o out`, `cargo test -p bimowl-changes --test works a_new_bath`
- Decision: a duct that gets too thin for what joins it comes down and is new, as it has another size
- Open: new ducts do not prefer the ways of old ones (pipes do, `stood`); no fan and no grille in the IFC, as no line of the model names one

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
