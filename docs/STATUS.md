# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-35/03-steps-and-floors
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-31-phase-34-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34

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
| 35 | Quiet one can plan for (decibels of types, from room to room, steps, noisy beside quiet, the regulation) | in progress |

## Phase 35

Numbers of the regulation on noise: [steps/phase-35/numbers.md](steps/phase-35/numbers.md)

| Step | Status | Commit |
| --- | --- | --- |
| [01-decibels-of-a-type](steps/phase-35/01-decibels-of-a-type.md) | done | 10049d5 |
| [02a-from-room-to-room](steps/phase-35/02a-from-room-to-room.md) | done | a4cf196 |
| [02b-ways-round](steps/phase-35/02b-ways-round.md) | done | f1348c7 |
| [03-steps-and-floors](steps/phase-35/03-steps-and-floors.md) | pending | |
| [04-noisy-beside-quiet](steps/phase-35/04-noisy-beside-quiet.md) | pending | |
| [05-rules-and-a-list](steps/phase-35/05-rules-and-a-list.md) | pending | |
| [06-phase-end](steps/phase-35/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-35/02b-ways-round — done (f1348c7)
- What exists: crates/bimowl-sound/src/round.rs: `round(parts, &Edge)`, `Shell::{beside, over, ways}` find the edges of a wall or floor between two rooms; `Pair::{dnt, direct, by_round, left}`; docs/SOUND.md says how and how right
- Next step will use: `Sound::lnw`, `Pair::volume`, pieces of slabs between rooms (`sides[0]` below), `Shell::over` for walls under a floor
- Run: `cargo run -q -p bimowl-cli -- sound tests/fixtures/sound`
- Decision: D-282
- Open: ways by light walls are only named ("at most"); the rule on DnT,w is in 05; `corr-n` of residential-6 ends 350 mm under the slab; no measured building was compared

### phase-35/02a-from-room-to-room — done (a4cf196)
- What exists: `bimowl sound <model> [--all] [--json]`; `bimowl_sound::{pairs(p, g, t) -> Vec<Pair>, through, level}`, `Pair::{dnt, weakest, open}`; `bimowl_fire::open_between`; `Exact::{logarithm, exponential, decades}` in bimowl-math; docs/SOUND.md
- Next step will use: `Pair::parts`, `Types::{density, layers}` for mass, `bimowl_sides::pieces`; examples 2.4.1 and 2.4.2 of RR-331 are named in 02b with their numbers
- Run: `cargo run -q -p bimowl-cli -- sound tests/fixtures/sound`
- Open: ways round are not in it (02b); in examples/residential-6 the wall `corr-n` ends 350 mm under the slab, so its flats are open to the corridor

### phase-35/01-decibels-of-a-type — done (10049d5)
- What exists: `sound Rw 52 C -2 Ctr -6 [Lnw 78] by "…"` of walls, slabs, doors, windows (`Types::sound`, `Sound::{value, read, meets}`); `rule wall sound min Rw 52 with C [for] [between] [from]` (`Project::sounds`), W0613 in crate `bimowl-sound`; `AcousticRating` both ways
- `bimowl_sides::rules::{lies, faults, Fault}` and `PartRule<T: Ask>` serve fire and sound alike; `Fault::sides` are the rooms of the first
- Next step will use: `bimowl_sides::pieces` (`Piece { element, host, sides, area }`), `Types::sound`, volumes of rooms from `qto`
- Run: `cargo run -q -p bimowl-cli -- check tests/fixtures/sound`
- Decision: D-281
- Open: a wall with a door in it is judged without the door until 02; `rules tr` and `forms` say nothing of sound yet (05)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
