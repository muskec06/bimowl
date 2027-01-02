# Phase 52

### phase-52/04-phase-end — done (0cd449b)
- What exists: runs shapes-new opus-2 and sonnet-4, residential-budget opus-1 and sonnet-2; docs/reports/2027-01-02-phase-52-phase-end.md; docs/steps/phase-53; of several `--for` each is for the room right before it; a counter stands beside the rug
- Next step will use: `falls.rs` (W0572), `reach` and `named` in `resolve/heads.rs`, `docs/FORMS.md` stairs
- Run: `python3 scripts/eval.py shapes-new residential-budget`
- Decision: D-362
- Open: `--also "shots . -o pics"` is refused, `shots` gives nothing without a `shot` line (53/01)

### phase-52/03-rooms-that-receive — done (53753c7)
- What exists: `Gap::out` (bimowl-lint), `Room::entrances`, `across`, `between` in bimowl-layout (counter to the entrance, seats in its sight and not in the way); `furnish_for` (several `--for`, each for the room before it); places of single pieces at no wall and `hung N` in `draw --room --tell`; W0543 with the mm to move or a narrower chair, W0541 "reaches out" with mm
- Next step will use: `scripts/eval-live.py prepare|finish`, a frozen binary
- Run: `cargo run -q -p bimowl-cli -- furnish evals/tasks/office-interior/start reception open --for 14 cafe --for 8`
- Decision: D-361; report docs/reports/2027-01-02-phase-52-interim.md
- Open: the MCP tool takes one number for all rooms of a call

### phase-52/02-areas-that-agree — done (f428715)
- What exists: `bimowl_geom::hollow` (`cut`: a room that stands in another and is less than half of it is taken out of its floor; `holes`, `stands`); `holes` of `Room` in `colour.rs` (fill, patterns, label beside the inner room); `also` in `numbers.rs` (`--final`: ridge over the top level, area between walls); `bimowl_areas::nameless_at` (`areas` says near which axes a part has no name, or that it is strips no wider than a wall)
- Next step will use: `counter`, `seats` and `dress` in `bimowl-layout/src/sets.rs`; `walls` in `bimowl-draw/src/tell.rs`
- Run: `cargo run -q -p bimowl-cli -- areas examples/residential-6`
- Decision: D-360
- Open: a room cut by the edge of another is still counted in both

### phase-52/01-beams-that-find-their-columns — done (c8545e8)
- What exists: `resolve/heads.rs` (`reach`: ends at the foot of a leaning column of the storey below move to its head; `named`: `beam B from leg-1 to leg-2`); beams in several parts; `ends_at` and `LEDGE` in bimowl-structure (a beam may end on the end of a wall); `beside_it` (hints of W0515, W0516)
- Next step will use: `Profile::holes`, `nest` in bimowl-qto, `nets` in bimowl-homes, `rooms` in `colour.rs`
- Run: `cargo run -q -p bimowl-cli -- forms shapes`
- Decision: D-359
- Open: a column of the next storey is not put on the head of the one that leans below it

### phase-52/00-round-rooms-and-curved-fronts — done (74ada9c)
- What exists: `in <wall> facing ne` for doors, windows, openings (`Clause::Facing`, `Target::Facing`, `resolve/facing.rs`: `find`, `turn`, `in_parts`); E0111 names the parts of a wall; `forms shapes`
- Next step will use: `finish` in `resolve/elements.rs` (where `facing::turn` is called), `carried` in bimowl-structure
- Run: `cargo run -q -p bimowl-cli -- forms shapes`
- Decision: D-358
- Open: doors that open `into` a room are not aimed by `facing`; no `facing` for the leaf of a railing


## Phase 52 steps

| Step | File | Status |
| --- | --- | --- |
| 00 Round rooms and curved fronts | 00-round-rooms-and-curved-fronts.md | done |
| 01 Beams that find their columns | 01-beams-that-find-their-columns.md | done |
| 02 Areas that agree | 02-areas-that-agree.md | done |
| 03 Rooms that receive | 03-rooms-that-receive.md | done |
| 04 Phase end | 04-phase-end.md | done |
