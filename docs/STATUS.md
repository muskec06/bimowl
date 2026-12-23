# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-12/02gb-interior-light
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-23-phase-12-interim-2.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11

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
| 12 | Productization | in progress |

## Phase 12

| Step | Status | Commit |
| --- | --- | --- |
| [01-rooms-with-doors](steps/phase-12/01-rooms-with-doors.md) | done | be0cae9 |
| [02a-mood-light](steps/phase-12/02a-mood-light.md) | done | 8d70c8b |
| [02c-furniture](steps/phase-12/02c-furniture.md) | done | 40aa3f6 |
| [02d-use-checks](steps/phase-12/02d-use-checks.md) | done | 684b5ea |
| [02ea-coloured-plan-drawing](steps/phase-12/02ea-coloured-plan-drawing.md) | done | 19090f2 |
| [02eb-coloured-plan-picture](steps/phase-12/02eb-coloured-plan-picture.md) | done | 59227ba |
| [02f-room-sets](steps/phase-12/02f-room-sets.md) | done | 2c6b514 |
| [02ga-room-things](steps/phase-12/02ga-room-things.md) | done | cb37645 |
| [02gb-interior-light](steps/phase-12/02gb-interior-light.md) | pending | |
| [02h-styles](steps/phase-12/02h-styles.md) | pending | |
| [02i-own-catalogue](steps/phase-12/02i-own-catalogue.md) | pending | |
| [02j-ai-finish](steps/phase-12/02j-ai-finish.md) | pending | |
| [02k-interiors-eval](steps/phase-12/02k-interiors-eval.md) | pending | |
| [02b-mood-surroundings](steps/phase-12/02b-mood-surroundings.md) | pending | |
| [03a-wasm](steps/phase-12/03a-wasm.md) | pending | |
| [03b-viewer](steps/phase-12/03b-viewer.md) | pending | |
| [03c-playground](steps/phase-12/03c-playground.md) | pending | |
| [04-gallery](steps/phase-12/04-gallery.md) | pending | |
| [05-docs-site](steps/phase-12/05-docs-site.md) | pending | |
| [06-release](steps/phase-12/06-release.md) | pending | |
| [07-packs](steps/phase-12/07-packs.md) | pending | |
| [08-phase-end](steps/phase-12/08-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-12/02ga-room-things — done (cb37645)
- What exists: shapes `panel`, `curtain`, `floor-lamp`, `pendant`, `plant`, `art`, `round-table`, place `over <piece>`; `PieceType::{flat,lining}`; geom furniture.rs `Rooms`/`Around` (floor, ceiling, windows), `before` (moves pieces off a lining); geom finishes.rs `coats` (floor and walls, for GLB and pictures only); render.py `sheer`, `shining`
- Next step will use: `coats` for skirting; `shining` and `light(frame)` for the light words
- Run: `cargo test -q -p bimowl-geom dressed`
- Decision: D-121; step 02g split into 02ga (things) and 02gb (light, camera, cloth)
- Fixed: pictures showed bare masonry and concrete where `finish` names floor and walls
- Open: `furnish` does not use the new shapes yet (02h); art and pendants are not checked against columns or doors that open; wall coats only on straight room edges with a wall behind

### phase-12/02f-room-sets — done (2c6b514)
- What exists: `bimowl furnish <model> [<room>…] [--for n] [--as living,dining] [--level L01] [--write]` (cli furnish.rs); crate bimowl-layout: `layout`, `holds`, `set_of`, sets.rs (what and where), search.rs (`Room::solve`); lint `Trial` (one room: `put`, `sound`)
- Next step will use: furnished copies made by one command: `cp -r examples/office /tmp/o && bimowl furnish /tmp/o --write`; `Trial::gaps` and `clear` for cameras from a door or a corner
- Run: `cargo test -q -p bimowl-layout` (12 sets in 7 rooms each, no W0541 to W0544)
- Decision: D-120 (a command that writes lines, not a statement laid out at build)
- Open: not an MCP tool yet (02k decides); toilets have no cubicles; furniture of a neighbour beyond an open side is not seen while placing (check does); examples stay bare, so README numbers did not move

### phase-12/02eb-coloured-plan-picture — done (59227ba)
- What exists: `render --plan L00 [--by finish|use] [--colour <palette>] [-o x.png|x.svg]`; render `plan.rs` + `plan.py` (runs after render.py), draw `colour::picture` -> `Picture{place, corners, floors, tops, marks}`, `Mark`
- Next step will use: `furnish` of 02c (`PiecePlace`) and the checks of 02d; the coloured plan shows a layout at a glance
- Run: `bimowl render tests/fixtures/flat --plan L00 --draft -o plan.png` (about 15 s; full about 75 s on 4 cores)
- Decision: D-119; `label` also names floor finishes
- Fixed: the hole of a bath ran the wrong way round, so its top was closed in GLB and pictures
- Open: outside of the building is bare paper until 02b; tiles have no joints in the picture (no texture pack for them)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
