# Phase 28 history

### phase-28/01-what-the-runs-met — done (89e9cc5)
- What exists: `waste::{under, loose}` (metres of waste over each room, stubs under 300 mm left out, ceilings lower than need be), `Seen.long`, `Seen.from`; the note of `check` has the drop; `works` says where a door was and sums pipes by what they carry (`gone`, `listed`)
- Next step will use: `bimowl_points::points`, `bimowl_homes::homes`
- Run: `cargo test -p bimowl-cli --test cli waste_in_sight`
- Open: crowded sizes of pipes on plans go to 28/04

### phase-28/02a-circuits — done (89e9cc5)
- What exists: crate `bimowl-power` (`circuits`, `Found`, `Board`, `Circuit`, `LIGHTS`, `SOCKETS`), `bimowl circuits [--json]` in bimowl-cli/src/circuits.rs, shape `fuseboard` (IfcElectricDistributionBoard)
- Next step will use: `fill` and the two numbers; `StmtKind` of `rule … max` in lang/parser.rs near line 1806; assets/rules
- Run: `bimowl circuits examples/villa` (14 circuits), `cargo test -p bimowl-power`
- Decision: D-243
- Open: the villa has the only `fuseboard` of the examples
