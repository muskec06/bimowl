# Phase 2 history

Older handoff notes, newest first.

### phase-2/01-wall-joins — done (b8b6648)
- What exists: bimowl-geom/src/joins.rs (`spans(p, walls) -> BTreeMap<usize, Span>`,
  `Span{u0, u1, gaps}.pieces()`); a wall item may now have several solids (crossings);
  GLB splits each solid around voids.
- Next step will use: `Item.solids` (sum over pieces), `Item.voids`, `net_volume()`.
- Run: `cargo test -q -p bimowl-geom`
- Decision: D-027 (join rules by model order). House L00 walls: 9300 / 7700 / 4250 mm.
- Open: true X crossings of equal walls cut only the later wall; voids reaching into a
  trimmed end are still subtracted in full (rare; lint in phase 3).
