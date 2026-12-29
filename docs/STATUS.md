# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-26/02-pipes-of-works-in-3d.md
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-25-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25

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
| 26 | Works one can price (finishes by room, works that cost what they cost, pipes of works in 3D, beams, renders, rooms under a roof) | in progress |

## Phase 26

| Step | Status | Commit |
| --- | --- | --- |
| [01a-finishes-where-one-means-them](steps/phase-26/01a-finishes-where-one-means-them.md) | done | 628fc4d |
| [01b-works-that-cost-what-they-cost](steps/phase-26/01b-works-that-cost-what-they-cost.md) | done | 628fc4d |
| [01c-small-things-the-runs-met](steps/phase-26/01c-small-things-the-runs-met.md) | done | 628fc4d |
| [02-pipes-of-works-in-3d](steps/phase-26/02-pipes-of-works-in-3d.md) | pending | |
| [03-pipes-and-beams](steps/phase-26/03-pipes-and-beams.md) | pending | |
| [04-pipes-in-renders](steps/phase-26/04-pipes-in-renders.md) | pending | |
| [05-rooms-under-a-roof](steps/phase-26/05-rooms-under-a-roof.md) | pending | |
| [06-phase-end](steps/phase-26/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-26/01c-small-things-the-runs-met — done (628fc4d)
- What exists: `forms` says a page once; `draw --risers -o r.svg` writes `r-heating.svg` …; `draw --furniture` is answered; `services` points at `heat --pipes` where drains are found; `Field::told` keeps sizes of pipes off names
- Next step will use: `Works.pipes` and `pipes::tell` as they are
- Run: `bimowl draw <model> --level L01 --works --services --png`
- Open: some sizes stand outside the building, by its dimensions, where there is no room inside

### phase-26/01b-works-that-cost-what-they-cost — done (628fc4d)
- What exists: `coats` in `bimowl-changes/src/works.rs` (share of each face of each room that goes or is new); `L00 finish hall: ceiling board` in `bimowl works`; unpriced things in one line; `Loaded.along` (pieces gone with their room) as a note of `check`
- Next step will use: `Works.down/new/pipes` as before; `Works.t.layers` has faces of rooms that stand
- Run: `cargo test -p bimowl-cli --test cli a_new_ceiling`; `refit-pipes` costs 46,916 instead of a screed too many
- Decision: D-235
- Open: a drop changed by 10 mm is a new ceiling; the IFC status of rooms does not tell new ceilings

### phase-26/01a-finishes-where-one-means-them — done (628fc4d)
- What exists: `finish hall levels L00 ceiling board drop 230`, `finish house.hall floor oak` (`FinishOn`, `wear_rooms` in core `resolve/mod.rs`; `Types.rooms`)
- Next step will use: `Project::worn(room)` is what a room wears, `Project::finished()` whether any does; never look into `types.finishes` by use again
- Run: `bimowl heat <model> --pipes`: `bimowl_pipes::{seen, cover, may}` give the line that hides waste, or say that `rule room height` forbids it
- Decision: D-234
- Open: `may` counts the clear height without beams; walls of one side of a room still wear one thing

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
