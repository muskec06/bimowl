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
