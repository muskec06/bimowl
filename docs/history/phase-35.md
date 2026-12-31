# Phase 35 history

### phase-35/01-decibels-of-a-type — done (10049d5)
- What exists: `sound Rw 52 C -2 Ctr -6 [Lnw 78] by "…"` of walls, slabs, doors, windows (`Types::sound`, `Sound::{value, read, meets}`); `rule wall sound min Rw 52 with C [for] [between] [from]` (`Project::sounds`), W0613 in crate `bimowl-sound`; `AcousticRating` both ways
- `bimowl_sides::rules::{lies, faults, Fault}` and `PartRule<T: Ask>` serve fire and sound alike; `Fault::sides` are the rooms of the first
- Next step will use: `bimowl_sides::pieces` (`Piece { element, host, sides, area }`), `Types::sound`, volumes of rooms from `qto`
- Run: `cargo run -q -p bimowl-cli -- check tests/fixtures/sound`
- Decision: D-281
- Open: a wall with a door in it is judged without the door until 02; `rules tr` and `forms` say nothing of sound yet (05)

### phase-35/02a-from-room-to-room — done (a4cf196)
- What exists: `bimowl sound <model> [--all] [--json]`; `bimowl_sound::{pairs(p, g, t) -> Vec<Pair>, through, level}`, `Pair::{dnt, weakest, open}`; `bimowl_fire::open_between`; `Exact::{logarithm, exponential, decades}` in bimowl-math; docs/SOUND.md
- Next step will use: `Pair::parts`, `Types::{density, layers}` for mass, `bimowl_sides::pieces`; examples 2.4.1 and 2.4.2 of RR-331 are named in 02b with their numbers
- Run: `cargo run -q -p bimowl-cli -- sound tests/fixtures/sound`
- Open: ways round are not in it (02b); in examples/residential-6 the wall `corr-n` ends 350 mm under the slab, so its flats are open to the corridor

### phase-35/02b-ways-round — done (f1348c7)
- What exists: crates/bimowl-sound/src/round.rs: `round(parts, &Edge)`, `Shell::{beside, over, ways}` find the edges of a wall or floor between two rooms; `Pair::{dnt, direct, by_round, left}`; docs/SOUND.md says how and how right
- Next step will use: `Sound::lnw`, `Pair::volume`, pieces of slabs between rooms (`sides[0]` below), `Shell::over` for walls under a floor
- Run: `cargo run -q -p bimowl-cli -- sound tests/fixtures/sound`
- Decision: D-282
- Open: ways by light walls are only named ("at most"); the rule on DnT,w is in 05; `corr-n` of residential-6 ends 350 mm under the slab; no measured building was compared
