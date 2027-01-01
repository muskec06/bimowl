<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Phase 40 — Air that is brought in

## Phase 40 steps

| Step | File | Status |
| --- | --- | --- |
| 01 What the air takes | 01-what-the-air-takes.md | done |
| 02 A unit that gets heat back | 02-a-unit-that-gets-heat-back.md | done |
| 03 Ways of supply | 03-ways-of-supply.md | done |
| 04 Supply in sheets and IFC | 04-supply-in-sheets-and-ifc.md | done |
| 05 What the fan must press | 05-what-the-fan-must-press.md | done |
| 05b The way back | 05b-the-way-back.md | done |
| 06 Phase end | 06-phase-end.md | done |

## Handoff notes

### phase-40/06-phase-end — done (76f269f)
- What exists: task `office-air` (start `evals/start/offices-still`), runs before and after 05b (Opus 20 → 10 calls, Sonnet 13 → 9), report docs/reports/2027-01-01-phase-40-phase-end.md, steps of phase 41
- Next step will use: docs/steps/phase-41/01-the-way-of-a-car.md; `space parking`, its bays, `site street`, `drive`, `ramp`; the lattice of `bimowl-pipes/src/way.rs` as an example
- Run: `BIMOWL=target/release/bimowl python3 scripts/eval.py office-air`
- Decision: D-315: phase 41, cars that reach their bays
- Open: `heat --year` does not know brought air; intake and outlet of the unit

### phase-40/05b-the-way-back — done (a4ed91e)
- What exists: `bimowl_air::Sort` (Extract, Supply, Back) in `Floor`, `Stack`, `Part`, `Fan`; what a unit brings comes back from the hall before the rooms (`back`, `before`), three ducts side by side in a shaft (`slot`) and on a level (`Cables::beside`); layer M-HVAC-RETN; `bimowl forms air`; no note about ducts in sight in plant rooms, stores, garages
- Next step will use: task `office-air`, its two live runs again
- Run: `bimowl air tests/fixtures/supply`
- Decision: D-314: air goes back from the hall, not from each room
- Open: openings over doors, intake and outlet of the unit

### phase-40/05-what-the-fan-must-press — done (4aebf34)
- What exists: `Fan::watts` (half of the power reaches the air: assumed), `a fan of 201 Pa and 231 W` and JSON `W` in `bimowl air`, for extract and supply; the way from the unit along its level, the shaft and to the farthest grille
- Next step will use: nothing of it
- Run: `cargo test -p bimowl-air by_hand`
- Decision: none lasting
- Open: what filters and the exchanger of the unit take; the way back from offices

### phase-40/04-supply-in-sheets-and-ifc — done (a533e87)
- What exists: tests/fixtures/supply (an `air-unit`, a shaft for supply and extract) in the IfcOpenShell check; riser diagram with a column for each and the unit's name (`airs.rs`), look `duct supply` in 3D, `supply-…` rows in `qto` and `cost`
- Next step will use: `bimowl_air::fans(p, &w)`
- Run: `cargo test -p bimowl-draw --test risers supply`
- Decision: no example has it, the fixture does: the ducts of examples/office are written and stay
- Open: the unit has no connection drawn between its stubs and the duct over it

### phase-40/03-ways-of-supply — done (8f8785b)
- What exists: `bimowl_air::ways` finds supply beside extract (`Floor.supply`, `.takes`, `Stack.supply`, `.total`, `.unit`, `.at`), `Part.supply`, `Fan.supply`, `fans(p, &w)`; from an `air-unit` through the shaft, or from over the roof; layer M-HVAC-SPLY, IFC system VENTILATION
- Next step will use: `bimowl_air::parts` with `supply-160` in sheets, IFC and `qto`
- Run: `cargo test -p bimowl-air supply_finds`
- Decision: D-313: a level with a written duct for air gets none found
- Open: ducts that take the air of offices back to the unit are not found; a shaft may stand 150 mm from its wall

### phase-40/02-a-unit-that-gets-heat-back — done (fa40f9f)
- What exists: piece `air-unit` with `air` and `recovers` (`Types.moves`, `.recovers`), `Fresh.units`, `.back`, `.moves`, W0624 (`fresh_warnings`); IFC `IfcUnitaryEquipment` AIRHANDLER with `AirFlowRate` and `HeatRecovery` in `Bimowl_Piece`
- Next step will use: the unit as the place where ducts of supply begin
- Run: `cargo test -p bimowl-services a_unit_gets`
- Decision: none lasting; without `air` or `recovers` nothing is assumed
- Open: as much air goes back through the unit as it brings, whatever fans take out besides

### phase-40/01-what-the-air-takes — done (def1572)
- What exists: `bimowl_services::fresh` (`Fresh`: `rooms`, `out`, `outside`, `watts(at, inside)`, `share`), `Plant.air`, `heat::brought` in the CLI; lines in `heat --rooms`, `--cool`, `--pipes`, `test --final`; W0618 knows it
- Next step will use: `Fresh` with a share that a unit gets back
- Run: `bimowl heat evals/start/office-bare --rooms`
- Decision: D-312
- Open: `--year` does not know it; no moisture
