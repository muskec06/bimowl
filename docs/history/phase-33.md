# Phase 33 history

### phase-33/01-what-the-runs-met — done (5caf65e)
- What exists: `bimowl_ceilings::{words, lines}` and `Over::field` (a strip with a little ceiling beside it); shafts.rs `stands` (what is there does), places.rs `kept` (a shaft that leaves the pieces alone comes first); casings.rs `by_casing`/`reach` (casings of two shafts meet); `Steep::there`; `clear_of` in draw/ceilings.rs
- Next step will use: `Loader` in bimowl-core/src/resolve/files.rs, `lamp` in lang/parser.rs, `Types::lamps`
- Run: `bimowl furnish evals/tasks/house-ceilings/start house.shower --pipes`
- Open: a radiator written again where one stood already stood in `works`; the note of rooms removed says so now. Lamps, switches and cables are named as not in the cost of works, not priced

### phase-33/02-files-of-lamps — done (HASH70)
- What exists: crate `bimowl-photo` (`read(&[u8]) -> Photo`: `candela(around_from_length, up)`, `beam`, `down`), crate `bimowl-math`; `Loader::bytes`, crates/bimowl-core/src/resolve/lamps.rs, `Types::photos`; E0150, W0606; `light --file`; tests/fixtures/lamps with files made by scripts/lamp-files.py
- Next step will use: `Types::photos`, `bimowl_light::Room`, `bimowl_points::lamp`
- Run: `bimowl light --file tests/fixtures/lamps/lamps/spot.ies`
- Decision: D-266
- Open: only type C is read; a negative width as a round opening, the number of 2019 and 0 degrees along an IES lamp are from what we know, not from a page read; tried on files of our own only, those of makers are with the owner
