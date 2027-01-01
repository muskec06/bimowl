# Phase 42

### phase-42/06-phase-end — done (HASH151)
- What exists: task `access-new` with two runs (Opus 30, Sonnet 14 calls, both pass), report docs/reports/2027-01-01-phase-42-phase-end.md, steps of phase 43
- Next step will use: docs/steps/phase-43/00-what-the-access-runs-met.md; `Clause::ForPeople`, `for_people`, the topics in docs/FORMS.md
- Run: `BIMOWL=target/release/bimowl python3 scripts/eval.py access-new`
- Decision: D-324: phase 43, daylight
- Open: a rule that meets nothing says nothing, for other rules too

### phase-42/05-the-sheet-of-access — done (HASH150)
- What exists: `draw --level L00 --access` and in `--all` where `rule room step` is there; bimowl-access `sheet(p, g, level) -> Sheet` (`Found::rooms_from_entry`, `Tree`), layers `A-ACCS-WAYS|TURN|NONE` in SVG, DXF, DWG; words in en, tr, de
- Next step will use: `evals/tasks/access-new` (written, not run)
- Run: `cargo run -q -p bimowl-cli -- draw examples/podium-tower --level B1 --access -o /tmp/a.svg`
- Report: docs/reports/2027-01-01-phase-42-interim-2.md
- Open: the sheet does not say why a room is not reached, `bimowl access` does

### phase-42/04-lifts-and-bays — done (HASH149)
- What exists: bimowl-access `bays.rs` (`Bay`, `wide`), `rule parking count|width|lift … for chairs` (W0631), metres to the lift over no ramp and no other bay; a lift whose car or door is too small ends the way (`Bar::Lift`)
- podium-tower has four such bays, 6.2 to 10.0 m from a lift
- Next step will use: `ground::Found`, `turns`, `Bay`
- Run: `cargo run -q -p bimowl-cli -- access examples/podium-tower`
- Decision: D-323
- Open: bays on the plot outside have no lift to reckon to; two bays that share the strip between them are not seen as such

### phase-42/03b-slopes-between-floors — done (HASH148)
- What exists: `ramp … for people` (`Legs`, `Grade` in core: height, breaks, steepness), its landings in body, plan, section, guard, IFC and back (`legs`, `close_band` in bimowl-ifcin); W0520 at 8 % and with the length it needs; cars take no such ramp
- podium-tower (76 of 76) and residential-6 (43 of 43) are reached on wheels by one line with a `ramp` at the door
- Next step will use: `ground::Found` of bimowl-access, `rule parking … for chairs`
- Run: `cargo run -q -p bimowl-cli -- access tests/fixtures/inner-ramp`
- Open: a ramp of one leg comes back from IFC as one for cars; landings by a pack of rules are not read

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

## Phase 42 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the garage runs met | 00-what-the-garage-runs-met.md | done |
| 01 A way without steps | 01-a-way-without-steps.md | done |
| 02a Room to turn | 02a-room-to-turn.md | done |
| 02b Beside the handle | 02b-beside-the-handle.md | done |
| 03a A ramp to the door | 03a-a-ramp-to-the-door.md | done |
| 03b Slopes between floors | 03b-slopes-between-floors.md | done |
| 04 Lifts and bays | 04-lifts-and-bays.md | done |
| 05 The sheet of access | 05-the-sheet-of-access.md | done |
| 06 Phase end | 06-phase-end.md | done |
