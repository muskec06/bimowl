# Phase 23 history

### phase-23/01-elevations-that-hide — done (13831ae)
- What exists: draw `hide.rs` (`Side`: a flat piece with its depth, `Sides::free(of, line, far)`: the parts of a line nothing hides), section.rs `Plane::sides` (pieces of upright, leaning and pitched bodies), `facade` draws polygons where all is seen and lines where not
- Next step will use: resolve/dormers.rs (`at`, `offset`), furnish.rs (`Under`), lint usable.rs and fit.rs, cli `furnish`
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/dormers --elevation south --png -o south.png`
- Decision: D-219
- Open: walls that lie in one face keep the line between them; through an open arcade nothing behind it is shown; sections still show whole outlines behind their cut

### phase-23/02a-what-the-runs-met — done (cf938e7)
- What exists: W0586 (lint fit.rs `sunk`), W0541 for pieces through a slope (usable.rs `slope`), `radiator under <dormer>.window` from the room below (resolve/furnish.rs, geom furniture.rs `under`), `Trial::heated` (radiators stay where they are while `furnish` tries), errors of `dormer … at B+1300` and `between` that name `offset`
- Next step will use: draw lib.rs (plan of walls), section.rs `Plane`, geom `Item::pitched`, `Roof::whole`, `Item::top`
- Run: `cargo test -p bimowl-cli --test dormers --test snags`
- Decision: a wc under 5 m2 is for one at a time, whatever `--for` says
- Open: doors towards stairs, furniture before deep windows, the level of a roof in FORMS are 02c; attic-new/opus-1 loses its place in replay (its `furnish --write` now writes fewer lines)
