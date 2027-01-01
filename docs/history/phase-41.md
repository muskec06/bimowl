# Phase 41

## Steps

| Step | File | Status |
| --- | --- | --- |
| 01 The way of a car | 01-the-way-of-a-car.md | done |
| 02 Slopes for cars | 02-slopes-for-cars.md | done |
| 03 Turning into a bay | 03-turning-into-a-bay.md | done |
| 04 The sheet of cars | 04-the-sheet-of-cars.md | done |
| 05 Phase end | 05-phase-end.md | done |

### phase-41/05-phase-end — done (ea097a8)
- What exists: task `garage-new` with two runs (Opus 19, Sonnet 15 calls, both pass), report docs/reports/2027-01-01-phase-41-phase-end.md, steps of phase 42; a shaft counts as inside for W0573, E0305 lists all kinds, `cars` numbers the bays one only backs into
- Next step will use: docs/steps/phase-42/01-a-way-without-steps.md; `Ground` and `floor` of bimowl-cars, `street.rs` of bimowl-lint, the ways of phase 34
- Run: `BIMOWL=target/release/bimowl python3 scripts/eval.py garage-new`
- Decision: D-319: phase 42, ways without steps
- Open: W0625 for a whole row says "a wider aisle" where the foot of the ramp is too near a wall or core; a topic for lifts in `forms`; the hint of W0572 also names the edge where the stair arrives; W0518 may hint a column that costs a bay

### phase-41/04-the-sheet-of-cars — done (5b063b8)
- What exists: `draw --level B1 --cars` and in `--all` (bimowl-draw `cars.rs`, `View::Cars`, sheet kind 20; layers `A-PRKG-WAYS`, `A-PRKG-NONE`), `bimowl_cars::worst` with the smoothest way (`Car::way`, `swept`), count in words en, tr, de; `bimowl forms cars`
- Fixed: a tree kept cars off by the height of its crown instead of its stem (`Tree::trunk`); three recorded eval runs found it
- Next step will use: evals/tasks/garage-new
- Run: `cargo run -q -p bimowl-cli -- draw examples/podium-tower --level B1 --cars`
- Open: the site plan itself shows no way; a level with bays on the ground has its own sheet

### phase-41/03-turning-into-a-bay — done (7ea50f0)
- What exists: hint of W0625 that names the column or wall without which a car turns in (each near one tried) and the mm that lack (`Way::Tight(Option<Mm>)`, `Cars.blocked`), W0627 bays where no door opens (`Cars.shut_in`); corners of the body and the middle of an arc are exact
- Next step will use: `worst(p, g, level)`, a sheet beside `For::Ways` in bimowl-draw
- Run: `cargo test -p bimowl-cars`
- Open: bays for people in wheelchairs and their way to the lift: no text of a standard is here (docs/NEEDED.md)

### phase-41/02-slopes-for-cars — done (76b3c01)
- What exists: `ramp … ease 3000` (`Ramp::climb`, `Slope.ease`, `kink()`; body by `winding`, guards in three pieces, read back from IFC), W0626 and `rule ramp break max`, W0521 also under ducts, pipes and trays; fixture tests/fixtures/eased
- Next step will use: `cars::into` (`Way::Tight`), `standing`, `Bay`
- Run: `cargo test -p bimowl-lint a_ramp_with_an_ease`, `bimowl draw tests/fixtures/eased --section S -o s.png`
- Decision: D-317: 17.8 % is where the belly of our car touches (120 mm under 2700)
- Open: `site … drive` has no ease and is not asked for its break; an ease longer than a third of the ramp is not read back from IFC

### phase-41/01-the-way-of-a-car — done (21352a1)
- What exists: crate `bimowl-cars`: `cars(p, g)` → `Cars {turn, rows, ramps, shut}`, `Way {In(changes), Hard, Tight, Cut}`, W0625 in `warnings`; `drive.rs` (a car by its rear axle, 24 looks, half a metre or 15 degrees a move), `ground.rs` (distances on cells of 250 mm); `bimowl cars <model> [--json]`; `rule parking turn min`
- Next step will use: `geom::Slope` (`top`, `slices`, `winding`), `headroom` in bimowl-lint, `cars::narrow`
- Run: `bimowl cars examples/podium-tower`, `cargo test -p bimowl-cars`
- Decision: D-316: the car is bimowl's own (4800 x 1800, turns within 5800), one in every other bay, backing up on the way allowed but told
- Open: the ground outside counts as free and level; the way out and two cars that meet are not looked at
