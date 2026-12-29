# Phase 27 history

### phase-27/01a-waste-nobody-has-to-look-for — done (03ed58b)
- What exists: `covers`, `least`, `Steep.under` (all rooms) in bimowl-pipes/src/waste.rs; `heat --pipes` says `230 mm under the slab` for each level; W0592 names all ceilings at once; the note of `check` tells rooms no ceiling can hide it in apart
- Next step will use: `furnish --dressed` (bimowl-layout/src/sets.rs `dress`), W0584, W0578, W0502 in bimowl-lint
- Run: `cargo test -p bimowl-cli --test cli waste_in_sight`
- Open: which side of a new bath would drain clear of a room is not said; the radiator that goes with its room was told already (01b)

### phase-27/01b-small-things-the-runs-met — done (5fa0ebf)
- What exists: W0541 for a piece over a hole of 800 or more in the floor (`holes` in usable.rs), W0502 `it stops 40 short of …` (`short`), `Room::low`: no curtains or pictures at a wall lower than 2000 under a slope; the forms name the window of a dormer; W0584 says that `rooms` takes no `under roof`
- Also: `Line::gaps`, `no_room` in bimowl-heat: a strip inside that belongs to no room is named instead of wool (W0578); `set_of`: a bedroom named `child…`, `kid…`, `nursery` gets a single bed
- Next step will use: the pipes found again after `works` (bimowl-pipes, bimowl-works)
- Seen: the run attic-new/sonnet-3 has a radiator over the stair, which nobody had noticed; it is never right now
- Run: `cargo test -p bimowl-lint -p bimowl-layout`
