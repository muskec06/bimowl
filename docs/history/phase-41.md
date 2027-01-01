# Phase 41

### phase-41/01-the-way-of-a-car — done (HASH137)
- What exists: crate `bimowl-cars`: `cars(p, g)` → `Cars {turn, rows, ramps, shut}`, `Way {In(changes), Hard, Tight, Cut}`, W0625 in `warnings`; `drive.rs` (a car by its rear axle, 24 looks, half a metre or 15 degrees a move), `ground.rs` (distances on cells of 250 mm); `bimowl cars <model> [--json]`; `rule parking turn min`
- Next step will use: `geom::Slope` (`top`, `slices`, `winding`), `headroom` in bimowl-lint, `cars::narrow`
- Run: `bimowl cars examples/podium-tower`, `cargo test -p bimowl-cars`
- Decision: D-316: the car is bimowl's own (4800 x 1800, turns within 5800), one in every other bay, backing up on the way allowed but told
- Open: the ground outside counts as free and level; the way out and two cars that meet are not looked at
