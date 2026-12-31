# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-34/01-what-lies-between.md
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-31-phase-33-phase-end.md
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
| [01-what-lies-between](steps/phase-34/01-what-lies-between.md) | pending | |
| [02-minutes-of-a-type](steps/phase-34/02-minutes-of-a-type.md) | pending | |
| [03-compartments](steps/phase-34/03-compartments.md) | pending | |
| [04-ways-out](steps/phase-34/04-ways-out.md) | pending | |
| [05-rules-of-the-regulation](steps/phase-34/05-rules-of-the-regulation.md) | pending | |
| [06-a-file-for-others](steps/phase-34/06-a-file-for-others.md) | pending | |
| [07-phase-end](steps/phase-34/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-33/07b-phase-end — done (bcd8104)
- What exists: docs/reports/2026-12-31-phase-33-phase-end.md, steps of phase 34, docs/steps/phase-34/numbers.md: what the regulation of 27.11.2026 says, with articles, read in the gazette
- Next step will use: `rooms`, `walls`, `plates` of crates/bimowl-heat/src/lib.rs as a pattern, `bimowl_homes::homes`
- Run: `python3 scripts/progress.py`
- Open: files of lamps of makers from the owner; glare against another program; the regulation of 2007 is read only in annex 5/B and article 41

### phase-33/07a-an-office-from-a-folder — done (bdf1c5c)
- What exists: `bimowl light <m> --choose <folder> [--write]` for the whole building by its rules (crates/bimowl-cli/src/choose.rs `building`), `rule room light glare max` (W0608, crates/bimowl-lux/src/lib.rs `warnings`), `points L01/meeting`, `Project::most`, task evals/tasks/office-lit with 5 runs
- Next step will use: `light --choose`, evals/runs/office-lit
- Run: `python3 scripts/eval.py office-lit`
- Decision: D-270 (light by places), D-271 (all rooms in one go; tenths of glare count)
- Open: both second runs right, but 38 and 35 calls where 25 are allowed; a row that leaves a place out at a stair is not told; the least watts win even by 4 W with 21 lamps more (the next lamp is told); `for … lux` still counts by lumens; `help lamp`

### phase-33/06b-held-against-another-program — done (0ca5ae2)
- What exists: scripts/light-check.py (one room, three lamps, bimowl beside Radiance), docs/LIGHT.md with the table, docs/reports/2026-12-30-phase-33-interim-2.md
- Next step will use: `light --choose` for a new live task "an office lit from a folder"
- Run: `RADIANCE=<unpacked pyradiance>/pyradiance python3 scripts/light-check.py` (a minute)
- Decision: Radiance only as a tool beside (D-269); its wheel is loaded by hand, never by check or CI
- After it: `--choose` counts for all rooms of the name (choose.rs `hang`), met while preparing the task
- Open: glare not compared (evalglare is in the same wheel); a room with a corner or columns not compared; the owner may still try DIALux by docs/LIGHT.md

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
