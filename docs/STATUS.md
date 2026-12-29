# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-23/05b-pipes-beyond-the-plan
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-28-phase-23-interim.md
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
| [02b-plans-of-an-attic](steps/phase-23/02b-plans-of-an-attic.md) | done | 4f9ea5e |
| [02c-doors-stairs-windows](steps/phase-23/02c-doors-stairs-windows.md) | done | 5f2ea75 |
| [03-coats-under-a-slope](steps/phase-23/03-coats-under-a-slope.md) | done | be421d5 |
| [04-furniture-from-an-ifc](steps/phase-23/04-furniture-from-an-ifc.md) | done | 9f457c9 |
| [05a-pipes-for-heating](steps/phase-23/05a-pipes-for-heating.md) | done | HASH2305 |
| [05b-pipes-beyond-the-plan](steps/phase-23/05b-pipes-beyond-the-plan.md) | pending | |
| [06-phase-end](steps/phase-23/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-23/05a-pipes-for-heating — done (HASH2305)
- What exists: crate bimowl-pipes (`nets(p, g) -> Vec<Net>`: levels with branches of `Leg {a, b, watts}`, risers, `metres(level)`, `lost`; way.rs lattice and cheapest way; `size`, `name`); piece shape `boiler`; draw pipes.rs; `bimowl heat --pipes [--json]`; W0589
- Next step will use: `Net`, `OnLevel`, ifc runs.rs `axis_context`, `systems`; docs/steps/phase-23/05b
- Run: `cargo run -q -p bimowl-cli -- heat examples/villa --pipes` and `draw examples/villa --level L00 --services`
- Decision: D-224; a residential building of 100 radiators is laid in 0.1 s
- Open: a place without a `space` lets no pipe through (told as W0589); only lines square to the axes; one boiler feeds a home, a second one nothing

### phase-23/04-furniture-from-an-ifc — done (9f457c9)
- What exists: ifcin import.rs `piece`, `rain`, `part`; recover.rs `drains`, `Rooms`; solid.rs `round` (box of any body); core `PiecePlace::Free(Spot)`; geom furniture.rs `set` (places all pieces, ours and read ones), `under_slope`; piece shape `box`
- In the IFC: a piece stands by its own placement (middle of its back, front along Y) with `Bimowl_Piece` (shape, sizes) on its type; gutters and downpipes have an `Axis` line, and their side as description
- Next step will use: `type pipe`, bimowl-heat, `Rooms`; docs/steps/phase-23/05
- Run: `cargo test -q -p bimowl-ifcin --test import`
- Decision: D-223; villa 72 pieces and 3 drains written, read and written again are the same
- Also mended: a lamp in an attic hung in the air, its cord now goes up to the slope
- Open: sockets, lights and what rooms wear are not read back; maker and price of a product neither; a room under a slope is read as high as on the average

### phase-23/03-coats-under-a-slope — done (be421d5)
- What exists: geom lining.rs (`Geometry::lining(p, i)` → `Lining`: ceiling faces, wall `Sheet`s, `over`, `around`, `foot`), used by finishes.rs `coats`, layers.rs `ceilings`, qto, IFC, sections and room drawings; `Geometry.lids`: roofs of dormers
- Next step will use: bimowl-ifcin import.rs; docs/steps/phase-23/04
- Run: `cargo test -q -p bimowl-geom -p bimowl-qto`
- Decision: D-222; areas by hand in qto tests, the IFC kernel measures the same ceiling
- Also mended: a camera under a slope comes forward, no ceiling lamps under one, knee walls under a gable are cut in plans, no spikes in room views at a ridge; gallery/attic is new
- Open: sides of skylights and the ledge before a dormer's front are not counted; a flat ceiling under a slope is not possible

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
