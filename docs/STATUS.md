# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-8/01-railings-and-balconies
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-7-phase-end.md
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
| [01-railings-and-balconies](steps/phase-8/01-railings-and-balconies.md) | pending | |
| [02-frames-and-curtain-walls](steps/phase-8/02-frames-and-curtain-walls.md) | pending | |
| [03-looks-and-site](steps/phase-8/03-looks-and-site.md) | pending | |
| [04-shots](steps/phase-8/04-shots.md) | pending | |
| [05-blender-bridge](steps/phase-8/05-blender-bridge.md) | pending | |
| [06-material-library](steps/phase-8/06-material-library.md) | pending | |
| [07-walkthrough-video](steps/phase-8/07-walkthrough-video.md) | pending | |
| [08-phase-9-plan](steps/phase-8/08-phase-9-plan.md) | pending | |

## Handoff notes (last 3)

### phase-7/06-phase-8-plan — done (591d80f)
- What exists: docs/steps/phase-8/01–08 (railings and balconies, frames and curtain walls, looks
  and site, shots, Blender bridge, material library, video, phase-9 plan); phase 7 report.
- Next step will use: resolve/elements.rs `B` (wall and slab placement), model/element.rs `Kind`,
  bimowl-qto/src/summary.rs (balconies must not hide the facade behind them).
- Run: `cat docs/steps/phase-8/01-railings-and-balconies.md`
- Decision: none. download.blender.org, Poly Haven and ambientCG answer from the container (HTTP 200).
- Open: no live eval run used `option` or `compare` yet.

### phase-7/05-options — done (4c3cabd)
- What exists: `option` blocks (ast `StmtKind::Option`, params.rs `Params::read(.., option, ..)`,
  resolve/files.rs `State::apply`, `Variant`, `Loaded.options`), `--option`; bimowl-qto/src/summary.rs
  `summary`; bimowl-cli/src/compare.rs `run`; MCP `compare` and `option`; tower-30 has three options.
- Next step will use: docs/PROJECT.md §5 and §7, D-016, D-017 (phase 8 plan).
- Run: `cargo run -q -p bimowl-cli -- compare examples/tower-30`
- Decision: D-056. DECISIONS.md is over 60 lines, but no changed decision is left to archive.
- Open: options do not combine; facade area counts parapets; tower-30 `low-floors` has 54 real
  beam-partition clashes on purpose: the table shows them.

### phase-7/04-progressive-design — done (48edbca)
- What exists: `massing` statement (elements.rs `B::massing`, `Space.massing`), model/project.rs
  `Stage`, `Project::{stage, open_levels}`; brief eval.rs `Outcome.later`; `test --final`,
  `qto --by use`, MCP `final`; eval task office-new (empty start; Sonnet 5 calls, Haiku 22).
- Next step will use: resolve `load_with`, `Params::read`, `Takeoff::{outer, by_use}`, brief `evaluate`.
- Run: `cargo run -q -p bimowl-cli -- test tests/golden/test/massing.bimowl --brief tests/golden/test/massing.req`
- Decision: D-055. Interim report: docs/reports/2026-12-21-phase-7-interim.md.
- Open: massing is a rectangle per line; the stage is advice, agents may skip it.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
