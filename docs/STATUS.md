# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-12/03c-playground
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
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
| [03c-playground](steps/phase-12/03c-playground.md) | pending | |
| [04-gallery](steps/phase-12/04-gallery.md) | pending | |
| [05-docs-site](steps/phase-12/05-docs-site.md) | pending | |
| [06-release](steps/phase-12/06-release.md) | pending | |
| [07-packs](steps/phase-12/07-packs.md) | pending | |
| [08-phase-end](steps/phase-12/08-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-12/03b-viewer — done (13fe0ef)
- What exists: `web/index.html` + `page.mjs` + `worker.mjs` (examples, own files or GLB, levels, cut, card of the picked element, address keeps it); `web/viewer.mjs` (`viewer(canvas, {onpick})` → `show(glb, keep)`, `level`, `cut`, `select`, `hit`, `from`, `fit`); `scripts/site.sh` → target/site; GLB levels carry `extras.elevation`
- Tested: `scripts/viewer-check.mjs` clicks a known element of every example, hides, cuts, taps on a narrow screen, opens own files (one example in check.sh, all in the new CI job `web`, artifact `site-<commit>`)
- Measured without a graphics card (SwiftShader, 4 cores, 1280x800): tower-30 133 ms a picture while turning, house 29 ms
- Next step will use: `open(name, files, entry)` in page.mjs, which keeps the last good model when the text is wrong; `view.show(glb, true)` keeps the camera
- Run: `bash scripts/site.sh && node scripts/viewer-check.mjs`
- Decision: D-130 (own WebGL2 code, fallback three.js)
- Open: frame time on a graphics card and a real phone not measured

### phase-12/03a-wasm — done (7851963)
- What exists: `bimowl.wasm` = the CLI built for `wasm32-wasip1` (`--profile web`: 2.9 MB, 1.1 MB gzipped); `web/bimowl.mjs` (`load(bytes|response)` → `bimowl(args, files)` → `{ code, out, err, files }`); docs/WEB.md; `scripts/wasm-check.mjs` in check.sh (12 models, debug) and CI (all 15, web profile); `bimowl_core::math::Exact`
- Result: 15 commands on 5 examples and 10 fixtures, exit code, output and every file byte-identical; in Chromium tower-30 `check` 0.9 s, `build --glb` 0.3 s
- Found and fixed: sine and arctangent of the system differ in the last digit, so round buildings gave other files in wasm (and would on other systems); own functions now, the others forbidden by clippy
- Next step will use: `bimowl(["build", m, "--glb", "a.glb"], files)` in a worker for the GLB, `["show", m, id, "--json"]` for a picked element
- Run: `node scripts/wasm-check.mjs --time examples/tower-30`
- Decision: D-128 (the CLI as WASI program, no binding), D-129 (same digits on every machine)
- Open: every command parses the model again; macOS and Windows not tried, only their reason removed; products with `model "x.glb"` need the file given as bytes

### phase-12/02b-mood-surroundings — done (b2da74f)
- What exists: render `around.rs` (`around`, `Around::json`: where blocks, trees, lamps, roads and lawns stand) and `outside.py` (`town`, `neighbour`, `tree`, `mown`, `posts`, `air`: how they look); job key `around`, `null` with `--bare` or without `site ground`; also seen through windows and in films
- Drafts 640x360 before → after: house garden 19 → 33 s, house evening 20 → 36, residential-6 street 31 → 26, podium-tower evening 31 → 40; at 1920x1080 residential-6 street 205 s, podium-tower evening 455 s
- Gone: assets/models.txt and the downloaded tree; our own trees and grass need no download
- Next step will use: nothing of this; 04-gallery can take outside shots as they are
- Run: `bimowl render examples/residential-6 --shot street --draft`
- Decision: D-127 (surroundings by a fixed rule and our own code, changes D-068)
- Open: `things` for `--finish` takes 70 s outside (40 without surroundings); no cars and no people; the town is no real place; street lamps stand only along a `site street`

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
