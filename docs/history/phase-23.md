# Phase 23 history

### phase-23/01-elevations-that-hide — done (13831ae)
- What exists: draw `hide.rs` (`Side`: a flat piece with its depth, `Sides::free(of, line, far)`: the parts of a line nothing hides), section.rs `Plane::sides` (pieces of upright, leaning and pitched bodies), `facade` draws polygons where all is seen and lines where not
- Next step will use: resolve/dormers.rs (`at`, `offset`), furnish.rs (`Under`), lint usable.rs and fit.rs, cli `furnish`
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/dormers --elevation south --png -o south.png`
- Decision: D-219
- Open: walls that lie in one face keep the line between them; through an open arcade nothing behind it is shown; sections still show whole outlines behind their cut
