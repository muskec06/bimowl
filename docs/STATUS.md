# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-20/02-see-what-one-has-drawn
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-27-phase-19-phase-end.md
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
| [01-say-it-once](steps/phase-20/01-say-it-once.md) | done | HASH2001 |
| [02-see-what-one-has-drawn](steps/phase-20/02-see-what-one-has-drawn.md) | pending | |
| [03-plans-with-gardens](steps/phase-20/03-plans-with-gardens.md) | pending | |
| [04-sheets-for-fitters](steps/phase-20/04-sheets-for-fitters.md) | pending | |
| [05-works-to-the-end](steps/phase-20/05-works-to-the-end.md) | pending | |
| [06-guards-and-quick-checks](steps/phase-20/06-guards-and-quick-checks.md) | pending | |
| [07-phase-end](steps/phase-20/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-20/01-say-it-once — done (HASH2001)
- What exists: assets/words.txt, model/words.rs (`usual`, `part`); nearest word in hints of E0104; door names by `into` (`beside_another`); lint usable/advice.rs (`advice`, over `Trial::wrong`): "the room is fine with `table on …`"; `furnish --with shower,washer`, `TABLE-2`
- Next step will use: `svg` of bimowl-draw and the MCP tools in crates/bimowl-mcp/src/lib.rs
- Run: python3 scripts/eval.py fitter-new --verbose
- Decision: D-197
- Open: two windows in one bay still need `as` (the hint gives the name); W0518 waits for errors to be gone, as the wrong words that caused them are now known

### phase-19/07-phase-end — done (59aa049)
- What exists: evals task fitter-new (sheets of two rooms) with reference; live runs of it and of slope-new (`opus-2`, `sonnet-2`); docs/steps/phase-20; the phase report
- Next step will use: evals/runs/fitter-new/*.jsonl (`python3 scripts/eval.py fitter-new --verbose`): which answers cost a round
- Run: python3 scripts/eval.py fitter-new slope-new
- Decision: D-196
- Open: trials of the owner (AutoCAD, Revit, phone) and the questions of docs/RELEASE.md

### phase-19/06-large-models-on-the-page — done (1acfb21)
- What exists: scripts/page-times.mjs; viewer.mjs (`lean`, `hide`, `broad`, `drawn`), page.mjs (two workers, `check`); `glb::write_built`, `Solid::look`; `access::painted`; `elements::numbered`/`on_level`; usable.rs `Good`
- Next step will use: docs/reports/2026-12-27-phase-19-interim-2.md for the phase report
- Run: `NODE_PATH=$(npm root -g) node scripts/page-times.mjs` (after scripts/site.sh)
- Decision: D-195; `build --glb … --no-ifc`; flats-40 is in the list of the page
- Open: `check` of tower-30 takes 0.58 s for 6,030 elements; not looked at. No real phone tried

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
