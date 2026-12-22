# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-8/08-phase-9-plan
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-8-interim-2.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7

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
| 8 | Visualization (photoreal stills and video) | in progress |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 8

| Step | Status | Commit |
| --- | --- | --- |
| [01a-railings](steps/phase-8/01a-railings.md) | done | 65b34ad |
| [01b-balconies](steps/phase-8/01b-balconies.md) | done | 225edcc |
| [01c-preview-order](steps/phase-8/01c-preview-order.md) | done | 5a06611 |
| [02a-frames](steps/phase-8/02a-frames.md) | done | 80d6aa5 |
| [02b-curtain-walls](steps/phase-8/02b-curtain-walls.md) | done | 652fedc |
| [03a-looks](steps/phase-8/03a-looks.md) | done | f9c9ff5 |
| [03b-site](steps/phase-8/03b-site.md) | done | 88c9a22 |
| [04a-shots](steps/phase-8/04a-shots.md) | done | b3f5e52 |
| [04b-shot-previews](steps/phase-8/04b-shot-previews.md) | done | 6606d0c |
| [05-blender-bridge](steps/phase-8/05-blender-bridge.md) | done | 72ab7da |
| [06a-material-library](steps/phase-8/06a-material-library.md) | done | 0783e51 |
| [06b-trees](steps/phase-8/06b-trees.md) | done | f0fdd29 |
| [07-walkthrough-video](steps/phase-8/07-walkthrough-video.md) | done | PENDING07 |
| [08-phase-9-plan](steps/phase-8/08-phase-9-plan.md) | pending | |

## Handoff notes (last 3)

### phase-8/07-walkthrough-video — done (PENDING07)
- What exists: geom `film::film(p, g, tour, fps) -> (Vec<Frame>, Vec<Piece>)`; render `film::Plan` (`missing`, `render`, `join`), src/join.py; render.py takes `frames`; `render --path tour [--draft] [--frames 1..100] [--estimate]`
- Next step will use: docs/PROJECT.md §5 and §7, D-009, scripts/eval.py
- Run: `cargo run -q --release -p bimowl-cli -- render examples/house --path tour --draft --estimate`
- Decision: D-069
- Open: draft of the house (12 s, 144 pictures of 480x270) took 17 min 47 s on 4 CPU cores; final quality is about 25 pictures a second at minutes each, so it needs a GPU or many machines (owner's decision); no way through doors

### phase-8/06b-trees — done (f0fdd29)
- What exists: `site trees`; core `Trees`; geom `site::trees(p) -> Vec<Tree{name, at, z, height, side}>`, stand-in bodies `tree.N.stem|low|middle|top`; assets/models.txt, `assets::models()`, `Model::file`; render.py `plant`; W0514
- Next step will use: `Project` paths (`Tour`), `shots::camera`, `blocked`; `job` for one camera, render.py (scene set-up once, then many cameras); `untitled`
- Run: `cargo run -q --release -p bimowl-cli -- render examples/residential-6 --shot street`
- Decision: D-068
- Open: full 159 s (residential-6 street), 155 s (tower-30 plaza, 1200x1800); no people; `blocked` does not know the trees

### phase-8/06a-material-library — done (0783e51)
- What exists: assets/looks.txt; `bimowl_render::assets` (`all`, `Asset::file`, `fetch`), `Scratch`, `blender(program, script, input)`, `untitled` (PNG without dates); render.py `surface`, `picture`; core `Finish.texture`, `TEXTURES`; `bimowl assets [fetch]`
- Next step will use: `Asset` list and `fetch.py` for the tree's files, `geom::site::site` bodies, `SiteStmt`, `job` patterns
- Run: `cargo run -q --release -p bimowl-cli -- assets fetch`, then `render examples/residential-6 --shot street --draft`
- Decision: D-067
- Open: full 1920x1080 on 4 CPU cores: 138 s outside, 528 s inside (128 samples); draft 15 s and up to 49 s; Plaster001's real size is an estimate; no interior finishes, rooms look like a bare shell

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
