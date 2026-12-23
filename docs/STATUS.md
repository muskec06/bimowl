# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-12/02eb-coloured-plan-picture
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-23-phase-12-interim.md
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
| [02ea-coloured-plan-drawing](steps/phase-12/02ea-coloured-plan-drawing.md) | done | PLAN02EA |
| [02eb-coloured-plan-picture](steps/phase-12/02eb-coloured-plan-picture.md) | pending | |
| [02f-room-sets](steps/phase-12/02f-room-sets.md) | pending | |
| [02g-interior-pictures](steps/phase-12/02g-interior-pictures.md) | pending | |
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

### phase-12/02ea-coloured-plan-drawing — done (PLAN02EA)
- What exists: draw `colour.rs` (`plan_svg(p, g, level, palette, by)`, `palettes()`, `By`), assets/palettes.txt and rooms.txt; core `Project.language`, `Project.labels` (`language tr`, `label living "Lounge"`)
- Next step will use: `Sheet` (model to paper) and the groups of the SVG (`floor`, `piece`, `wall`, `name`): the picture replaces what lies under `thin` and `name`
- Run: `bimowl draw tests/fixtures/flat --level L00 --colour warm -o plan.svg`
- Decision: D-118; step 02e split into 02ea (drawing) and 02eb (picture)
- Open: SVG only, no DXF or PDF; the MCP tool `draw` does not offer it; text widths are estimated (0.56 of the height per letter)

### phase-12/02d-use-checks — done (684b5ea)
- What exists: bimowl-lint/src/usable.rs (`usable`, W0541 to W0544); bimowl-geom doors.rs `leaves(types, door, item)` with `Leaf::sweep`, used by plans too; `rule room passage min`, `rule piece front min`; examples/residential-6 with its corridor beside axis 2 and a landing in the core
- Next step will use: `furniture::frames`, plan layers A-FURN and P-FIXT, spaces and their `finish`; nothing of the checks
- Run: `cargo test -q -p bimowl-lint rooms_can_be_used`
- Decision: D-117 (warnings of `check`, sources of the lengths)
- Finding: 2 findings on 5 examples and 10 fixtures, both real (columns in the corridor of residential-6, a door against a column in savoye); recorded runs 38 of 48 as before, the start of the residential evals says its narrow corridor is meant
- Open: a door over a stair well, and doors that hit each other, are not looked at; few furnished models to measure on until 02f

### phase-12/02c-furniture — done (40aa3f6)
- What exists: `furnish <room>: <piece> <place>` and `type piece` (core resolve/furnish.rs, `Piece`, `PiecePlace`, `PIECES`); bimowl-geom furniture.rs; plan layers A-FURN and P-FIXT; IFC furniture and sanitary terminals; count and price; `bimowl forms furniture`; tests/fixtures/flat
- Next step will use: `furniture::frames(p, items)` gives every piece its `Frame{back,front,width,depth}` or the reason it has none; `furniture::clear(items, space)` is the room between its walls
- Run: `bimowl draw tests/fixtures/flat --level L00 -o plan.svg`
- Decision: D-116 (relation in the model, place in geometry, own shapes from sizes)
- Open: pieces may overlap each other, columns or door swings unseen until 02d; IFC import leaves furniture out; the examples have none until 02f

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
