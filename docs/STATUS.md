# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-12/04b-gallery-examples
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-24-phase-12-interim-4.md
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
| [02k-interiors-eval](steps/phase-12/02k-interiors-eval.md) | done | f1dc513 |
| [02b-mood-surroundings](steps/phase-12/02b-mood-surroundings.md) | done | b2da74f |
| [03a-wasm](steps/phase-12/03a-wasm.md) | done | 7851963 |
| [03b-viewer](steps/phase-12/03b-viewer.md) | done | 13fe0ef |
| [03c-playground](steps/phase-12/03c-playground.md) | done | fc49bef |
| [04a-gallery-page](steps/phase-12/04a-gallery-page.md) | done | c242624 |
| [04b-gallery-examples](steps/phase-12/04b-gallery-examples.md) | pending | |
| [05-docs-site](steps/phase-12/05-docs-site.md) | pending | |
| [06-release](steps/phase-12/06-release.md) | pending | |
| [07-packs](steps/phase-12/07-packs.md) | pending | |
| [08-phase-end](steps/phase-12/08-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-12/04a-gallery-page — done (c242624)
- What exists: `scripts/gallery.py` (`page`, `pictures`, `missing`, `names`), gallery/gallery.json (9 buildings, 18 pictures), gallery/villa and gallery/office (import another model, add looks and cameras), web/gallery.html; the flat and the office floor are the files recorded agent runs left (`replay(…, keep)` in scripts/eval.py); all nine open in the editor
- CI from main: jobs `names`, `pictures` (one for each building, cache by key of the scene), `web`, `publish`; other branches build the page without pictures
- Tested in `scripts/viewer-check.mjs` (`gallery`): no missing picture, not wider than a phone, every link opens its model
- Next step will use: an entry in gallery/gallery.json for a new building
- Run: `python3 scripts/gallery.py pictures house && bash scripts/site.sh`
- Decision: D-133 (pictures only in the Actions cache, keyed)
- Open: `over` of the museum has a hard line of haze at the horizon (left out, 04b); the cache is dropped by GitHub after 7 days without a push, then all is rendered again

### phase-12/03c-playground — done (fc49bef)
- What exists: `web/page.mjs` (text → `build --glb` → `check` in the worker, tabs Plan `draw`, Quantities `qto`, Brief `test`, downloads, links), `web/editor.mjs` (`editor(field, back, onchange)` → `set`, `mark`, `go`), `web/pack.mjs` (`zip`, `fold`/`unfold`); a click in 3D leads to the line in the text
- Tested in `scripts/viewer-check.mjs` (`written`): a higher roof gives the wall area of the binary and a missed brief, a wrong door is marked at line 34 while the building stays, the link brings the model back, four downloads; on a narrow screen every tab
- Next step will use: `target/site` as a folder for any static server; `#model=<example>` links from the gallery
- Run: `bash scripts/site.sh && python3 -m http.server -d target/site`
- Decision: D-131 (own editor, model in the link)
- Open: the owner chose GitHub Pages (D-132, CI job `publish`), live at https://muskec06.github.io/bimowl/; no completion of words; only Chromium tried, not Safari or Firefox

### phase-12/03b-viewer — done (13fe0ef)
- What exists: `web/index.html` + `page.mjs` + `worker.mjs` (examples, own files or GLB, levels, cut, card of the picked element, address keeps it); `web/viewer.mjs` (`viewer(canvas, {onpick})` → `show(glb, keep)`, `level`, `cut`, `select`, `hit`, `from`, `fit`); `scripts/site.sh` → target/site; GLB levels carry `extras.elevation`
- Tested: `scripts/viewer-check.mjs` clicks a known element of every example, hides, cuts, taps on a narrow screen, opens own files (one example in check.sh, all in the new CI job `web`, artifact `site-<commit>`)
- Measured without a graphics card (SwiftShader, 4 cores, 1280x800): tower-30 133 ms a picture while turning, house 29 ms
- Next step will use: `open(name, files, entry)` in page.mjs, which keeps the last good model when the text is wrong; `view.show(glb, true)` keeps the camera
- Run: `bash scripts/site.sh && node scripts/viewer-check.mjs`
- Decision: D-130 (own WebGL2 code, fallback three.js)
- Open: frame time on a graphics card and a real phone not measured

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
