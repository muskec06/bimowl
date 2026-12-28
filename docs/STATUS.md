# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-20/07-phase-end
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-28-phase-20-interim-2.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19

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
| 20 | Fewer rounds, sheets for the site (say it once, see what one has drawn, plans with gardens, sheets for fitters, works to the end, guards of flights) | in progress |

## Phase 20

| Step | Status | Commit |
| --- | --- | --- |
| [01-say-it-once](steps/phase-20/01-say-it-once.md) | done | 58fab61 |
| [02a-see-what-one-has-drawn](steps/phase-20/02a-see-what-one-has-drawn.md) | done | ec2f325 |
| [02b-a-sheet-in-words](steps/phase-20/02b-a-sheet-in-words.md) | done | 2d4c3b9 |
| [03-plans-with-gardens](steps/phase-20/03-plans-with-gardens.md) | done | 5f9f572 |
| [04a-sizes-for-fitters](steps/phase-20/04a-sizes-for-fitters.md) | done | 289adc2 |
| [04b-points-for-fitters](steps/phase-20/04b-points-for-fitters.md) | done | 9f3b321 |
| [05a-works-to-the-end](steps/phase-20/05a-works-to-the-end.md) | done | 852f56a |
| [05b-ifc-read-in](steps/phase-20/05b-ifc-read-in.md) | done | c954588 |
| [06a-quick-checks](steps/phase-20/06a-quick-checks.md) | done | 33aba5f |
| [06b-guards-of-flights](steps/phase-20/06b-guards-of-flights.md) | done | HASH2006B |
| [07-phase-end](steps/phase-20/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-20/06b-guards-of-flights — done (HASH2006B)
- What exists: `stair … railing R11 [left|right|both]`, ramps too: `Clause::Guard`, core/resolve/flights.rs (`guards`, `settle`), `Railing.foot`; geom `climbing`; lint/flights.rs (W0577); ifcin `climbing`, `round_strip`; draw `hidden` (walls of two storeys hide a guard together)
- Next step will use: scripts/eval.py, the tasks of evals/ (`fitter-new`), docs/PROJECT.md §5
- Run: `bimowl draw examples/office --section S1`; `cargo test -p bimowl-lint a_flight_has_a_guard`
- Decision: D-205 (without a side: the well side of a stair that turns, else both)
- All examples have their guards; every stair of theirs was open along its well before. 4 recorded runs that passed now miss W0577 and say so in their record; the budgets of residential-6 and round-tower went up by 1 % and 0.1 % for the guards
- Open: the side of a landing is not looked at; fixtures guggenheim and savoye keep their open sides; two rails stand side by side where the flights touch

### phase-20/06a-quick-checks — done (33aba5f)
- What exists: structure/loads.rs (`Alike`: storeys alike share where the pieces of a floor go), lint/street.rs (`shut`, stops when every door is reached), access.rs (`runs`, `fill`), rooms.rs (`Plan::new` with the storey before), `Track::places`, words.rs (`ROWS`)
- Found: loads were found piece by piece on each storey, and the street was walked over the whole plot; the same machine: tower-30 0.77 → 0.42 s, flats-40 1.24 → 0.99 s, output of `check --all` and `structure` of 33 models unchanged
- Page: the crates `check` runs in are built for speed (bimowl.wasm 1.94 → 2.15 MB gzipped); warnings after an edit of flats-40 2.2 → 1.3–1.5 s
- Run: `python3 scripts/readme-numbers.py --times`; `NODE_PATH=$(npm root -g) node scripts/page-times.mjs`
- Open: the goals (0.3 s, 1 s) are not reached; what is left is spread thin (raster of each storey, ways past furniture, options resolved again), the next big gain would be threads

### phase-20/05b-ifc-read-in — done (c954588)
- What exists: ifcin/solid.rs (`pieces`, `under_plane`), ifcin/ground.rs (`around`), ifcin/import.rs (`operation`), `Frame::leaves`, geom/doors.rs (`swing` in leaning walls), geom/terraces.rs (`standing`), `preview x.ifc --site`
- Next step will use: `ElementData::Stair` / `Ramp`, `geom::railing`, lint/falls.rs (W0572)
- Run: `cargo test -q -p bimowl-ifcin`
- Decision: a file without ground shows what stands of its terraces, no ground made up
- Open: the look of a glazed door is not read (it is brown in a picture); ground and paving are not in the IFC

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
