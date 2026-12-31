# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-34/07c-phase-end
**Report counter:** 6 completed steps (interim report at 4; phase report at phase end)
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
| [06a-people-one-by-one](steps/phase-34/06a-people-one-by-one.md) | done | 9dff778 |
| [06b-a-file-for-fires](steps/phase-34/06b-a-file-for-fires.md) | done | 809bad9 |
| [07a-flats-made-safe](steps/phase-34/07a-flats-made-safe.md) | done | 0c28081 |
| [07b-hatches-that-hold](steps/phase-34/07b-hatches-that-hold.md) | done | 2401b3d |
| [07c-phase-end](steps/phase-34/07c-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-34/07b-hatches-that-hold — done (2401b3d)
- What exists: `type door H50 size 500x900 sill 900 [fire EI 60 by "…"]` is a hatch: over 300 mm from the floor no way for people (`Project::hatch`), at its sill in plan, 3D, IFC both ways and the list of doors, shut in the file for FDS; `between home, lobby and others` (`FireRule.between: Option<[Vec<String>; 2]>`); the sheet of fire seats its minutes after the names of rooms (`fire::draw` lines, `fire::words`)
- Next step will use: docs/steps/phase-34/07c-phase-end.md, docs/reports/TEMPLATE.md; steps of phase 35 are written
- Run: `cargo run -q -p bimowl-cli -- draw examples/residential-6 --lists -o /tmp/lists`
- Decision: D-280
- Open: a sample price book asks as much for a hatch as for a door (each map counts by itself); the sheet of fire takes 1:200 where the plan alone has 1:100

### phase-34/07a-flats-made-safe — done (0c28081)
- What exists: live task `residential-safe` (opus clean in 30 calls; sonnet met the brief too, but in 34 calls where 30 are allowed: a fail); `Why::Low`: a wall that leaves more than 60 mm under the slab with no beam on it joins rooms (our own office had one of 220 mm); a room drawn round the rooms of one home is of it (`Names::of(p, g, homes)`), so inner walls are not `home and others`; steps of phase 35 with numbers of the regulation on noise
- Next step will use: docs/steps/phase-34/07b-hatches-that-hold.md, `type door`, `flow.rs`, W0543
- Run: `python3 scripts/eval.py residential-safe`
- Open: hatches that hold (07b); table 3.5 of the regulation on noise as changed in 2018 is not read; the hint of C0001 still offers `height` without saying that fire needs the rest closed

### phase-34/06b-a-file-for-fires — done (809bad9)
- What exists: `fire <model> --fds <file> [--level L00] [--cell 200]` (crate bimowl-fds: `file(p, g, level, cell, name)`), docs/FIRE.md; a lamp on another drive of Windows is found (`choose::way`, `files::join`; `binaries` had failed there)
- Next step will use: docs/steps/phase-34/07a-flats-made-safe.md, scripts/eval-live.py, D-261 for phase 35 (sound)
- Run: `cargo run -q -p bimowl-cli -- fire examples/school --fds /tmp/school.fds --level L00`
- Decision: D-279
- Open: no file was run in FDS (not to be had here: not on PyPI, conda-forge or apt)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
