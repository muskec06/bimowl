# Phase 40

### phase-40/02-a-unit-that-gets-heat-back — done (HASH131)
- What exists: piece `air-unit` with `air` and `recovers` (`Types.moves`, `.recovers`), `Fresh.units`, `.back`, `.moves`, W0624 (`fresh_warnings`); IFC `IfcUnitaryEquipment` AIRHANDLER with `AirFlowRate` and `HeatRecovery` in `Bimowl_Piece`
- Next step will use: the unit as the place where ducts of supply begin
- Run: `cargo test -p bimowl-services a_unit_gets`
- Decision: none lasting; without `air` or `recovers` nothing is assumed
- Open: as much air goes back through the unit as it brings, whatever fans take out besides

### phase-40/01-what-the-air-takes — done (HASH130)
- What exists: `bimowl_services::fresh` (`Fresh`: `rooms`, `out`, `outside`, `watts(at, inside)`, `share`), `Plant.air`, `heat::brought` in the CLI; lines in `heat --rooms`, `--cool`, `--pipes`, `test --final`; W0618 knows it
- Next step will use: `Fresh` with a share that a unit gets back
- Run: `bimowl heat evals/start/office-bare --rooms`
- Decision: D-312
- Open: `--year` does not know it; no moisture
