# Phase 3 — history

Older handoff notes of phase 3, moved here from docs/STATUS.md.

### phase-3/01-brief-format — done (de73820)
- What exists: crate `bimowl-brief` — `parse(file, src) -> (Brief{name, prices, reqs}, diags)`,
  `Req{line, subject, op, value}`, `Subject::{Levels, Height, Elements, Sum, PerLevel,
  GridSpacing, Cost}`, `Filter`, `Op::holds`, `num`; docs/BRIEF.md; examples/*/brief.req;
  goldens tests/golden/brief/; cost `book::words` now public.
- Next step will use: `Op::holds(got, want)`, `Subject::unit()`, `Brief.prices` (relative path).
- Run: `cargo test -q -p bimowl-brief`
- Decision: D-031. Open: example brief values are not evaluated yet (02 may adjust them).

### phase-3/02-brief-checks — done (694a1d9)
- What exists: bimowl-brief/src/eval.rs (`evaluate(&Brief, &Project, &Takeoff, cost_total) ->
  Vec<Outcome{line, pass, got}>`, `diagnostics` → T0001, `select_levels` globs/ranges,
  `grouped`); CLI `bimowl test <model> [--brief f] [--json]`; CI runs it on every example;
  failing golden tests/golden/test/tower-fail.{req,out}.
- Next step will use: diagnostics format and `(×N)` merging from bimowl-core resolve.
- Run: `cargo run -q -p bimowl-cli -- test examples/tower-30`
- Decision: price book in a brief is relative to the brief; E0309 when it has errors.

### phase-3/03-geometric-lint — done (c7f38fa)
- What exists: crate `bimowl-lint` (`lint(&Project, &Geometry, origins) -> Vec<Diagnostic>`,
  W0501–W0507, polygon `overlap`/`inside` helpers); core `Loaded.origins` (file, line, col per
  element) and public `resolve::finish_diags`; `bimowl check [--no-lint]`.
- Next step will use: `Loaded.origins` for clash locations; `Geometry.items` prisms.
- Run: `cargo run -q -p bimowl-cli -- check examples/tower-30`
- Decision: D-032. Examples fixed to lint clean: residential corridor walls end on the core,
  no corridor on L00, roof stair void; tower meeting rooms closed, office split, stair voids.

### phase-3/04-clash — done (87d18be)
- What exists: bimowl-lint/src/clash.rs (`clashes(&Project, &Geometry) -> Vec<Clash{a, b,
  volume}>`, grid buckets, convex clipping minus holes, `expected` contact rules); CLI
  `bimowl clash <model> [--json]` (C0001, summary per kind pair, first 20); CI runs it on examples.
- Next step will use: `bimowl build` IFC output; scripts/requirements-ci.txt for the oracle.
- Run: `cargo run -q --release -p bimowl-cli -- clash examples/tower-30`
- Decision: D-033. Examples fixed: house stair off wall, residential core moved in 50 mm, no
  beam 2.C-D over the core, partitions height 2400/2700 under beams. Interim report written.

### phase-3/05-ids — done (2d26c8c)
- What exists: scripts/ids-check.py (builds each example, IfcTester validates, one line per
  spec; `--expect-fail`); tests/fixtures/ids/meets.ids (storeys named, walls typed via
  IfcWallType STANDARD, Qto Length/NetVolume, slab NetArea) and fails.ids (FireRating, names);
  CI job ifc-validate and check.sh run both.
- Native `bimowl ids` would need: own XML tokenizer (no deps), facets entity/attribute/
  property(+Qto)/classification with simpleValue and xs:pattern, type inheritance of
  PredefinedType, the same applicability/requirement result per spec.
- Run: `python3 scripts/ids-check.py tests/fixtures/ids/meets.ids examples/*/` · Decision: D-034.

### phase-3/06-phase-4-plan — done (ca15280)
- What exists: docs/steps/phase-4/01–06 (MCP server, AGENTS.md + prompt card, show/where/
  edit tools, offline eval harness, live eval, phase-5 plan); phase-3 phase-end report.
- Next step will use: CLI command functions in bimowl-cli (move shared code to a lib if the
  MCP crate needs it), `Loaded.origins`, golden-test style of tests/golden/.
- Run: `cat docs/steps/phase-4/01-mcp-server.md`
- Open: phase-4/05 needs the user's API/budget decision before it starts.

## Phase 3 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-brief-format](steps/phase-3/01-brief-format.md) | done | de73820 |
| [02-brief-checks](steps/phase-3/02-brief-checks.md) | done | 694a1d9 |
| [03-geometric-lint](steps/phase-3/03-geometric-lint.md) | done | c7f38fa |
| [04-clash](steps/phase-3/04-clash.md) | done | 87d18be |
| [05-ids](steps/phase-3/05-ids.md) | done | 2d26c8c |
| [06-phase-4-plan](steps/phase-3/06-phase-4-plan.md) | done | ca15280 |
