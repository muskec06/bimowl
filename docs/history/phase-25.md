# Phase 25 history

### phase-25/01a-what-the-runs-met — done (5202355)
- What exists: cli options.rs (`unknown`: options the help of a command does not name are errors), `forms water|pipes|plumbing|waste`, `bimowl_pipes::seen` (waste seen in a room below), W0104 names the place in the wall where a bay ends, a door `in <wall>` has the name of its wall.
- Next step will use: `swings`, `Trial` (bimowl-lint usable), cli furnish.rs.
- Run: `cargo test -p bimowl-cli --test words`
- Open: `sill` of a window type in a dormer is not used; the forms say so now, no check does.

### phase-25/01b-doors-and-furniture — done (5202355)
- What exists: W0542 for a leaf that hits a flight over one's head (`Level::high`); a kitchen gets no table if its home eats elsewhere (cli furnish.rs `tables`); `Trial` knows radiators under a dormer; names on plans keep off the 1.80 m line.
- The new check found a door that hits the stair in our own reference of `villa-new`; mended.
- Next step will use: `Net`, `Riser`, `OnLevel` (bimowl-pipes), `Drawing`, `View` and `set.rs` (bimowl-draw).
- Run: `cargo test -p bimowl-cli --test snags one_table`
- Open: the riser of 160 without a lift inside a home: the regulation was not looked up.

### phase-25/02-riser-diagrams — done (eca299d)
- What exists: bimowl-draw `risers::sheets` (heating, water, waste; `Tree` of a level, `Column` for each source, alike levels once), `draw … --risers`, sheets 901 … in `--all`, `Drawing::free` for sheets without a scale.
- `flats-40` (39 storeys, 8 flats each) takes two A3 sheets; the test adds up all lengths on the sheets and compares them with `Net::metres`.
- Next step will use: `Riser`, `parts_of` (bimowl-pipes), `Column` (risers.rs), `heating` (bimowl-ifc runs.rs).
- Run: `cargo test -p bimowl-draw --test risers`; `bimowl draw examples/villa --risers --png`
- Open: one row of very many radiators is drawn smaller, not broken; what runs up in a shaft has no size (25/03 for waste).
