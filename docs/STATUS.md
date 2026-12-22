# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-9/01-load-path
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-8-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8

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
| 9 | Structure | in progress |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 9

| Step | Status | Commit |
| --- | --- | --- |
| [01-load-path](steps/phase-9/01-load-path.md) | pending | |
| [02-tributary-areas](steps/phase-9/02-tributary-areas.md) | pending | |
| [03-pre-sizing](steps/phase-9/03-pre-sizing.md) | pending | |
| [04-analytical-model](steps/phase-9/04-analytical-model.md) | pending | |
| [05-structure-eval](steps/phase-9/05-structure-eval.md) | pending | |
| [06-phase-10-plan](steps/phase-9/06-phase-10-plan.md) | pending | |

## Handoff notes (last 3)

### phase-8/08-phase-9-plan — done (PENDING08)
- What exists: docs/steps/phase-9/01…06; eval task residential-sales (balconies, looks, site, trees, two shots) with `expect` in task.json (scripts/eval.py `shows`), live runs haiku-1 and sonnet-1
- Next step will use: lint `W0504` (crates/bimowl-lint/src/lib.rs), geom element solids and `Obstacles` as a pattern, crate layout of bimowl-lint
- Run: `python3 scripts/eval.py residential-sales`
- Decision: none
- Open: owner's decisions: a GPU machine for final films, paid AI image enhancement; `bimowl show | head` panics on the closed pipe (phase-9/05)

### phase-8/07-walkthrough-video — done (1934434)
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

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
