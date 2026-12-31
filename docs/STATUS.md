# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-36/06-phase-end
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-31-phase-36-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35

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
| 33 | Light one can measure (files of lamps, lux from place to place, curves and colours, a lamp from a folder) | done |
| 34 | Fire one can plan for (what lies between rooms, minutes of types, compartments, ways out, the regulation) | done |
| 35 | Quiet one can plan for (decibels of types, from room to room, steps, noisy beside quiet, the regulation) | done |
| 36 | Warmth one can count (damp inside a wall, what a year needs, files for EnergyPlus and gbXML, what a certificate asks) | in progress |

## Phase 36

| Step | Status | Commit |
| --- | --- | --- |
| [01-damp-in-a-wall](steps/phase-36/01-damp-in-a-wall.md) | done | HASH99 |
| [02-what-a-year-needs](steps/phase-36/02-what-a-year-needs.md) | done | HASH100 |
| [03-a-file-for-energyplus](steps/phase-36/03-a-file-for-energyplus.md) | done | HASH101 |
| [04-gbxml](steps/phase-36/04-gbxml.md) | done | HASH102 |
| [05-what-a-certificate-asks](steps/phase-36/05-what-a-certificate-asks.md) | done | HASH103 |
| [06-phase-end](steps/phase-36/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-36/05-what-a-certificate-asks — done (HASH103)
- What exists: `bimowl_heat::{areas, looks, compass}` (`Areas{heated,volume,storeys,sides}`), `heat --areas [--csv|--json]` in `crates/bimowl-cli/src/areas.rs`: heated area, volume, A/V, envelope by eighth of the compass, U, g, layers, each with `from`; what the model could say and does not; what it never says
- Next step will use: live task `house-warm` (start evals/start/house-cold)
- Run: `bimowl heat examples/villa --areas`
- Decision: D-290
- Open: the handbook of BEP-TR could not be opened; no certifier has tried the table
- Open: a room counts its whole outline times the whole storey as air in `heat --rooms` and `--year`, about a quarter too much

### phase-36/04-gbxml — done (HASH102)
- What exists: `bimowl_energy::gbxml::write` (6.01), `heat --gbxml`; a face between two rooms once, with both
- Tried: all examples hold against the schemas 6.01 and 8.01; outer walls add up to `bimowl heat` within 1 to 5 % (middle lines against outer faces)
- Next step will use: `bimowl_energy::Model` or `bimowl_heat::envelope` with `Line::each` (element, room, m2) for areas by direction
- Run: `bimowl heat examples/villa --gbxml /tmp/villa.xml`
- Open: no program of others has read the file yet, only the schema

### phase-36/03-a-file-for-energyplus — done (HASH101)
- What exists: `crates/bimowl-energy` (`model` → `Model{zones,surfaces,makes}`, `idf::write` for 24.2), `bimowl_sides::faces` (every face between rooms with its corners), `heat --idf`
- Tried in EnergyPlus here: house, villa, office, residential-6 and bend without a severe error; docs/HEAT.md has its yearly heat beside ours
- Found: without sun both agree within 4 % where walls are insulated; where the sun is strong ours is up to 1.8 times too much, as sun on walls and roofs is left out and trees and curtains are assumed
- Run: `cargo test -p bimowl-energy`; `bimowl heat examples/house --idf /tmp/house.idf`
- Decision: D-289
- Open: sun on opaque walls and roofs in `heat --year`; skylights, balconies as shade and neighbours in the file

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
