# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-27/01b-small-things-the-runs-met.md
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-26-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26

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
| 27 | Pipes one need not look for (waste in sight, pipes that stand stay, radiators, crossings) | in progress |

## Phase 27

| Step | Status | Commit |
| --- | --- | --- |
| [01a-waste-nobody-has-to-look-for](steps/phase-27/01a-waste-nobody-has-to-look-for.md) | done | 03ed58b |
| [01b-small-things-the-runs-met](steps/phase-27/01b-small-things-the-runs-met.md) | partial | 6629649 |
| [02-pipes-that-stand-stay](steps/phase-27/02-pipes-that-stand-stay.md) | pending | |
| [03-radiators-of-the-right-size](steps/phase-27/03-radiators-of-the-right-size.md) | pending | |
| [04-pipes-that-cross](steps/phase-27/04-pipes-that-cross.md) | pending | |
| [05-phase-end](steps/phase-27/05-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-27/01b-small-things-the-runs-met — partial (6629649)
- What exists: W0541 for a piece over a hole of 800 or more in the floor (`holes` in usable.rs), W0502 `it stops 40 short of …` (`short`), `Room::low`: no curtains or pictures at a wall lower than 2000 under a slope; the forms name the window of a dormer; W0584 says that `rooms` takes no `under roof`
- Next step will use: W0578 in bimowl-heat/src/limits.rs (`against`), the part "floor over air" of the envelope
- Seen: the run attic-new/sonnet-3 has a radiator over the stair, which nobody had noticed; it is never right now
- Run: `cargo test -p bimowl-lint -p bimowl-layout`
- Left: W0578 over a gap between two rooms (`rooms in` beside `space … within` axes) still asks for wool; a child's room written `as bedroom` gets a double bed

### phase-27/01a-waste-nobody-has-to-look-for — done (03ed58b)
- What exists: `covers`, `least`, `Steep.under` (all rooms) in bimowl-pipes/src/waste.rs; `heat --pipes` says `230 mm under the slab` for each level; W0592 names all ceilings at once; the note of `check` tells rooms no ceiling can hide it in apart
- Next step will use: `furnish --dressed` (bimowl-layout/src/sets.rs `dress`), W0584, W0578, W0502 in bimowl-lint
- Run: `cargo test -p bimowl-cli --test cli waste_in_sight`
- Open: which side of a new bath would drain clear of a room is not said; the radiator that goes with its room was told already (01b)

### phase-26/06-phase-end — done (dfe16d7)
- What exists: runs `refit-pipes` opus-2, sonnet-2 (clean after 28 and 105 calls) and `attic-new` opus-4, sonnet-4 (39 and 40); docs/steps/phase-27
- Next step will use: `bimowl_pipes::{seen, Seen, cover, may}`, W0592 in bimowl-pipes, the note of `check`, `heat --pipes` in bimowl-cli/src/heat.rs
- Run: `python3 scripts/eval.py refit-pipes`
- Decision: D-239
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
