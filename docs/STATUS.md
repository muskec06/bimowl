# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-7/06-phase-8-plan
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-7-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6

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
| 7 | Constraints and options | in progress |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 7

| Step | Status | Commit |
| --- | --- | --- |
| [01-parameters](steps/phase-7/01-parameters.md) | done | 3316cf4 |
| [02-regions](steps/phase-7/02-regions.md) | done | 79ab695 |
| [03-rooms-by-relation](steps/phase-7/03-rooms-by-relation.md) | done | 9763233 |
| [04-progressive-design](steps/phase-7/04-progressive-design.md) | done | 48edbca |
| [05-options](steps/phase-7/05-options.md) | done | 4c3cabd |
| [06-phase-8-plan](steps/phase-7/06-phase-8-plan.md) | pending | |

## Handoff notes (last 3)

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

### phase-7/03-rooms-by-relation — done (9763233)
- What exists: resolve/rooms.rs (`B::{rooms, wall_between}`, `Room`), ast `RoomsStmt`,
  `Target::Rooms`; bimowl-geom/src/poly.rs (`inside`, `covers`); qto `Row.within`,
  `Takeoff::{outer, part_of}`; residential-6 on regions and rooms (cost +4.6 %: partitions, doors).
- Next step will use: `Region` (massing outline), brief/src/eval.rs `evaluate`, `Takeoff::outer`.
- Run: `cargo run -q -p bimowl-cli -- show examples/residential-6 'L01/*/flat-1*'`
- Decision: D-054. Evals 15/15 on frozen starts (evals/start/).
- Open: rooms split in one direction at a time; overrides that change a wall's type do not move rooms.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
