# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-34/06-a-file-for-others
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-31-phase-34-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33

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
| 34 | Fire one can plan for (what lies between rooms, minutes of types, compartments, ways out, the regulation) | in progress |

## Phase 34

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-lies-between](steps/phase-34/01-what-lies-between.md) | done | 8142cbf |
| [02-minutes-of-a-type](steps/phase-34/02-minutes-of-a-type.md) | done | 2f8c00f |
| [03a-compartments](steps/phase-34/03a-compartments.md) | done | c992e83 |
| [03b-compartments-sheet](steps/phase-34/03b-compartments-sheet.md) | done | 8f18aac |
| [04a-people-and-exits](steps/phase-34/04a-people-and-exits.md) | done | 71f9d4e |
| [04b-ways-out](steps/phase-34/04b-ways-out.md) | done | fdf6575 |
| [05-rules-of-the-regulation](steps/phase-34/05-rules-of-the-regulation.md) | done | da9444c |
| [06-a-file-for-others](steps/phase-34/06-a-file-for-others.md) | pending | |
| [07-phase-end](steps/phase-34/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-34/05-rules-of-the-regulation — done (da9444c)
- What exists: `rules tr` takes the limits of fire of the regulation in force (minutes by height, walls between uses, compartments, exits, protected stairs, ways); `from 21500 high` beside `from 5 storeys` (`When::high`, `model::height`); docs/RULES.md "Fire" with articles and what the text of 2028 changes; `bimowl forms fire`; `bimowl_fire::note` where no type says minutes
- Next step will use: `flow::floors`, `geom` plans of walls and doors; JuPedSim 1.4.3 installs here by pip
- Run: `cargo run -q -p bimowl-cli -- rules tr`
- Decision: D-277
- Open: hotels, schools, shops under 5 m need 60 (told in words only); the way of 15 m where there is one way only is not a rule; basements and car parks by annex 3/C are not told apart

### phase-34/04b-ways-out — done (fdf6575)
- What exists: `rule exit dead max`, `rule exit swing max`, `rule exit protected min 1 from 5 storeys` (W0612, `bimowl_fire::stairs`), `door … into outside`, `flow::floor(p, g, level)` with `dead`, `paths`, `Exit::against`, `draw --level L01 --ways` (`View::Ways`, crates/bimowl-draw/src/flow.rs, layers `A-EGRS-WAYS/EXIT`)
- Next step will use: assets/rules/tr.bimowl, docs/RULES.md, docs/steps/phase-34/numbers.md; every `rule` of fire takes `from n storeys` and `by`
- Run: `cargo run -q -p bimowl-cli -- draw examples/school --level L01 --ways -o ways.png`
- Decision: D-276
- Open: lobbies, smoke and pressed air of stairs are not looked at; doors to stairs that open against the way are not; not in `draw --all`

### phase-34/04a-people-and-exits — done (71f9d4e)
- What exists: `bimowl_lint::flow` (`floors(p, g) -> Vec<Floor>`: `outs` with `takes`/`carries`, `without`, `apart`; `faults`, `warnings` W0611), `rule exit stair|door max`, `rule exit count min 2 from 50 people`, `rule exit apart min` (`Project::exits`, `ExitRule`), `ways --people` (crates/bimowl-cli/src/exits.rs)
- Next step will use: `flow::floors`, `ways::{walk, foots}`, `bimowl_fire::compartments`; the sheet as crates/bimowl-draw/src/fire.rs
- Run: `cargo run -q -p bimowl-cli -- ways examples/school --people`
- Decision: D-275
- Open: a stair within a flat counts as the exit of its upper floor; what comes from above is not added at the doors of the ground floor; widths of doors are those of the opening

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
