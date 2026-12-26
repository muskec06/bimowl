# Phase 16 history

### phase-16/01-size-before-shape — done (4305848)
- What exists: `bimowl_brief::eval::size` (hint under a cost over the budget: floor against rooms asked for); W0557 (`dark_balconies` in crates/bimowl-lint/src/lib.rs); `schedule` and `people` in bimowl-mcp; the prompt sizes a new building before it is drawn; `unnumbered` in resolve/rooms.rs (`bedroom-2` is a bedroom); `bimowl_homes::home_of` (two bedrooms in one `rooms` line belong to their home; they were lost before).
- Six live runs: wing-new at 1.6 to 1.9 M of 2 M in all four (3.6 M once before), Sonnet 2/2, Haiku 1/2; homes-new Haiku 1/1 in 16 calls, Sonnet 0/1 (33 calls of 30).
- Next step will use: footings in crates/bimowl-core/src/resolve/footings.rs, W0550/W0551 in crates/bimowl-structure/src/presize.rs
- Run: `python3 scripts/eval.py wing-new homes-new`
- Decision: D-165
- Open: Sonnet writes the whole file again instead of using `edit` and asks for `check` and `clash` after `test --final`

### phase-16/02-depths-and-punching — done (9fb110b)
- What exists: `deep` on `footing … under` (`Footing::deep`, stems in crates/bimowl-geom/src/footings.rs, `Item::soles`); no footing over a floor of a lower level (resolve/footings.rs); W0558 (`soil::steps`, `rule footing slope`); punching (crates/bimowl-structure/src/punch.rs, `rule slab punching`, reported as W0518); `TakeDown::on_rafts`; every step of a slope is ground (`Earth`).
- tests/fixtures/halfcellar agrees with a hand calculation; roofs of tower-30 and residential-6 got beams, the raft of the tower 2200 of margin.
- Next step will use: `Pitched` in crates/bimowl-geom/src/roof.rs, `Item::voids`
- Run: `target/debug/bimowl structure tests/fixtures/halfcellar`
- Decision: D-166
- Open: columns on pads and rafts are not checked for punching; a strip does not step down to a deeper one by itself (W0558 says so)
