# Phase 41

## Steps

| Step | File | Status |
| --- | --- | --- |
| 01 The way of a car | 01-the-way-of-a-car.md | done |
| 02 Slopes for cars | 02-slopes-for-cars.md | done |
| 03 Turning into a bay | 03-turning-into-a-bay.md | done |
| 04 The sheet of cars | 04-the-sheet-of-cars.md | done |
| 05 Phase end | 05-phase-end.md | done |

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
