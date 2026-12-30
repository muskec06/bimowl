# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-33/06-tried-against-others.md
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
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
| [01-what-the-runs-met](steps/phase-33/01-what-the-runs-met.md) | done | HASH69 |
| [02-files-of-lamps](steps/phase-33/02-files-of-lamps.md) | done | HASH70 |
| [03-lux-from-place-to-place](steps/phase-33/03-lux-from-place-to-place.md) | done | HASH71 |
| [04a-curves-on-the-plan](steps/phase-33/04a-curves-on-the-plan.md) | done | HASH72 |
| [04b-colours-in-3d](steps/phase-33/04b-colours-in-3d.md) | done | HASH73 |
| [05a-a-lamp-from-a-folder](steps/phase-33/05a-a-lamp-from-a-folder.md) | done | HASH74 |
| [05b-glare-and-curves](steps/phase-33/05b-glare-and-curves.md) | done | HASH75 |
| [06-tried-against-others](steps/phase-33/06-tried-against-others.md) | pending | |
| [07-phase-end](steps/phase-33/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-33/05b-glare-and-curves — done (HASH75)
- What exists: crates/bimowl-lux/src/glare.rs (`worst`, `seen`), `Field::glare`, `light --choose … --glare 20`, crates/bimowl-photo/src/curve.rs (`svg`), `light --file x.ies -o x.svg`
- Next step will use: `Closed`, `Lamp`, `Spot`, `seen` for cases by hand; tests/fixtures/lamps
- Run: `bimowl light examples/office --choose tests/fixtures/lamps/lamps --room office --lux 500 --even 0.6 --glare 20`
- Decision: glare only where every lamp of a room has a file with a size; seats before the middle of each wall, eyes 1200 mm up; a comparison, never a check (D-009)
- Open: tried by a clean Opus on the office: right lamp in one `--choose`, but it had to type the lines, so `--glare` and the note of other levels were added after; the index of positions is from own knowledge of CIE 117

### phase-33/05a-a-lamp-from-a-folder — done (HASH74)
- What exists: crates/bimowl-cli/src/choose.rs (`run(&Wish)`, `Place::best`), `light <model> --choose <folder> --room <room> --lux <n> [--even] [--write]`
- Next step will use: `Place::hang` (a room with rows of a lamp: `Try { count, watts, field }`), `bimowl_lux::back::Closed`
- Run: `bimowl light examples/office --choose tests/fixtures/lamps/lamps --room office --lux 500 --even 0.6`
- Decision: a room is named by its name, the last word of it, or its use if only one room has that; counts are tried one by one from 0.93 of what the mean needs (D-268)
- Open: rows are what `points` makes, no other pattern; dimming is not counted; the room is taken without furniture

### phase-33/04b-colours-in-3d — done (HASH73)
- What exists: crates/bimowl-glb/src/lux.rs (`write`, `STEPS`), `build --glb x.glb --lux`; web: `Light` beside `Pipes`, `#lux=1`, a scale, a room that says its lux; viewer-check `--only light`
- Next step will use: `bimowl_lux::fields`, `bimowl_photo::Photo`, `points … for … lux` in crates/bimowl-points/src/rows.rs
- Run: `bimowl build examples/villa --no-ifc --glb light.glb --lux`
- Decision: the steps are 0, 50, 100, 200, 300, 500, 750, 1000 lux for all models, so that two can be compared
- Open: the sheets are seen through all that is above them, so a building of many levels is looked at level by level; before and works have no colours of their own

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
