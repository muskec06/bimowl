# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-46/04 (docs/steps/phase-46/04-phase-end.md)
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2027-01-01-phase-46-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45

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
| 43 | Daylight one can measure (the sky through a window, light thrown back, hours of sun, a sheet, lamps by day) | done |
| 44 | Carbon one can count (a book of values, what a year gives off, two ways to build, a limit and a sheet) | done |
| 45 | Timber one can build (what carries is told, walls that carry, sizes, drawings and an example) | done |
| 46 | Facades, stairs and gardens one can show (studs in every sum, boards and seams, stairs with a material, hedges and furniture outside) | in progress |

## Phase 46 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the runs met | 00-what-the-runs-met.md | done |
| 01 Facades in detail | 01-facades-in-detail.md | done |
| 02 Stairs one can build | 02-stairs-one-can-build.md | done |
| 03a Hedges, fences, beds | 03a-hedges-fences-beds.md | done |
| 03b Furniture outdoors | 03b-furniture-outdoors.md | done |
| 04 Phase end | 04-phase-end.md | pending |

## Handoff notes (last 3)

### phase-46/03b-furniture-outdoors — done (HASH177)
- What exists: `site paving … as patio` is a region; a `space terrace|garden|patio|court` beside all floors stands on the paving or ground there (`furniture::in_garden`, `site::surface`), its pieces too, no W0507, no m2 in `areas`, no screed in `cost`, drawn on layer L-FURN under the sizes (`furniture::garden`); pieces `lounger`, `parasol` (over a table), `bench`; villa with a table, loungers by the pool, timber house with a bench on its veranda
- Next step will use: docs/steps/phase-46/04-phase-end.md; frozen binary for live runs
- Run: `bimowl render examples/villa --shot pool --draft`
- Decision: D-340
- Open: `layout` does not furnish terraces; on ground that falls a room of the garden is level; paving is not read back from IFC, so what stood on it then stands on its level

### phase-46/03a-hedges-fences-beds — done (HASH175)
- What exists: `site hedge|fence|bed <side> [gap … [from house]] [at … length …] [gate …]` (`model::Edging`, `geom::borders`: `parts`, `shut`, `blocks`, `sprigs`), open where paving goes through, on falling ground, on the site plan, in `tell`, `stats`, `qto`, `cost` (`map … hedge`), IFC and back, leaves in `render`; W0636 no way in, W0635 counts hedges; a shot `at` a point beside all floors is one from outside (`shots::outside`); a path up to the street no longer closes the holes of pools and floors in the ground
- Next step will use: `Site.patches`, `patch_top`, `PIECES` (core types.rs), W0507 in lint
- Run: `bimowl render examples/villa --shot garden --draft`
- Decision: D-339
- Open: a gate is an opening without a leaf; a hedge through a tree or a street's corner is not told

### phase-46/02-stairs-one-can-build — done (HASH174)
- What exists: `type stair OAK material oak strings steel steps open` or `… material concrete thickness 150`, `stair OAK within …` (`model::StairType`, `geom::steps::made`: parts of treads, boards, strings or a leaning slab); volume, weight, IfcStairType with `Bimowl_Stair` and back, sections (`draw::strings::outline`: only lines around what lies together), headroom counts the slab; a file's ids with `\` on Windows
- Next step will use: `model::site` (`Trees`, `Patch`), `geom::site::site` (bodies by name)
- Run: `bimowl render examples/timber-house --shot stairs --draft`
- Decision: D-337, D-338
- Open: the volume of a stair is one sum under its material, also if its strings are of another; elevations show treads, not strings; the plain IFC has the steps, `--detail high` the whole body

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
