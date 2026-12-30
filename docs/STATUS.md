# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-31/04b-lamps-one-sees.md
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-30-phase-31-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30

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
| 31 | Light one can plan (how bright lamps make a room, lamps in rows, lamps one knows) | in progress |

## Phase 31

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](steps/phase-31/01-what-the-runs-met.md) | done | 506f8e2 |
| [02a-how-bright](steps/phase-31/02a-how-bright.md) | done | 55357a8 |
| [02b-lamps-that-say-it](steps/phase-31/02b-lamps-that-say-it.md) | done | HASH58 |
| [03-lamps-in-rows](steps/phase-31/03-lamps-in-rows.md) | done | HASH59 |
| [04a-a-list-of-lamps](steps/phase-31/04a-a-list-of-lamps.md) | done | HASH60 |
| [04b-lamps-one-sees](steps/phase-31/04b-lamps-one-sees.md) | pending | |
| [05-phase-end](steps/phase-31/05-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-31/04a-a-list-of-lamps — done (HASH60)
- What exists: `type lamp HALO lumens 2000 watts 18 shape ring size 600` (`LAMPS`, `Lamp::{shape, size}`), `Kind::Lamp` rows in the takeoff (crates/bimowl-qto/src/lib.rs `lamps`), `bimowl_light::list`, `bimowl light --lamps [--json]`
- Plan of ceilings: `seen` (signs in their size) and a legend of types with counts; `bimowl_points::way(ring)` is how a long lamp lies; the villa has SPOT, DROP, light and cove
- Run: `bimowl light examples/villa --lamps`, `bimowl draw examples/villa --level L00 --ceilings -o c.png`
- Next step will use: `bimowl_points::{points, lamp, way}`, look `light` (glows), `lamps()` in bimowl-render/src/lamps.rs, `spots`/`hang` in render.py
- Open: a changed lamp type is no work of its own in `works`; the border light is `light` in the legend, its metres only in the list

### phase-31/03-lamps-in-rows — done (HASH59)
- What exists: `points living: SPOT x6`, `light for 300 lux` (`PointItem::Rows`, `Rows::{Count, Lux}`): crates/bimowl-points/src/rows.rs (`grid`, `Around::rows`), in the field inside a border, round the other lamps (W0575 where they meet); the light sum moved to `bimowl_points::bright` (`Shape`)
- W0604 now says the line that is enough; plan of ceilings with one chain across and one along; from IFC back as rows of so many (`in_rows` in bimowl-ifcin/src/fitted.rs)
- Run: `cargo test -p bimowl-points rows`, `cargo test -p bimowl-draw --test ceilings rows`
- Next step will use: `Types::lamps`, `Lamp` (04: shapes and a list of lamps), `Shape::takes`
- Decision: D-255
- Open: rows do not look at beams under a ceiling nor at grilles; a room with skew walls has rows along its longest edge

### phase-31/02b-lamps-that-say-it — done (HASH58)
- What exists: `type lamp SPOT lumens 600 watts 7` (`Lamp`, `Types::lamps`, names `LIGHT` and `COVE` for all others and for a metre of border), its name as a word in `points` lines (`PointItem::lamp`, `Point::lamp`, `bimowl_points::lamp`), in IFC and back (`Bimowl_Lamp`), `qto --by point`
- `bimowl light` counts them with W and W/m2 and the lit border by way of the ceiling (`used_up` = what the ceiling gives back times `used`); `rule room light min 100 for living`, W0604
- Run: `cargo test -p bimowl-light`, `cargo test -p bimowl-ifcin --test import points`
- Next step will use: `PointItem::Ceiling` (one place), `Around::middle_of` in bimowl-points, `Room::lacks` in bimowl-light
- Open: `works` does not see that only the type of a lamp changes; no price for lamps (04); no pack has a number for `rule room light`

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
