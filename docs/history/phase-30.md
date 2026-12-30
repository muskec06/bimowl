# Phase 30 history

### phase-30/01-what-the-runs-met — done (fa5c5c2)
- What exists: `Ground::Touch` and `HALF_IN` in bimowl-pipes/src/way.rs (ducts keep 120 mm off walls), `shafts` and `boxed` in bimowl-lint/src/usable.rs (W0541 and W0542 know shafts without walls of their own), `unheated` in bimowl-cli/src/main.rs, `air::told`
- Found on the way: a toilet in the shaft of the villa and doors that open into one in four tasks, put right; house-pipes/sonnet-1 now fails for its basin in the shaft
- Next step will use: `bimowl_pipes::{seen, least, may, parts_of}`, `bimowl_air::{passed, untold, parts_of}`, `waste_seen` in bimowl-cli/src/main.rs
- Run: `cargo test -p bimowl-air ducts_do_not`, `bimowl test examples/residential-6 --final`
- Open: no list of plans that changed since they were drawn: a command knows nothing of the one before it
