# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-25/01a-what-the-runs-met.md
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-24-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24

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
| 25 | Pipes one can see (what the runs met, riser diagrams, stacks and vents, pipes in pictures, finishes from an IFC) | in progress |

## Phase 25

| Step | Status | Commit |
| --- | --- | --- |
| [01a-what-the-runs-met](steps/phase-25/01a-what-the-runs-met.md) | pending | |
| [01b-doors-and-furniture](steps/phase-25/01b-doors-and-furniture.md) | pending | |
| [02-riser-diagrams](steps/phase-25/02-riser-diagrams.md) | pending | |
| [03-stacks-and-vents](steps/phase-25/03-stacks-and-vents.md) | pending | |
| [04-pipes-in-pictures](steps/phase-25/04-pipes-in-pictures.md) | pending | |
| [05-finishes-from-ifc](steps/phase-25/05-finishes-from-ifc.md) | pending | |
| [06-phase-end](steps/phase-25/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-24/06-phase-end — done (HASH246)
- What exists: runs `attic-new` opus-3, sonnet-3 (clean after 29 and 28 calls) and `house-pipes` opus-1, sonnet-1 (28 and 17; Sonnet passes); the task `house-pipes`; docs/steps/phase-25.
- Next step will use: `help_of`, `SWITCHES`, `forms` (bimowl-cli main.rs), `bare` and `steep` (bimowl-pipes), `host` (resolve/elements.rs).
- Run: `python3 scripts/eval.py house-pipes`
- Decision: D-231
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md

### phase-24/05b-services-from-ifc — done (b7dc15c)
- What exists: `bimowl-ifcin` fitted.rs (`read`, `lines`): sockets, lights and all other points of an IFC of ours come back as `points` lines, worked out from their boxes; maker, code and price of a type too (`Bimowl_Piece` has `Price`).
- Next step will use: `scripts/eval-live.py prepare|finish`, docs/EVALS.md.
- Run: `cargo test -p bimowl-ifcin --test import points`
- Decision: D-230
- Open: finishes of rooms are not read back, but how far a ceiling hangs is, where a light tells it.

### phase-24/05a-services-in-works — done (17a4d1d)
- What exists: `Works::pipes` and `Laid` (bimowl-changes works.rs): found pipes count in `works`, `cost`, `schedule` and as `Status` in IFC by how much of their way is new or goes; `bimowl_pipes::nearest`: of several boilers in a home each feeds what is nearest, hot water too.
- Next step will use: `import.rs` of `bimowl-ifcin` (the list of skipped classes), `points.rs` of `bimowl-ifc`, `PointItem::On`.
- Run: `cargo test -p bimowl-changes --test works pipes`
- Open: plans of works do not show pipes.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
