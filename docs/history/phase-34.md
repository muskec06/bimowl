# Phase 34 history

### phase-34/01-what-lies-between — done (HASH80)
- What exists: crate `bimowl-sides` (`pieces(p, g, t) -> Vec<Piece>`: `sides: [Side; 2]`, `area`, `host`; `sums`, `Names::tie`: one home, two homes, shared), `qto --by between` and the `between:` line of `show` (crates/bimowl-cli/src/between.rs)
- Next step will use: `Piece`, `Tie`, docs/steps/phase-34/numbers.md
- Run: `bimowl qto tests/fixtures/flats-40 --by between`
- Decision: `heat` keeps its own search, a test holds both together (D-272)
- Open: shafts that are no `space` read `no room`; a wall under a roof counts as `qto` measures it
