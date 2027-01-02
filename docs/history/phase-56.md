# Phase 56

### phase-56/03-phase-end — done (125f94a)
- What exists: runs `podium-new/opus-3`, `podium-new/sonnet-6`, `attic-new/opus-5`, `attic-new/sonnet-5`, all pass; docs/reports/2027-01-02-phase-56-phase-end.md; docs/steps/phase-57/
- Next step will use: `forms` (docs/FORMS.md, its command in crates/bimowl-cli/src/main.rs), the packs of `rules`, E0107 in the resolver, W0522 in crates/bimowl-lint/src/lib.rs
- Run: `python3 scripts/eval.py attic-new`
- Decision: D-381
- Open: `podium-new` costs Sonnet 32 of 35 calls, most for the grid of its car park

### phase-56/02-commands-that-are-found — done (1110ee3)
- What exists: `next::notes` (crates/bimowl-cli/src/next.rs): `try:` lines at the end of `check` and in `test --final` for `core`, `cars --lay`, `structure --mend`; the hint of a brief without bays names `cars --lay`
- Next step will use: a frozen binary, `scripts/eval-live.py prepare|finish` with the tasks `podium-new` and `core-stair`
- Run: `bimowl check evals/tasks/core-stair/start`
- Decision: D-380
- Open: `cars --lay` keeps rows that are there, so bays that miss their rules are only told to go (never written by itself); no such line for lights, pipes or fire

### phase-56/01b-a-house-from-one-command — done (306703f)
- What exists: `house::over` (crates/bimowl-cli/src/house.rs: region, walls, door, roof on a `stairhead` level; the door stands where `check` has least against), used by `stairs --mend` and by `core`, which goes up to a flat roof (`Core::out`)
- Next step will use: `hints::told`, `presize` W0518, W0522 in bimowl-lint, W0625 in bimowl-cars, `left` of `test --final`
- Run: `bimowl stairs <model> --mend`
- Decision: D-379
- Open: one stair at a time; the stair needs walls round it on the storey below; the examples with an open hole (podium-tower, residential-6, round-tower, tower-30) have no house yet

### phase-56/01a-a-level-that-is-no-storey — done (78418e1)
- What exists: `level HT at 12700 stairhead`: `Level::stairhead`, `Project::own_levels` (crates/bimowl-core/src/model/project.rs), E0152; brief, `stats`, `compare` and areas leave it out; the IFC keeps the word in the description of the storey
- Next step will use: `own_levels`, `Core` and `put` in crates/bimowl-cli/src/cores.rs, `well` and `stairs` in mend.rs, `open_roof` in bimowl-lint
- Run: `bimowl forms stairs`
- Decision: D-378
- Open: drawings, schedules and sections show it as any level

### phase-56/00-what-the-runs-met — done (151b0de)
- What exists: `hangs` (crates/bimowl-lint/src/lib.rs, W0644), W0510 once for a plot that ends at the walls, `idle` (crates/bimowl-structure/src/lib.rs: partitions under a slim slab), heights at both ends in E0031 of paths, `walled` (crates/bimowl-cli/src/cores.rs: walls come with `core`)
- Next step will use: `walled`, `put` and `Core::roof` in cores.rs, `open_roof` in bimowl-lint
- Run: `bimowl core <model> core` on a model whose core has no walls
- Decision: D-377
- Open: `core` stops below the topmost level; W0644 looks at the corners of the lowest slab only


## Phase 56 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the runs met | 00-what-the-runs-met.md | done |
| 01a A level that is no storey | 01a-a-level-that-is-no-storey.md | done |
| 01b A house from one command | 01b-a-house-from-one-command.md | done |
| 02 Commands that are found | 02-commands-that-are-found.md | done |
| 03 Phase end | 03-phase-end.md | done |
