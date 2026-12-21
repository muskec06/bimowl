# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-3/04-clash
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-2-phase-end.md
**Completed phases:** 0, 1, 2

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | in progress |
| 4 | Agent tooling (MCP, prompt, evals) | planned |
| 5 | Drawings (SVG, DXF) | planned |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 3

| Step | Status | Commit |
| --- | --- | --- |
| [01-brief-format](steps/phase-3/01-brief-format.md) | done | de73820 |
| [02-brief-checks](steps/phase-3/02-brief-checks.md) | done | 694a1d9 |
| [03-geometric-lint](steps/phase-3/03-geometric-lint.md) | done | c7f38fa |
| [04-clash](steps/phase-3/04-clash.md) | pending | |
| [05-ids](steps/phase-3/05-ids.md) | pending | |
| [06-phase-4-plan](steps/phase-3/06-phase-4-plan.md) | pending | |

## Handoff notes (last 3)

### phase-3/03-geometric-lint — done (c7f38fa)
- What exists: crate `bimowl-lint` (`lint(&Project, &Geometry, origins) -> Vec<Diagnostic>`,
  W0501–W0507, polygon `overlap`/`inside` helpers); core `Loaded.origins` (file, line, col per
  element) and public `resolve::finish_diags`; `bimowl check [--no-lint]`.
- Next step will use: `Loaded.origins` for clash locations; `Geometry.items` prisms.
- Run: `cargo run -q -p bimowl-cli -- check examples/tower-30`
- Decision: D-032. Examples fixed to lint clean: residential corridor walls end on the core,
  no corridor on L00, roof stair void; tower meeting rooms closed, office split, stair voids.

### phase-3/02-brief-checks — done (694a1d9)
- What exists: bimowl-brief/src/eval.rs (`evaluate(&Brief, &Project, &Takeoff, cost_total) ->
  Vec<Outcome{line, pass, got}>`, `diagnostics` → T0001, `select_levels` globs/ranges,
  `grouped`); CLI `bimowl test <model> [--brief f] [--json]`; CI runs it on every example;
  failing golden tests/golden/test/tower-fail.{req,out}.
- Next step will use: diagnostics format and `(×N)` merging from bimowl-core resolve.
- Run: `cargo run -q -p bimowl-cli -- test examples/tower-30`
- Decision: price book in a brief is relative to the brief; E0309 when it has errors.

### phase-3/01-brief-format — done (de73820)
- What exists: crate `bimowl-brief` — `parse(file, src) -> (Brief{name, prices, reqs}, diags)`,
  `Req{line, subject, op, value}`, `Subject::{Levels, Height, Elements, Sum, PerLevel,
  GridSpacing, Cost}`, `Filter`, `Op::holds`, `num`; docs/BRIEF.md; examples/*/brief.req;
  goldens tests/golden/brief/; cost `book::words` now public.
- Next step will use: `Op::holds(got, want)`, `Subject::unit()`, `Brief.prices` (relative path).
- Run: `cargo test -q -p bimowl-brief`
- Decision: D-031. Open: example brief values are not evaluated yet (02 may adjust them).

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
