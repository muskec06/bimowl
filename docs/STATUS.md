# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-43/04 (docs/steps/phase-43/04-the-sheet-of-daylight.md)
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2027-01-01-phase-42-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42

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
| 36 | Warmth one can count (damp inside a wall, what a year needs, files for EnergyPlus and gbXML, what a certificate asks) | done |
| 37 | Pipes one can run (pressure and pumps, cooling, tanks and boiler, warm floors, a file for EPANET) | done |
| 38 | Drawings a permit asks (areas, the floor ratio, shares, a sheet, walls at 1:20, earth, cars and trees) | done |
| 39 | Fewer calls for a model (where calls go, several questions in one, numbers in the answer, doors, errors that show the line) | done |
| 40 | Air one can bring in (what it takes, a unit that gets heat back, ways of supply, sheets and IFC, the fan) | done |
| 41 | Cars that reach their bays (a way, slopes, turning, a sheet) | done |
| 42 | Ways without steps (on wheels to every room, room to turn, slopes for people, lifts and bays, a sheet) | done |
| 43 | Daylight one can measure (the sky through a window, light thrown back, hours of sun, a sheet, lamps by day) | in progress |

## Phase 43 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the access runs met | 00-what-the-access-runs-met.md | done |
| 01 The sky through a window | 01-sky-through-a-window.md | done |
| 02 Light thrown back | 02-light-thrown-back.md | done |
| 03 Hours of sun | 03-hours-of-sun.md | done |
| 04 The sheet of daylight | 04-daylight-on-a-sheet.md | pending |
| 05 Lamps by day | 05-lamps-by-day.md | pending |
| 06 Phase end | 06-phase-end.md | pending |

## Handoff notes (last 3)

### phase-43/03-hours-of-sun — done (HASH155)
- What exists: `homes::sun::{looks, Shade::eyes/open/sun, Sun{hours, faces, when, by}}`, `bimowl_day::sun::{rooms, grounds, warnings}`, `light --sun [room] [--on 03-21,06-21] [--json]`, `rule room sun min 2 on 03-21 for living` (`Rule.on`), W0633
- Next step will use: `bimowl_day::days`, crates/bimowl-draw/src/lux.rs and crates/bimowl-glb/src/lux.rs
- Run: `bimowl light examples/villa --sun living --on 03-21`
- Decision: D-327; `homes --sun` tells the same numbers as before
- Open: no trees, no railings; report docs/reports/2027-01-01-phase-43-interim-1.md

### phase-43/02-light-thrown-back — done (HASH154)
- What exists: `Closed::open`/`spots` (bimowl-lux back.rs: light from outside goes round), `bimowl_day::{View, Pane::throws}`, `homes::sun::Near::under`, `rule room daylight min 2 [for living]`, W0632 with m2 of glass to add (`bimowl_day::warnings`)
- Next step will use: `bimowl_homes::sun` (`day`, `hours`, `Block`), the pseudo-homes of `bimowl_day::days`
- Run: `bimowl light examples/house --day living`; `RADIANCE=… python3 scripts/day-check.py [--black]`
- Decision: D-326
- Open: under a deep roof 10 % too bright (the ground there counts as open); large glass houses take seconds (podium-tower about 5 s)

### phase-43/01-sky-through-a-window — done (HASH153)
- What exists: crate `bimowl-day` (`days(p, g, wanted) -> Vec<Day>`, `Pane::gives`), `light --day [room] [--json]`, `homes::sun::Shade`/`Near` (what stands in the way), `Light.wide|item|whole|deep`, `bimowl_lux::places`, scripts/day-check.py against Radiance (means within 6 %)
- Next step will use: `Closed` of bimowl-lux back.rs with what falls through the windows; `rule room daylight`
- Run: `bimowl light examples/villa --day living`
- Decision: D-325
- Open: tower-30 takes long in a debug build (half a minute); every pane is a flat rectangle

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
