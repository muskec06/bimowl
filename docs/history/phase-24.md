# Phase 24 history

### phase-24/01-corners-under-a-roof — done (226a25f)
- What exists: geom joins.rs `spans(p, walls, over)` (`over`: height of a wall under a roof at a point), `height`, `through`; walls of unequal height join
- Next step will use: bimowl-layout sets.rs (`wc`, `table`, `beds`), search.rs `Room::new`; draw section.rs (ground); lint limits.rs; cli heat.rs
- Run: `cargo test -q -p bimowl-cli --test dormers`
- Decision: D-227
- Also mended: partitions lower than the wall they end on were counted half a wall too long (residential-6, office, courtyard)
- Open: plans give no sizes for windows in a gable `under roof`; seams between coplanar walls in elevations
