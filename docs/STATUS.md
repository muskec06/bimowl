# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-12/02k-interiors-eval
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-23-phase-12-interim-3.md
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
| [02gb-interior-light](steps/phase-12/02gb-interior-light.md) | done | 8dad489 |
| [02h-styles](steps/phase-12/02h-styles.md) | done | a8f5b2d |
| [02i-own-catalogue](steps/phase-12/02i-own-catalogue.md) | done | 19e4754 |
| [02j-ai-finish](steps/phase-12/02j-ai-finish.md) | done | 7bdf54d |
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

### phase-12/02j-ai-finish — done (7bdf54d)
- What exists: `render --shot x --finish fast|fine [--from x.png]` and `render --plan L00 --finish …`; new crate `bimowl-finish` (`finish`, `ready`, `model`, `marked`, `guard::changes`, finish.py: the one call); render `take`, `plan::take`, `plan::again`, `Things` (element and material at every point of a picture, render.py `things`)
- Next step will use: `Things` tells what a picture shows, free of charge; `--finish` and `--style` are no MCP arguments yet
- Run: `GEMINI_API_KEY=… bimowl render examples/house --shot living --finish fast` (costs $0.05; here any value works, the network adds the key)
- Decision: D-125 (off by default, guarded, no call in CI, our picture stays); docs/FINISH.md
- Open: limits of the guard set on ten answers; moves under 2 % of the width and small additions are not seen; no picture from outside was tried

### phase-12/02i-own-catalogue — done (19e4754)
- What exists: `type piece … model "f.glb" maker code price licence turn scale` (core `Product`, `Types.products`); new crate `bimowl-product` (`extent`, `size`, `warnings`: W0545 size, W0546 not readable); `qto --by product`; cost `with_products`; IFC Pset_ManufacturerTypeInformation; render `products.rs` and `product()` in render.py; core `json` (moved from mcp)
- Next step will use: the finished PNG of `render`; core `json::parse` for the answer of the service; the key goes in the header `x-goog-api-key`
- Run: `bimowl qto tests/fixtures/catalogue --by product`
- Decision: D-124 (a catalogue is an imported file of `type piece` lines; only pictures show the maker's file)
- Open: plans draw the plain symbol, not the outline of the file; a film kept half done does not notice a changed product file; a file cannot be recoloured by a style; tried with four CC0 files of Poly Haven, not with files of makers

### phase-12/02h-styles — done (a8f5b2d)
- What exists: `assets/styles.bimowl` (6 styles in the language); core `model/style.rs` (`styles`, `styled`, `Types::wear`, `stuff`, `wear_room`), `style <name>[: <word> <look>, …]` (E0143), `Variant.style` (`--style`); geom `Part.look`, `Item::shown` (every output asks it for the look of a part); layout `dress` (`furnish --dressed`)
- Next step will use: `Types::piece` and `Item::shown`; a piece from a file has its own looks, so the style must leave it alone
- Run: `bimowl render examples/house --shot living --style japandi --draft -o j.png`
- Decision: D-123 (one line, the author wins, its floors and walls are real finishes)
- Open: one style for the whole model, single rooms by `finish`; `--style` and `furnish` are not MCP arguments (02k); IFC shows pieces in the colour of their material; walls in GLB colour only

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
