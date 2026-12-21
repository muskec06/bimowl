# Phase 3 / 01 — Brief format

**Goal:** A brief becomes a small machine-checkable requirements file next to the model
(PROJECT.md §3 "Brief as tests"), so an agent can edit the model until it passes.

**To do**
- Format (docs/BRIEF.md, same line style as the language and price book): `brief "<name>"`,
  then one requirement per line:
  `require <subject> <op> <value>` with ops `= != < <= > >=` and units (`m`, `m2`, `m3`,
  `mm`, plain counts). Subjects in v0: `levels`, `height` (top level elevation + storey),
  `elements <kind>`, `<kind> [type <glob>] [level <glob>] <measure>` (sums from qto),
  `space <usage> area`, `grid x|y spacing`, `level <glob> count <kind>` (per level),
  `cost` with `prices <book>` given once.
- Parser in a new crate `bimowl-brief` (no dependencies): AST with spans, located
  diagnostics E03xx (unknown subject, bad op, bad unit, unit/measure mismatch).
- Golden parser tests in tests/golden/brief/, including error cases.
- Write a brief for each example (examples/<x>/brief.req) matching what it was built for.

**Done when:** check is clean; the three briefs parse with no diagnostics; push.

**Out of scope:** Evaluating requirements (02), natural-language brief parsing.
