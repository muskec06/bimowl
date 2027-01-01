# Phase 42

### phase-42/03a-a-ramp-to-the-door — done (HASH147)
- What exists: `site paving … ramp south` (`Descent::{Steps,Drive,Ramp}`, `Project::walked`, `Project::for_people`), `rule ramp slope|rise|landing … for people`; `Sort::Ramp` in IFC and back, plan, section, quantities, price book
- Next step will use: `for_people`, `WALKED`/`LEG`/`REST`, `Slope` of bimowl-geom (its `ease` becomes a list of knots: u, z)
- Run: `cargo run -q -p bimowl-cli -- stats tests/fixtures/approach`
- Decision: D-322
- Open: a ramp that turns back on itself needs two pavings; its guard is drawn, a second lower handrail is not

### phase-42/02b-beside-the-handle — done (7a992e9)
- What exists: bimowl-access `beside.rs` (`cramped(p, g) -> Vec<Cramped>`), `rule door beside min 500 [for D90]` (W0630: what stands there, whether the other `hinge` leaves room)
- Next step will use: `ElementData::Ramp`, `SLOPE` of bimowl-access, paving with `steps` and `drive` (geom `terraces`)
- Run: `cargo test -p bimowl-access beside`
- Open: doors of two leaves are not asked; whether the place in front of the leaf is free is W0542 alone

### phase-42/02a-room-to-turn — done (7ad26b8)
- What exists: bimowl-access `turn.rs` (`turns(p, g) -> Vec<Turn>`, `largest`: halves cells to 0.5 mm), `rule room turn min 1500 [for hall | for one wc]`, `rule lift turn min 1500` (W0629: what lacks, which piece stands in it)
- Next step will use: `bimowl_geom::doors::swing`, `bodies` of `turn.rs`
- Run: `cargo test -p bimowl-access room_to_turn`
- Decision: D-321
- Open: a hole in the floor does not end a circle; the clear room under a basin is not known

### phase-42/01-a-way-without-steps — done (8d7d767)
- What exists: crate `bimowl-access` (`access`, `Way::Barred(Vec<Bar>)`, `Access::bars`, `told`; `ground.rs`: one raster of the plot and all floors, fewest bars first), `rule room step max 20 [for office]` (W0628), `bimowl access <model> [--json]`
- Next step will use: `ground::ways` (cells `WIDE`/`SLIM`, `solid`), `bimowl_cars` for the hint that tries without what stands in the way
- Run: `cargo run -q -p bimowl-cli -- access examples/podium-tower`
- Decision: D-320; only a model with the rule is warned
- Open: nearly every example has a step of 150 mm at its door; a curved ramp is one link from end to end; furniture and turning are 02

### phase-42/00-what-the-garage-runs-met — done (d6a64e3)
- What exists: W0625 for a whole row names the foot of the ramp (`FOOT` 8000 mm) where cars cannot turn off it; W0572 says the edge beside an arriving flight is the one to guard; `bimowl forms lifts` (a core with lift and stair)
- Next step will use: `place` of bimowl-cars, `paths` of geom, `home` of bimowl-homes
- Run: `cargo test -p bimowl-cars a_ramp_that`
- Open: the hint of W0518 may name a column that costs a bay; a template cannot `use` another
