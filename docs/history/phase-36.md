# Phase 36 history

### phase-36/01-damp-in-a-wall — done (a729188)
- What exists: `crates/bimowl-heat/src/damp.rs` (`damp`, `wet`, `Wet`, `Damp`, W0616), `vapour <material> 8 | sd 100` (`Types::vapour`), `bimowl heat --damp`, docs/HEAT.md
- Next step will use: `bimowl_heat::need(p, g, e, at, net)` at the mean degrees of a month, `site cold` in lang/parser.rs as a pattern for `site months`
- Run: `cargo run -q -p bimowl-cli -- heat examples/residential-6 --damp`
- Decision: D-287
- Open: DIN 4108-3 read only as ubakus.de retells it; a planted roof or one with its water above the insulation is told, but asks for a simulation
