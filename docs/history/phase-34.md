# Phase 34 history

### phase-34/01-what-lies-between — done (8142cbf)
- What exists: crate `bimowl-sides` (`pieces(p, g, t) -> Vec<Piece>`: `sides: [Side; 2]`, `area`, `host`; `sums`, `Names::tie`: one home, two homes, shared), `qto --by between` and the `between:` line of `show` (crates/bimowl-cli/src/between.rs)
- Next step will use: `Piece`, `Tie`, docs/steps/phase-34/numbers.md
- Run: `bimowl qto tests/fixtures/flats-40 --by between`
- Decision: `heat` keeps its own search, a test holds both together (D-272)
- Open: shafts that are no `space` read `no room`; a wall under a roof counts as `qto` measures it

### phase-34/02-minutes-of-a-type — done (2f8c00f)
- What exists: `type … fire REI 90 by "…"` (`Types::fire`, `Fire::meets/read/letters`), `rule wall fire min EI 60 [for] [between home and others] [from n storeys]` (`Project::fires`, `FireRule`), crate `bimowl-fire` (`warnings`, W0609), `FireRating` out and in, `holds` in `qto`, minutes in lists of doors and windows
- Next step will use: `bimowl_sides::pieces`, `Types::fire`, `Fire::meets`
- Run: `cargo run -q -p bimowl-cli -- check tests/fixtures/fire`
- Decision: D-273
- Open: the plan coloured by minutes is in 03b; `rule wall … for bearing` is not there; a rule between two uses says nothing where they lie open to each other
