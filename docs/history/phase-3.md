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
