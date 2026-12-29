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

### phase-28/02b-how-much-a-circuit-takes — done (b3d74ea)
- What exists: `rule circuit lights|sockets max N [for <use>]` (`StmtKind::Circuit`, `Services::{lights, sockets}`), `fill` in bimowl-power takes a limit for each room
- Next step will use: `Board.circuits`, `When` of `rule … from N storeys` as the pattern for `from 50 m2`, assets/rules
- Run: `cargo test -p bimowl-power`
- Decision: article 52 is read now (mevzuat.gov.tr, whole): 9 lights and 7 sockets are its numbers, `rules tr` has them
- Open: it asks for two circuits of lights in a home; we make one where one is enough (02c)
