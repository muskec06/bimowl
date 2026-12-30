# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-33/07-phase-end.md
**Report counter:** 5 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-30-phase-33-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32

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
| 33 | Light one can measure (files of lamps, lux from place to place, curves and colours, a lamp from a folder) | in progress |

## Phase 33

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](steps/phase-33/01-what-the-runs-met.md) | done | 5caf65e |
| [02-files-of-lamps](steps/phase-33/02-files-of-lamps.md) | done | 47ea433 |
| [03-lux-from-place-to-place](steps/phase-33/03-lux-from-place-to-place.md) | done | dac5c16 |
| [04a-curves-on-the-plan](steps/phase-33/04a-curves-on-the-plan.md) | done | b1d1f9a |
| [04b-colours-in-3d](steps/phase-33/04b-colours-in-3d.md) | done | 0a7d720 |
| [05a-a-lamp-from-a-folder](steps/phase-33/05a-a-lamp-from-a-folder.md) | done | 6e8a575 |
| [05b-glare-and-curves](steps/phase-33/05b-glare-and-curves.md) | done | 59e32fa |
| [06a-cases-with-an-answer](steps/phase-33/06a-cases-with-an-answer.md) | done | dd6c6da |
| [06b-held-against-another-program](steps/phase-33/06b-held-against-another-program.md) | done | 0ca5ae2 |
| [07-phase-end](steps/phase-33/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-33/06b-held-against-another-program — done (0ca5ae2)
- What exists: scripts/light-check.py (one room, three lamps, bimowl beside Radiance), docs/LIGHT.md with the table, docs/reports/2026-12-30-phase-33-interim-2.md
- Next step will use: `light --choose` for a new live task "an office lit from a folder"
- Run: `RADIANCE=<unpacked pyradiance>/pyradiance python3 scripts/light-check.py` (a minute)
- Decision: Radiance only as a tool beside (D-269); its wheel is loaded by hand, never by check or CI
- After it: `--choose` counts for all rooms of the name (choose.rs `hang`), met while preparing the task
- Open: glare not compared (evalglare is in the same wheel); a room with a corner or columns not compared; the owner may still try DIALux by docs/LIGHT.md

### phase-33/06a-cases-with-an-answer — done (dd6c6da)
- What exists: crates/bimowl-lux/src/tests.rs (`corner`, `a_bright_rectangle`, `a_bright_ceiling`), docs/LIGHT.md (method, cases with limits, what is left out, steps to compare)
- Next step will use: tests/fixtures/lamps, `light --points --json`
- Run: `cargo test -q -p bimowl-lux`
- Decision: only cases whose formula we wrote down ourselves; CIE 171 was not read and is not named
- Open: no case yet with walls that give back and lamps of a file together against a known answer (06b)

### phase-33/05b-glare-and-curves — done (59e32fa)
- What exists: crates/bimowl-lux/src/glare.rs (`worst`, `seen`), `Field::glare`, `light --choose … --glare 20`, crates/bimowl-photo/src/curve.rs (`svg`), `light --file x.ies -o x.svg`
- Next step will use: `Closed`, `Lamp`, `Spot`, `seen` for cases by hand; tests/fixtures/lamps
- Run: `bimowl light examples/office --choose tests/fixtures/lamps/lamps --room office --lux 500 --even 0.6 --glare 20`
- Decision: glare only where every lamp of a room has a file with a size; seats before the middle of each wall, eyes 1200 mm up; a comparison, never a check (D-009)
- Open: tried by a clean Opus on the office: right lamp in one `--choose`, but it had to type the lines, so `--glare` and the note of other levels were added after; the index of positions is from own knowledge of CIE 117

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
