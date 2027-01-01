# Phase 42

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
