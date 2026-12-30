# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-31/03-lamps-in-rows.md
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-30-phase-30-phase-end.md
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
| [02b-lamps-that-say-it](steps/phase-31/02b-lamps-that-say-it.md) | done | bea0b03 |
| [03-lamps-in-rows](steps/phase-31/03-lamps-in-rows.md) | pending | |
| [04-lamps-one-knows](steps/phase-31/04-lamps-one-knows.md) | pending | |
| [05-phase-end](steps/phase-31/05-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-31/02b-lamps-that-say-it — done (bea0b03)
- What exists: `type lamp SPOT lumens 600 watts 7` (`Lamp`, `Types::lamps`, names `LIGHT` and `COVE` for all others and for a metre of border), its name as a word in `points` lines (`PointItem::lamp`, `Point::lamp`, `bimowl_points::lamp`), in IFC and back (`Bimowl_Lamp`), `qto --by point`
- `bimowl light` counts them with W and W/m2 and the lit border by way of the ceiling (`used_up` = what the ceiling gives back times `used`); `rule room light min 100 for living`, W0604
- Run: `cargo test -p bimowl-light`, `cargo test -p bimowl-ifcin --test import points`
- Next step will use: `PointItem::Ceiling` (one place), `Around::middle_of` in bimowl-points, `Room::lacks` in bimowl-light
- Open: `works` does not see that only the type of a lamp changes; no price for lamps (04); no pack has a number for `rule room light`

### phase-31/02a-how-bright — done (55357a8)
- What exists: crate `bimowl-light` (`rooms`, `Room::{lux, takes}`, `used`, `gives_back`), `bimowl light <model> [--lux 300] [--json]` (crates/bimowl-cli/src/light.rs)
- Three surfaces that give light to one another instead of a table of a handbook; an office agrees with a count apart from it (28.1 lx)
- Seen: one light of 1500 lm in each room leaves the living room of the villa at 30 lx and the office at 21
- Run: `bimowl light examples/villa --lux 100`, `cargo test -p bimowl-light`
- Next step will use: `count` and `USUAL` in bimowl-light, `PointItem::Ceiling` in bimowl-core/src/model/points.rs, points in bimowl-ifc and bimowl-ifcin
- Open: lit borders, floor lamps and rooms under a slope (measured under a flat ceiling)

### phase-31/01-what-the-runs-met — done (506f8e2)
- What exists: `bimowl furnish <model> <bath> --pipes` (crates/bimowl-cli/src/shafts.rs, `bimowl_layout::layouts`): the layout whose waste hangs least low, compared with what stands, and the rooms no layout is enough for; MCP argument `pipes`
- `heat --pipes` names the four farthest pieces of waste; `forms ceilings` leads to `interiors`; the hint of a room that may not lose enough names the command
- Seen: the shower room Sonnet tried 50 times by hand has 32 layouts, 300 to 340 mm, where 150 are free: said in 0.8 s
- Not done: the edge of a strip without light stays measured to the axes, as the ceiling of a room is
- Run: `bimowl furnish evals/tasks/house-ceilings/start house.shower --pipes`
- Next step will use: `ElementData::Point`, `points` of the model (bimowl-points), looks of ceilings and walls (bimowl-finish)
- Open: it does not look for a place for a new shaft; pieces with sizes of their own are taken with the usual size

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
