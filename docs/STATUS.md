# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-30/04c-a-strip-that-hides.md
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-30-phase-30-interim.md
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
| [01-what-the-runs-met](steps/phase-30/01-what-the-runs-met.md) | done | fa5c5c2 |
| [02-what-hangs-over-a-room](steps/phase-30/02-what-hangs-over-a-room.md) | done | a60d7e1 |
| [03-the-plan-of-ceilings](steps/phase-30/03-the-plan-of-ceilings.md) | done | 59c8d77 |
| [04a-a-border](steps/phase-30/04a-a-border.md) | done | 33a88ee |
| [04b-light-and-pictures](steps/phase-30/04b-light-and-pictures.md) | done | HASH53 |
| [04c-a-strip-that-hides](steps/phase-30/04c-a-strip-that-hides.md) | pending | |
| [05-phase-end](steps/phase-30/05-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-30/04b-light-and-pictures — done (HASH53)
- What exists: `border … cove` (`Border::cove`), field over a trough, lip and strip of light (`layers::Edge`, `border` in bimowl-geom/src/layers.rs), the point `<room>.cove` (bimowl-points/src/own.rs), `light-strip` in the takeoff, read back from IFC
- The living room of the villa has one, as low as its beam; W0526 looks at the border for doors and windows and lets a beam pass that is no lower
- Next step will use: `split` and `Edge`; `over_of` in bimowl-ceilings, `steep`, `seen`, `loose` in bimowl-pipes/src/waste.rs, which compare with `drop` alone
- Run: `cargo test -p bimowl-geom border`, `bimowl render examples/villa --shot lounge`
- Decision: no body for the strip in IFC, its light is a fixture there as all points are
- Open: a price for `light-strip` in the lists of the examples

### phase-30/04a-a-border — done (33a88ee)
- What exists: `finish … ceiling board drop 100 border 600 drop 300` (`Border` in bimowl-core, `layers::border`, `layers::split`, `poly::inset` in bimowl-geom), W0600; read back from IFC (`border` in bimowl-ifcin/src/worn.rs)
- One Part with two solids: the field first, then the band round it, as deep as the edge is high; the takeoff adds that edge
- Next step will use: `layers::border` (ring, height, height of the edge) for a strip of light along the ring
- Run: `cargo test -p bimowl-geom border`, `cargo test -p bimowl-draw --test ceilings`
- Decision: the band is measured from the faces of the walls, also where the room is drawn to the axes (D-252)
- Open: a border on some sides only; the drop that hides ducts looks at the field, not at the band

### phase-30/03-the-plan-of-ceilings — done (59c8d77)
- What exists: `draw --ceilings` (crates/bimowl-draw/src/ceilings.rs: `draw`, `tags`, `told`, `levels`), `For::Ceilings`, `View::Ceilings`, kind 15 in the set; sheets of the villa, the office and residential-6 looked at
- Found on the way: the grille of extract hung on the light, so it is 400 mm beside it (`above` in bimowl-air); the row under a plan could push it to a smaller scale after its words had their places (`--power` too)
- Next step will use: `layers::ceilings` in bimowl-geom, `edges` and `all` of ceilings.rs, `Over` of bimowl-ceilings
- Run: `cargo test -p bimowl-draw --test ceilings`, `bimowl draw examples/office --level L01 --ceilings -o a.svg`
- Decision: the set has it only where a `finish … ceiling` or a `points` line is written, as every room has a usual light
- Open: patterns of tiles or boards on ceilings; lights in rows are not placed by themselves

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
