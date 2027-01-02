# Phase 54

### phase-54/03-phase-end — done (1216e9e)
- What exists: four passing runs (evals/runs/core-stair, podium-new), docs/reports/2027-01-02-phase-54-phase-end.md, docs/steps/phase-55
- Next step will use: `own_shots` (crates/bimowl-geom/src/own.rs), the preview of crates/bimowl-cli `shots`, E0145
- Run: `python3 scripts/eval.py podium-new`
- Decision: D-371
- Open: none of the runs says more than a direction

### phase-54/02-a-core-at-once — done (e2c6357)
- What exists: crates/bimowl-cli/src/cores.rs (`find`, `needs`, `put`, `run`), MCP tool `core`, `Rect::{wider, meets, holds}` in mend.rs
- Next step will use: `BIMOWL=<frozen> python3 scripts/eval-live.py prepare core-stair …`; 54/03 = phase end
- Run: `bimowl core evals/tasks/core-stair/start core` (3 s: 16 ways, each with all checks)
- Decision: D-370
- Open: one stair, one lift; walls by `loop <region>` in each template; a space beside the shaft becomes a store; 2 to 3 s for a large model

### phase-54/01-hints-that-are-applied — done (f1a8abe)
- What exists: crates/bimowl-cli/src/hints.rs (`Lines`, `warnings`, `next`, `meant`), `load::overlaid` (texts in memory), `mend::proposed`; `check --mend [--write]` in help, MCP, card
- Next step will use: `hints::Lines` and `hints::warnings` to try layouts, `mend::hole`, evals/tasks/core-stair
- Run: `bimowl check evals/start/residential-6 --mend` (8 of 8 warnings go)
- Decision: D-369
- Open: hints of thickness offer a choice and are left

### phase-54/00-what-the-cores-met — done (0f7bbfe)
- What exists: `Name::means` (crates/bimowl-core/src/lang/ast.rs), `guard*` in `selector`; `forms lifts` with a car of 1200 x 1500 and the walls of a `loop` by side; `--also "lifts"` says `people`
- Next step will use: `mend::mend`, `edit::replace_all`, hints of W0542 (`better` in crates/bimowl-lint/src/usable.rs)
- Run: `cargo test -p bimowl-cli --test snags names_that_begin`
- Decision: D-368


## Phase 54 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the cores met | 00-what-the-cores-met.md | done |
| 01 Hints that are applied | 01-hints-that-are-applied.md | done |
| 02 A core at once | 02-a-core-at-once.md | done |
| 03 Phase end | 03-phase-end.md | done |
