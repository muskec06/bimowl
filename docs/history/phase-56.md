# Phase 56

### phase-56/01a-a-level-that-is-no-storey — done (HASH224)
- What exists: `level HT at 12700 stairhead`: `Level::stairhead`, `Project::own_levels` (crates/bimowl-core/src/model/project.rs), E0152; brief, `stats`, `compare` and areas leave it out; the IFC keeps the word in the description of the storey
- Next step will use: `own_levels`, `Core` and `put` in crates/bimowl-cli/src/cores.rs, `well` and `stairs` in mend.rs, `open_roof` in bimowl-lint
- Run: `bimowl forms stairs`
- Decision: D-378
- Open: drawings, schedules and sections show it as any level

### phase-56/00-what-the-runs-met — done (HASH223)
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
