# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-21/03-edges-and-points
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-28-phase-20-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20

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
| 21 | Fewer looks, a house one can heat (one answer, plans left over, landings and points, U-values and limits, the ground in the IFC) | in progress |

## Phase 21

| Step | Status | Commit |
| --- | --- | --- |
| [01-one-answer](steps/phase-21/01-one-answer.md) | done | 1a76014 |
| [02-plans-left-over](steps/phase-21/02-plans-left-over.md) | done | HASH2102 |
| [03-edges-and-points](steps/phase-21/03-edges-and-points.md) | pending | |
| [04-a-house-one-can-heat](steps/phase-21/04-a-house-one-can-heat.md) | pending | |
| [05-ground-in-the-ifc](steps/phase-21/05-ground-in-the-ifc.md) | pending | |
| [06-phase-end](steps/phase-21/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-21/02-plans-left-over — done (HASH2102)
- What exists: draw/lib.rs `apart`, `axis`, `axes` (bubbles of near axes, also in sections), no size written twice between two axes, outside.rs `guards_below`, labels.rs `pieces` (texts beside furniture), section.rs `storeys`; tell.rs `rails` and columns in rooms
- Next step will use: lint/flights.rs (`flights_of`), points/lib.rs (`wet`), draw/room.rs (`rows`)
- Run: `bimowl draw tests/fixtures/flats-40 --elevation south -o /tmp/f.png`
- Decision: equal storeys share one size where each has no room for its number; the level lines say the rest
- Open: a room smaller than its name keeps it over the wall (villa.pass-up)

### phase-21/01-one-answer — done (1a76014)
- What exists: core/resolve/mod.rs `besides` (faults beside lines that cannot be read), words of points in assets/words.txt; `forms a b c`, `<command> --help`, `draw --site|--all --tell` (tell.rs `site`, `all`), `furnish --with` among several rooms, `test --final` names the rooms with sheets; eval.py `right_after`
- Next step will use: draw/lib.rs (bubbles, `annotate`), labels.rs, outside.rs, tell.rs
- Run: `bimowl draw examples/villa --all --tell`; `python3 scripts/eval.py storey-new`
- Found: a path of `fitter-new` ends 125 mm before the street; only the words said so
- Open: runs recorded before a check came have no figure for "until right" (–)

### phase-20/07-phase-end — done (11c80db)
- What exists: evals task storey-new with reference; live runs of it and of fitter-new (`opus-2`, `sonnet-2`); docs/steps/phase-21; the phase report
- Next step will use: scripts/eval.py, crates/bimowl-cli/src/main.rs (`draw --tell`, `furnish --with`), assets/words.txt, core lang errors
- Run: `python3 scripts/eval.py storey-new --verbose`
- Decision: D-206
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
