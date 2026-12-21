# Phase 2 / 03 — Price book and cost

**Goal:** Turn quantities into money with a price book the user owns (D-015).

**To do**
- Price book format (plain text, same lexer style as the language, documented in
  docs/PRICEBOOK.md): `currency TRY`, then items
  `item <code> "<description>" unit <m|m2|m3|pcs> price <number>` and mapping rules
  `map <code> <kind> [type <pattern>] [level <pattern>] measure <name>`
  (e.g. `map C30-WALL wall type W2* measure net_volume`). One file, imports allowed.
- Diagnostics in the usual format: unknown item, unit/measure mismatch, element kind with
  no mapping (warning, listed once per kind+type with a count), duplicate codes.
- `bimowl cost <model> --prices <book>`: per item quantity, unit price, amount; total; and
  the unpriced warnings. `--json` for scripts. Money as integer minor units (no float sums).
- Example price book `examples/prices/sample.prices` with made-up round numbers, marked as
  sample data (no real or official prices).
- Tests: lexer/parser goldens for the price book, house cost by hand, determinism.

**Done when:** check is clean; house and tower cost run; push.

**Out of scope:** Official regional cost packs (phase 11), escalation, labour/crew models.
