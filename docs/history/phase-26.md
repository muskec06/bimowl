# Phase 26 history

### phase-26/01a-finishes-where-one-means-them — done (628fc4d)
- What exists: `finish hall levels L00 ceiling board drop 230`, `finish house.hall floor oak` (`FinishOn`, `wear_rooms` in core `resolve/mod.rs`; `Types.rooms`)
- Next step will use: `Project::worn(room)` is what a room wears, `Project::finished()` whether any does; never look into `types.finishes` by use again
- Run: `bimowl heat <model> --pipes`: `bimowl_pipes::{seen, cover, may}` give the line that hides waste, or say that `rule room height` forbids it
- Decision: D-234
- Open: `may` counts the clear height without beams; walls of one side of a room still wear one thing

### phase-26/01b-works-that-cost-what-they-cost — done (628fc4d)
- What exists: `coats` in `bimowl-changes/src/works.rs` (share of each face of each room that goes or is new); `L00 finish hall: ceiling board` in `bimowl works`; unpriced things in one line; `Loaded.along` (pieces gone with their room) as a note of `check`
- Next step will use: `Works.down/new/pipes` as before; `Works.t.layers` has faces of rooms that stand
- Run: `cargo test -p bimowl-cli --test cli a_new_ceiling`; `refit-pipes` costs 46,916 instead of a screed too many
- Decision: D-235
- Open: a drop changed by 10 mm is a new ceiling; the IFC status of rooms does not tell new ceilings

### phase-26/01c-small-things-the-runs-met — done (628fc4d)
- What exists: `forms` says a page once; `draw --risers -o r.svg` writes `r-heating.svg` …; `draw --furniture` is answered; `services` points at `heat --pipes` where drains are found; `Field::told` keeps sizes of pipes off names
- Next step will use: `Works.pipes` and `pipes::tell` as they are
- Run: `bimowl draw <model> --level L01 --works --services --png`
- Open: some sizes stand outside the building, by its dimensions, where there is no room inside
