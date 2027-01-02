# Phase 56

### phase-56/00-what-the-runs-met — done (HASH223)
- What exists: `hangs` (crates/bimowl-lint/src/lib.rs, W0644), W0510 once for a plot that ends at the walls, `idle` (crates/bimowl-structure/src/lib.rs: partitions under a slim slab), heights at both ends in E0031 of paths, `walled` (crates/bimowl-cli/src/cores.rs: walls come with `core`)
- Next step will use: `walled`, `put` and `Core::roof` in cores.rs, `open_roof` in bimowl-lint
- Run: `bimowl core <model> core` on a model whose core has no walls
- Decision: D-377
- Open: `core` stops below the topmost level; W0644 looks at the corners of the lowest slab only
