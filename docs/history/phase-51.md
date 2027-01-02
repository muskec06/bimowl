# Phase 51

### phase-51/04-phase-end — done (8225cbd)
- What exists: runs office-interior opus-10 and sonnet-10, shapes-new opus-1 and sonnet-3; docs/reports/2027-01-02-phase-51-phase-end.md; docs/steps/phase-52
- Next step will use: `Target::Wall` and `stretch` (`resolve/elements.rs`), `numbered` walls `drum.1` to `drum.4`
- Run: `python3 scripts/eval.py office-interior shapes-new`
- Decision: D-357
- Open: a room with a round room inside is left out of the coloured plan's list (52/02)

### phase-51/03 said in time — done (b1a1733)
- What exists: E0145 with width, length, steps and landing at once; `room_ring` (`rooms.rs`) takes a region without a room, for `door … into`; `bimowl forms styles`; `style::{DRY, WET}`; W0541 ends `, by N mm` (`deep`, `usable.rs`)
- A style now also covers landing, dressing, cafe, canteen, restaurant and library; it says itself what it leaves bare
- Run: `cargo run -q -p bimowl-cli -- forms styles`
- Open: "reaches out of" a room still has no millimetres

### phase-51/02-offices-one-works-in — done (734d887)
- What exists: places `across` and `spread [by n] [look side]` (`PiecePlace::Across`, `Spread`, `furniture::spread`); what goes by several goes by each (`PieceItem::all`); sets private and cafe, islands for six desks and more in `bimowl_layout::sets`
- Next step will use: `turning` in resolve/elements.rs, W0541 in usable.rs, `forms` in the CLI, `style::styles`
- Run: `cargo run -q -p bimowl-cli -- forms furniture`
- Decision: D-356
- Open: `spread` takes the box of the room (L-shaped rooms: W0541 tells); pendants may meet lamps in rows (W0575)

### phase-51/01-what-a-picture-shows — done (8233162)
- What exists: `told::picture` in the CLI (`shots` says what each picture shows, in per cent, and what is not in it), `svg::shares`; `pools` in shots.rs (a shot from outside without `distance` has the pool in it); `Patch::path`, skylights in `stats`, trees by side in `--site --tell`
- Next step will use: `PiecePlace`, `PieceItem::pieces`, `furniture::frames`, `bimowl_layout::sets`
- Run: `cargo run -q -p bimowl-cli -- shots examples/villa`
- Decision: always said, no `--tell`: two lines for a shot
- Open: a hedge before the camera is told as part of the picture, not as a fault

### phase-51/00-light-in-pictures — done (4bb72ae)
- What exists: `Light` in svg.rs of bimowl-glb (mood, inside; `colour`, `sky`): dusk with a dark sky, lit windows, warm rooms; overcast grey; faces of lamps bright in every mood; glass partitions clear from inside
- Next step will use: `svg::write_shot` (its faces and `front`), `shots::camera`, `Patch`
- Run: `cargo run -q -p bimowl-cli -- shots examples/villa -o out`
- Decision: none
- Open: every window is lit at dusk; a garden lamp lights nothing round it

## Phase 51 steps

| Step | File | Status |
| --- | --- | --- |
| 00 Light in pictures | 00-light-in-pictures.md | done |
| 01 What a picture shows | 01-what-a-picture-shows.md | done |
| 02 Offices one works in | 02-offices-one-works-in.md | done |
| 03 Said in time | 03-said-in-time.md | done |
| 04 Phase end | 04-phase-end.md | done |
