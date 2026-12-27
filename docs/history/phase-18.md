# Phase 18 history

### phase-18/01-doors-that-open — done (8ea1721)
- What exists: crates/bimowl-lint/src/usable/stairs.rs (`ends` W0566, `glass` W0567, `steep` W0568); usable.rs `swings` (W0542 also stairs and leaves that meet, on levels without rooms too); `into <room>` for doors (`Door.into`, `opens_to` in resolve/rooms.rs, `leaves` in bimowl-geom)
- Evals: Opus runs of homes-new and plot-new (best plans so far, over the call limit); six older live runs now fail, six references mended; `given` in scripts/eval.py leaves out warnings the start has itself
- Next step will use: `draw`/`set` text through one list of words per language
- Run: cargo test -q -p bimowl-lint --lib
- Decision: D-179, D-180
- Open: `at` counts from the wall's start, so on the north and west side of a `loop` it counts from the far end of `between A and B` (it misled our own references); the hinge side of a leaf cannot be chosen; IFC door swing does not follow `into`
