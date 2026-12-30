# Phase 30 history

### phase-30/01-what-the-runs-met — done (fa5c5c2)
- What exists: `Ground::Touch` and `HALF_IN` in bimowl-pipes/src/way.rs (ducts keep 120 mm off walls), `shafts` and `boxed` in bimowl-lint/src/usable.rs (W0541 and W0542 know shafts without walls of their own), `unheated` in bimowl-cli/src/main.rs, `air::told`
- Found on the way: a toilet in the shaft of the villa and doors that open into one in four tasks, put right; house-pipes/sonnet-1 now fails for its basin in the shaft
- Next step will use: `bimowl_pipes::{seen, least, may, parts_of}`, `bimowl_air::{passed, untold, parts_of}`, `waste_seen` in bimowl-cli/src/main.rs
- Run: `cargo test -p bimowl-air ducts_do_not`, `bimowl test examples/residential-6 --final`
- Open: no list of plans that changed since they were drawn: a command knows nothing of the one before it

### phase-30/02-what-hangs-over-a-room — done (a60d7e1)
- What exists: crate `bimowl-ceilings` (`over`, `Over { things, under, needs, has, may }`, `drops`, `warnings`), crates/bimowl-cli/src/over.rs (`seen`: the note of `check`, `line`: `show` of a room); `bimowl_pipes::warnings` takes the drops, so that W0592 and W0599 name one
- Next step will use: `Over`, `layers::ceilings` in bimowl-geom, the points of bimowl-points on ceilings, crates/bimowl-draw/src/airs.rs as the pattern of a sheet
- Run: `cargo test -p bimowl-ceilings`, `bimowl show examples/residential-6 'L02/space/*'`
- Decision: D-251
- Open: ducts are not led lower in 3D and IFC; written runs are not told to go under something

### phase-30/03-the-plan-of-ceilings — done (59c8d77)
- What exists: `draw --ceilings` (crates/bimowl-draw/src/ceilings.rs: `draw`, `tags`, `told`, `levels`), `For::Ceilings`, `View::Ceilings`, kind 15 in the set; sheets of the villa, the office and residential-6 looked at
- Found on the way: the grille of extract hung on the light, so it is 400 mm beside it (`above` in bimowl-air); the row under a plan could push it to a smaller scale after its words had their places (`--power` too)
- Next step will use: `layers::ceilings` in bimowl-geom, `edges` and `all` of ceilings.rs, `Over` of bimowl-ceilings
- Run: `cargo test -p bimowl-draw --test ceilings`, `bimowl draw examples/office --level L01 --ceilings -o a.svg`
- Decision: the set has it only where a `finish … ceiling` or a `points` line is written, as every room has a usual light
- Open: patterns of tiles or boards on ceilings; lights in rows are not placed by themselves

### phase-30/04a-a-border — done (33a88ee)
- What exists: `finish … ceiling board drop 100 border 600 drop 300` (`Border` in bimowl-core, `layers::border`, `layers::split`, `poly::inset` in bimowl-geom), W0600; read back from IFC (`border` in bimowl-ifcin/src/worn.rs)
- One Part with two solids: the field first, then the band round it, as deep as the edge is high; the takeoff adds that edge
- Next step will use: `layers::border` (ring, height, height of the edge) for a strip of light along the ring
- Run: `cargo test -p bimowl-geom border`, `cargo test -p bimowl-draw --test ceilings`
- Decision: the band is measured from the faces of the walls, also where the room is drawn to the axes (D-252)
- Open: a border on some sides only; the drop that hides ducts looks at the field, not at the band

### phase-30/04b-light-and-pictures — done (2556b79)
- What exists: `border … cove` (`Border::cove`), field over a trough, lip and strip of light (`layers::Edge`, `border` in bimowl-geom/src/layers.rs), the point `<room>.cove` (bimowl-points/src/own.rs), `light-strip` in the takeoff, read back from IFC
- The living room of the villa has one, as low as its beam; W0526 looks at the border for doors and windows and lets a beam pass that is no lower
- Next step will use: `split` and `Edge`; `over_of` in bimowl-ceilings, `steep`, `seen`, `loose` in bimowl-pipes/src/waste.rs, which compare with `drop` alone
- Run: `cargo test -p bimowl-geom border`, `bimowl render examples/villa --shot lounge`
- Decision: no body for the strip in IFC, its light is a fixture there as all points are
- Open: a price for `light-strip` in the lists of the examples

### phase-30/04c-a-strip-that-hides — done (f32dccf)
- What exists: `border <side> <width> …` (`Along`, `Border::side`), `Edge { line, closed, … }` and `layers::drop_at` (how far a ceiling hangs at a place), read back from IFC
- `Over::strip` finds the narrowest strip along one wall that hides all; `check`, `show`, W0592 and W0599 write it out; `Over::has` is the ceiling where things are
- Next step will use: `bimowl show <model> "L00/space/*"`, `draw --ceilings`; the unplaced idea of a task: a hall under a bath with a rule for its height
- Run: `cargo test -p bimowl-ceilings`
- Decision: D-253
- Open: strips of two walls in one room; a strip wider than 1200 is not proposed

### phase-30/05-phase-end — done (74731b1)
- What exists: task `house-ceilings` with its reference run; runs opus-1, sonnet-1 of it and opus-2, sonnet-2 of `house-air`; docs/steps/phase-31; docs/reports/2026-12-30-phase-30-phase-end.md
- Mended: the light of a room beside a strip hangs in the middle of what is high (`middle_of` in bimowl-points), a strip of light ends at the faces of the walls; a task whose `expect` the start does not meet needs no other brief (scripts/eval.py)
- Next step will use: `Over::strip`, `needs` and `hangs` in bimowl-pipes/src/waste.rs, `suggest`-like places in bimowl-cli `furnish`, FORMS topics
- Run: `python3 scripts/eval.py house-ceilings`
- Decision: D-254
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md

## Phase 30

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](../steps/phase-30/01-what-the-runs-met.md) | done | fa5c5c2 |
| [02-what-hangs-over-a-room](../steps/phase-30/02-what-hangs-over-a-room.md) | done | a60d7e1 |
| [03-the-plan-of-ceilings](../steps/phase-30/03-the-plan-of-ceilings.md) | done | 59c8d77 |
| [04a-a-border](../steps/phase-30/04a-a-border.md) | done | 33a88ee |
| [04b-light-and-pictures](../steps/phase-30/04b-light-and-pictures.md) | done | 2556b79 |
| [04c-a-strip-that-hides](../steps/phase-30/04c-a-strip-that-hides.md) | done | f32dccf |
| [05-phase-end](../steps/phase-30/05-phase-end.md) | done | 74731b1 |
