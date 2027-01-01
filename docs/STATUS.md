# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-39/03 (docs/steps/phase-39/03-the-answer-has-the-numbers.md)
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-31-phase-38-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38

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
| 39 | Fewer calls for a model (where calls go, several questions in one, numbers in the answer, doors, errors that show the line) | in progress |

## Phase 39 steps

| Step | File | Status |
| --- | --- | --- |
| 01 Where calls go | 01-where-calls-go.md | done |
| 02 Several questions in one call | 02-several-questions-one-call.md | done |
| 03 The answer has the numbers | 03-the-answer-has-the-numbers.md | pending |
| 04 Doors that find their side | 04-doors-that-find-their-side.md | pending |
| 05 Errors that show the line | 05-errors-that-show-the-line.md | pending |
| 06 Phase end | 06-phase-end.md | pending |

## Handoff notes (last 3)

### phase-39/02-several-questions-one-call — done (d23e712)
- What exists: `also.rs` (`asked`, `question`, `answer`, list `READ`), `run` beside `main`, `load::quiet`; argument `also` of `test`, `check`, `edit` in MCP
- Next step will use: `Finish` and the lines under it in `test --final`
- Run: `bimowl test examples/residential-6 --final --also "areas; show L01/door/*"`
- Decision: D-308 (only what reads can be asked so; the exit code is that of the command)
- Open: what a report refuses goes to stderr, which MCP puts at the end

### phase-39/01-where-calls-go — done (5821ea7)
- What exists: `scripts/eval-calls.py` (`walk`, kinds of calls, messages by answers they stood in), docs/EVALS.md "Where the calls go"
- Next step will use: its counts: look 1011 of 2351 calls, writing 399
- Run: `BIMOWL=target/release/bimowl python3 scripts/eval-calls.py --newest 42`
- Decision: steps on stairs and sizes left out: the newest runs hardly meet those messages
- Open: none

### phase-38/08-phase-end — done (50b3801)
- What exists: `evals/tasks/ratio-new` (reference and two runs), topic `areas` of `forms`, `clash::across` (a wall under a beam that crosses it), bays in `tell::site`, several rows of `site trees` on a side (`APART`); report docs/reports/2026-12-31-phase-38-phase-end.md
- Next step will use: the owner's choice of phase 39 (the report lists three)
- Run: `BIMOWL=target/debug/bimowl python3 scripts/eval.py ratio-new`
- Decision: D-307 (a wall that crosses under a beam is no clash)
- Open: a landing called `stairs` leaves the ratio unnoticed; no way for cars from the street to bays on the plot

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
