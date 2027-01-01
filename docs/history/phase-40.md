# Phase 40

### phase-40/03-ways-of-supply — done (HASH132)
- What exists: `bimowl_air::ways` finds supply beside extract (`Floor.supply`, `.takes`, `Stack.supply`, `.total`, `.unit`, `.at`), `Part.supply`, `Fan.supply`, `fans(p, &w)`; from an `air-unit` through the shaft, or from over the roof; layer M-HVAC-SPLY, IFC system VENTILATION
- Next step will use: `bimowl_air::parts` with `supply-160` in sheets, IFC and `qto`
- Run: `cargo test -p bimowl-air supply_finds`
- Decision: D-313: a level with a written duct for air gets none found
- Open: ducts that take the air of offices back to the unit are not found; a shaft may stand 150 mm from its wall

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
