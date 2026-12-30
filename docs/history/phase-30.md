# Phase 30 history

### phase-30/01-what-the-runs-met — done (fa5c5c2)
- What exists: `Ground::Touch` and `HALF_IN` in bimowl-pipes/src/way.rs (ducts keep 120 mm off walls), `shafts` and `boxed` in bimowl-lint/src/usable.rs (W0541 and W0542 know shafts without walls of their own), `unheated` in bimowl-cli/src/main.rs, `air::told`
- Found on the way: a toilet in the shaft of the villa and doors that open into one in four tasks, put right; house-pipes/sonnet-1 now fails for its basin in the shaft
- Next step will use: `bimowl_pipes::{seen, least, may, parts_of}`, `bimowl_air::{passed, untold, parts_of}`, `waste_seen` in bimowl-cli/src/main.rs
- Run: `cargo test -p bimowl-air ducts_do_not`, `bimowl test examples/residential-6 --final`
- Open: no list of plans that changed since they were drawn: a command knows nothing of the one before it

### phase-30/02-what-hangs-over-a-room — done (a60d7e1)
- What exists: crate `bimowl-ceilings` (`over`, `Over { things, under, needs, has, may }`, `drops`, `warnings`), crates/bimowl-cli/src/over.rs (`seen`: the note of `check`, `line`: `show` of a room); `bimowl_pipes::warnings` takes the drops, so that W0592 and W0599 name one
- Next step will use: `Over`, `layers::ceilings` in bimowl-geom, the points of bimowl-points on ceilings, crates/bimowl-draw/src/airs.rs as the pattern of a sheet
- Run: `cargo test -p bimowl-ceilings`, `bimowl show examples/residential-6 'L02/space/*'`
- Decision: D-251
- Open: ducts are not led lower in 3D and IFC; written runs are not told to go under something

### phase-30/03-the-plan-of-ceilings — done (59c8d77)
- What exists: `draw --ceilings` (crates/bimowl-draw/src/ceilings.rs: `draw`, `tags`, `told`, `levels`), `For::Ceilings`, `View::Ceilings`, kind 15 in the set; sheets of the villa, the office and residential-6 looked at
- Found on the way: the grille of extract hung on the light, so it is 400 mm beside it (`above` in bimowl-air); the row under a plan could push it to a smaller scale after its words had their places (`--power` too)
- Next step will use: `layers::ceilings` in bimowl-geom, `edges` and `all` of ceilings.rs, `Over` of bimowl-ceilings
- Run: `cargo test -p bimowl-draw --test ceilings`, `bimowl draw examples/office --level L01 --ceilings -o a.svg`
- Decision: the set has it only where a `finish … ceiling` or a `points` line is written, as every room has a usual light
- Open: patterns of tiles or boards on ceilings; lights in rows are not placed by themselves
