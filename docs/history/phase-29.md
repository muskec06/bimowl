# Phase 29 history

### phase-29/01-what-the-runs-met — done (17a1d05)
- What exists: `rule circuit cable max <mm>` (`Services::cable`, W0597 in `bimowl_power::warnings`), `circuits::told` for `test --final`, `not_again` in bimowl-cli/src/main.rs, hint `socket x2`
- Seen: the washer of a flat is 16.7 m from its board by hand and by W0597; `furnish` near the shaft gained nothing (7.4 m before and after) and was taken out again
- Next step will use: `Services::needs`, `bimowl_core::model::Services`, the air of `bimowl-heat`, windows of bimowl-lint
- Run: `cargo test -p bimowl-power a_board`, `cargo test -p bimowl-cli --test cli a_finished`
- Open: agents still look at `circuits` and every plan after each change

### phase-29/02-air-of-rooms — done (1826cd3)
- What exists: crate `bimowl-air` (`rooms`, `Room::{aired, riser, stale}`, W0598 in `warnings`), `rule room window min`, `rule room extract min`, `bimowl air [--json]`, both in `rules tr` / `rules de`
- Seen: `rules tr` named the ten inner baths of residential-6, which had neither window nor shaft for air; its risers are `for … air` now; flats-40 has 312 baths, 4.5 to 6.1 m from a riser
- Next step will use: `Room.{extract, shaft, duct}`, the lattice of bimowl-pipes/src/way.rs, `rule duct speed`
- Run: `cargo test -p bimowl-air`, `bimowl air examples/residential-6`
- Decision: D-249
- Open: size of an air shaft (0.60 x 0.60, PAİY 32(3)) is not checked; the air `heat` counts is another number (`rule room air`)
