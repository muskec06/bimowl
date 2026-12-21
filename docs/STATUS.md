# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-3/06-phase-4-plan
**Report counter:** 1 completed step (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-3-interim.md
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
| [04-clash](steps/phase-3/04-clash.md) | done | 87d18be |
| [05-ids](steps/phase-3/05-ids.md) | done | 2d26c8c |
| [06-phase-4-plan](steps/phase-3/06-phase-4-plan.md) | pending | |

## Handoff notes (last 3)

### phase-3/05-ids — done (2d26c8c)
- What exists: scripts/ids-check.py (builds each example, IfcTester validates, one line per
  spec; `--expect-fail`); tests/fixtures/ids/meets.ids (storeys named, walls typed via
  IfcWallType STANDARD, Qto Length/NetVolume, slab NetArea) and fails.ids (FireRating, names);
  CI job ifc-validate and check.sh run both.
- Native `bimowl ids` would need: own XML tokenizer (no deps), facets entity/attribute/
  property(+Qto)/classification with simpleValue and xs:pattern, type inheritance of
  PredefinedType, the same applicability/requirement result per spec.
- Run: `python3 scripts/ids-check.py tests/fixtures/ids/meets.ids examples/*/` · Decision: D-034.

### phase-3/04-clash — done (87d18be)
- What exists: bimowl-lint/src/clash.rs (`clashes(&Project, &Geometry) -> Vec<Clash{a, b,
  volume}>`, grid buckets, convex clipping minus holes, `expected` contact rules); CLI
  `bimowl clash <model> [--json]` (C0001, summary per kind pair, first 20); CI runs it on examples.
- Next step will use: `bimowl build` IFC output; scripts/requirements-ci.txt for the oracle.
- Run: `cargo run -q --release -p bimowl-cli -- clash examples/tower-30`
- Decision: D-033. Examples fixed: house stair off wall, residential core moved in 50 mm, no
  beam 2.C-D over the core, partitions height 2400/2700 under beams. Interim report written.

### phase-3/03-geometric-lint — done (c7f38fa)
- What exists: crate `bimowl-lint` (`lint(&Project, &Geometry, origins) -> Vec<Diagnostic>`,
  W0501–W0507, polygon `overlap`/`inside` helpers); core `Loaded.origins` (file, line, col per
  element) and public `resolve::finish_diags`; `bimowl check [--no-lint]`.
- Next step will use: `Loaded.origins` for clash locations; `Geometry.items` prisms.
- Run: `cargo run -q -p bimowl-cli -- check examples/tower-30`
- Decision: D-032. Examples fixed to lint clean: residential corridor walls end on the core,
  no corridor on L00, roof stair void; tower meeting rooms closed, office split, stair voids.

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
