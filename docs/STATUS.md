# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-23/02c-doors-stairs-windows
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-28-phase-22-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22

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
| 23 | What one sees (elevations that hide, plans and coats of attics, furniture from an IFC, pipes for heating) | in progress |

## Phase 23

| Step | Status | Commit |
| --- | --- | --- |
| [01-elevations-that-hide](steps/phase-23/01-elevations-that-hide.md) | done | 13831ae |
| [02a-what-the-runs-met](steps/phase-23/02a-what-the-runs-met.md) | done | cf938e7 |
| [02b-plans-of-an-attic](steps/phase-23/02b-plans-of-an-attic.md) | done | HASH2302B |
| [02c-doors-stairs-windows](steps/phase-23/02c-doors-stairs-windows.md) | pending | |
| [03-coats-under-a-slope](steps/phase-23/03-coats-under-a-slope.md) | pending | |
| [04-furniture-from-an-ifc](steps/phase-23/04-furniture-from-an-ifc.md) | pending | |
| [05-pipes-for-heating](steps/phase-23/05-pipes-for-heating.md) | pending | |
| [06-phase-end](steps/phase-23/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-23/02b-plans-of-an-attic — done (HASH2302B)
- What exists: draw lib.rs `knee` and `LOW` (walls under a roof lower than the cut are cut, whole where 500 high everywhere), geom `Face::strip`, `Item::over(q)`, layers of pitched walls (geom `Item::layers`, section.rs), room.rs head from the room itself and the window of a dormer, `Room.top` (`1200 to 3920 high`)
- Next step will use: usable.rs, falls.rs, lint tests; docs/steps/phase-23/02c
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/dormers --level L01 --png -o attic.png`
- Decision: the plan steps down for knee walls instead of drawing them from above; a room's area over 1.80 m has a line of its own
- Open: coplanar walls keep the line between them in elevations; ends of layered walls at a corner are not mitred

### phase-23/02a-what-the-runs-met — done (cf938e7)
- What exists: W0586 (lint fit.rs `sunk`), W0541 for pieces through a slope (usable.rs `slope`), `radiator under <dormer>.window` from the room below (resolve/furnish.rs, geom furniture.rs `under`), `Trial::heated` (radiators stay where they are while `furnish` tries), errors of `dormer … at B+1300` and `between` that name `offset`
- Next step will use: draw lib.rs (plan of walls), section.rs `Plane`, geom `Item::pitched`, `Roof::whole`, `Item::top`
- Run: `cargo test -p bimowl-cli --test dormers --test snags`
- Decision: a wc under 5 m2 is for one at a time, whatever `--for` says
- Open: doors towards stairs, furniture before deep windows, the level of a roof in FORMS are 02c; attic-new/opus-1 loses its place in replay (its `furnish --write` now writes fewer lines)

### phase-23/01-elevations-that-hide — done (13831ae)
- What exists: draw `hide.rs` (`Side`: a flat piece with its depth, `Sides::free(of, line, far)`: the parts of a line nothing hides), section.rs `Plane::sides` (pieces of upright, leaning and pitched bodies), `facade` draws polygons where all is seen and lines where not
- Next step will use: resolve/dormers.rs (`at`, `offset`), furnish.rs (`Under`), lint usable.rs and fit.rs, cli `furnish`
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/dormers --elevation south --png -o south.png`
- Decision: D-219
- Open: walls that lie in one face keep the line between them; through an open arcade nothing behind it is shown; sections still show whole outlines behind their cut

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
