# Phase 16 history

### phase-16/01-size-before-shape — done (4305848)
- What exists: `bimowl_brief::eval::size` (hint under a cost over the budget: floor against rooms asked for); W0557 (`dark_balconies` in crates/bimowl-lint/src/lib.rs); `schedule` and `people` in bimowl-mcp; the prompt sizes a new building before it is drawn; `unnumbered` in resolve/rooms.rs (`bedroom-2` is a bedroom); `bimowl_homes::home_of` (two bedrooms in one `rooms` line belong to their home; they were lost before).
- Six live runs: wing-new at 1.6 to 1.9 M of 2 M in all four (3.6 M once before), Sonnet 2/2, Haiku 1/2; homes-new Haiku 1/1 in 16 calls, Sonnet 0/1 (33 calls of 30).
- Next step will use: footings in crates/bimowl-core/src/resolve/footings.rs, W0550/W0551 in crates/bimowl-structure/src/presize.rs
- Run: `python3 scripts/eval.py wing-new homes-new`
- Decision: D-165
- Open: Sonnet writes the whole file again instead of using `edit` and asks for `check` and `clash` after `test --final`
