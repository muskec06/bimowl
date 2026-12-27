# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-19/05b-works-on-the-page
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-27-phase-19-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18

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
| 19 | Rooms, doors and gardens one can use (a way to every door, doors where one means them, steps of terraces, walls of a room, works all round, large models on the page) | in progress |

## Phase 19

| Step | Status | Commit |
| --- | --- | --- |
| [01-a-way-to-every-door](steps/phase-19/01-a-way-to-every-door.md) | done | c1337eb |
| [02-doors-as-one-means-them](steps/phase-19/02-doors-as-one-means-them.md) | done | ad7bea2 |
| [03a-the-way-down-to-the-garden](steps/phase-19/03a-the-way-down-to-the-garden.md) | done | afa4c93 |
| [03b-terraces-in-price-and-ifc](steps/phase-19/03b-terraces-in-price-and-ifc.md) | done | bed2313 |
| [04-walls-of-a-room](steps/phase-19/04-walls-of-a-room.md) | done | 9c229af |
| [05a-works-in-the-drawings](steps/phase-19/05a-works-in-the-drawings.md) | done | HASH1905a |
| [05b-works-on-the-page](steps/phase-19/05b-works-on-the-page.md) | pending | |
| [06-large-models-on-the-page](steps/phase-19/06-large-models-on-the-page.md) | pending | |
| [07-phase-end](steps/phase-19/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-19/05a-works-in-the-drawings — done (HASH1905a)
- What exists: bimowl-draw works.rs (`Worked::levels`, `Worked::upright`, `section`, `elevation`, `lost`), section.rs (`Reach`, `cut_on`, `facade`), `PieceType::fitted()`, fixture tests/fixtures/lower
- Next step will use: `Worked::of(p, g)` and the state before (`build --before`) for the page
- Run: `bimowl draw tests/fixtures/lower --all -o <folder>/`
- Decision: D-193
- Open: a shaft or lift cannot change below `works` (E0103 when its top level goes)

### phase-19/04-walls-of-a-room — done (9c229af)
- What exists: `sheets rooms …` (`StmtKind::Sheets`, `Project.sheets`, `rooms_called`); bimowl-draw room.rs `sheets(p, g, words, largest)` (`View`, `Wall`, `Side`, layer `JOINTS`); cli `draw --room`, rooms from 801 in `--all`, `--since`; MCP `room`; geom `clear` ends rooms at walls under a roof
- Next step will use: `since.rs`, works.rs of bimowl-draw, `Status` of bimowl-ifc
- Run: bimowl draw examples/villa --room L00/kitchen --paper A2; cargo test -p bimowl-draw --test room
- Decision: D-192
- Open: round walls are not unrolled; windows of leaning walls only as outline; a room too large for A3 falls to 1:50 unless `--paper A2`; not tried in AutoCAD

### phase-19/03b-terraces-in-price-and-ifc — done (bed2313)
- What exists: geom terraces.rs `parts` (`Part`, `Sort`) in `Geometry.site`, `Piece.band` (a foot that goes with the top), `rail`; qto `Takeoff.site` (`Ground`); cost `Map.site`, `site_shares`, `Line.site`, `Cost::site()`; ifc ground.rs, ifcin ground.rs; the scripts for IFC, round trip and XLSX check them too
- Next step will use: `draw --lists` and boards (bimowl-draw), `coats` of bimowl-geom finishes.rs
- Run: cargo test -p bimowl-cli --test cli terraces; bimowl cost tests/fixtures/slope --prices examples/sample.prices
- Decision: D-191
- Open: terraces have no `Status` in the IFC of a model with `works`; an IFC read in shows no terraces in pictures; not tried in Revit

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
