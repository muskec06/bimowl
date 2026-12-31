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

### phase-35/03-steps-and-floors — done (13efbc9)
- What exists: crates/bimowl-sound/src/steps.rs: `Step::level` (L'nT,w), `by_walls` (K), `heard`; `bimowl_sound::rooms(p, g, t) -> (Vec<Pair>, Vec<Step>)` in place of `pairs`; `Sound::dlw`, `RoomFinish::takes` (`finish … floor carpet dLw 24`)
- Next step will use: `rooms()` for who lies beside and over whom, `bimowl_sides::Names::{home, tie, say}`, annex 2 of the regulation (docs/steps/phase-35/numbers.md)
- Run: `cargo test -q -p bimowl-sound`
- Decision: D-283
- Open: a limit for steps is a rule of 05; steps heard beside or aslant and the `dLw` of a finish in IFC are left out; table 3.5 of 2018 has not been read

### phase-35/04-noisy-beside-quiet — done (82d3012)
- What exists: crates/bimowl-sound/src/beside.rs: `beside(p, g, origins)` gives W0614 (lift, riser, loud uses, wet rooms of other homes by rooms to sleep in); `rule quiet <uses> from <lift, riser, wet, uses>` / `rule quiet none` → `Services::quiet`
- Next step will use: `bimowl_sound::rooms` for `rule room sound min DnT` and `rule room steps max` (W0615 is free), numbers.md for `rules tr` (class I rooms as `rule quiet`)
- Run: `cargo test -q -p bimowl-sound loud`
- Decision: D-284
- Open: examples gave one find, a kitchen by a bedroom in `bend`, let be by its own rule; shops under homes are not told without a rule; table 3.5 of 2018 has not been read

### phase-35/05-rules-and-a-list — done (93d47cf)
- What exists: crates/bimowl-sound/src/judge.rs: `judged` (W0615), `asked`, `by_room`, `note`; `Project::calms: Vec<PartRule<Calm>>` from `rule room sound min DnT … [door …]` and `rule room steps max … of … over …`; sheet crates/bimowl-draw/src/sound.rs (`draw --sound`, `fire::{marks, place}` shared); `sound --csv`
- Next step will use: `rules tr` with types that say dB, for the live task; docs/RULES.md "Sound" for what is not judged
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/sound --level L00 --sound`
- Decision: D-285
- Open: steps beside and aslant, class D for works by itself, the new annex 4 and hotels, dormitories, hospitals are left out; a way round by a wall that says no C now counts with its Rw

### phase-35/06-phase-end — done (fee61b6)
- What exists: live task `residential-quiet` (start evals/start/residential-6-quiet), `forms sound`, `bimowl_sound::nowhere` (a note of `check`), the home listens (`Pair::rooms[1]`); docs/reports/2026-12-31-phase-35-phase-end.md; steps of phase 36
- Next step will use: `bimowl_heat::{envelope, stuff}`, layers from outside to inside, `conducts` in lang/parser.rs
- Run: `cargo run -q -p bimowl-cli -- forms sound`
- Decision: D-286
- Open: no live run within its 32 calls; two walls one behind the other count side by side; a wall that crosses under beams has to be cut into pieces by hand (C0001 against W0615)

## Phase 35 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-decibels-of-a-type](../steps/phase-35/01-decibels-of-a-type.md) | done | 10049d5 |
| [02a-from-room-to-room](../steps/phase-35/02a-from-room-to-room.md) | done | a4cf196 |
| [02b-ways-round](../steps/phase-35/02b-ways-round.md) | done | f1348c7 |
| [03-steps-and-floors](../steps/phase-35/03-steps-and-floors.md) | done | 13efbc9 |
| [04-noisy-beside-quiet](../steps/phase-35/04-noisy-beside-quiet.md) | done | 82d3012 |
| [05-rules-and-a-list](../steps/phase-35/05-rules-and-a-list.md) | done | 93d47cf |
| [06-phase-end](../steps/phase-35/06-phase-end.md) | done | fee61b6 |
