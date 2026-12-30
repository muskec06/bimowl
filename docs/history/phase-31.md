# Phase 31 history

### phase-31/01-what-the-runs-met — done (506f8e2)
- What exists: `bimowl furnish <model> <bath> --pipes` (crates/bimowl-cli/src/shafts.rs, `bimowl_layout::layouts`): the layout whose waste hangs least low, compared with what stands, and the rooms no layout is enough for; MCP argument `pipes`
- `heat --pipes` names the four farthest pieces of waste; `forms ceilings` leads to `interiors`; the hint of a room that may not lose enough names the command
- Seen: the shower room Sonnet tried 50 times by hand has 32 layouts, 300 to 340 mm, where 150 are free: said in 0.8 s
- Not done: the edge of a strip without light stays measured to the axes, as the ceiling of a room is
- Run: `bimowl furnish evals/tasks/house-ceilings/start house.shower --pipes`
- Next step will use: `ElementData::Point`, `points` of the model (bimowl-points), looks of ceilings and walls (bimowl-finish)
- Open: it does not look for a place for a new shaft; pieces with sizes of their own are taken with the usual size

### phase-31/02a-how-bright — done (55357a8)
- What exists: crate `bimowl-light` (`rooms`, `Room::{lux, takes}`, `used`, `gives_back`), `bimowl light <model> [--lux 300] [--json]` (crates/bimowl-cli/src/light.rs)
- Three surfaces that give light to one another instead of a table of a handbook; an office agrees with a count apart from it (28.1 lx)
- Seen: one light of 1500 lm in each room leaves the living room of the villa at 30 lx and the office at 21
- Run: `bimowl light examples/villa --lux 100`, `cargo test -p bimowl-light`
- Next step will use: `count` and `USUAL` in bimowl-light, `PointItem::Ceiling` in bimowl-core/src/model/points.rs, points in bimowl-ifc and bimowl-ifcin
- Open: lit borders, floor lamps and rooms under a slope (measured under a flat ceiling)

### phase-31/02b-lamps-that-say-it — done (bea0b03)
- What exists: `type lamp SPOT lumens 600 watts 7` (`Lamp`, `Types::lamps`, names `LIGHT` and `COVE` for all others and for a metre of border), its name as a word in `points` lines (`PointItem::lamp`, `Point::lamp`, `bimowl_points::lamp`), in IFC and back (`Bimowl_Lamp`), `qto --by point`
- `bimowl light` counts them with W and W/m2 and the lit border by way of the ceiling (`used_up` = what the ceiling gives back times `used`); `rule room light min 100 for living`, W0604
- Run: `cargo test -p bimowl-light`, `cargo test -p bimowl-ifcin --test import points`
- Next step will use: `PointItem::Ceiling` (one place), `Around::middle_of` in bimowl-points, `Room::lacks` in bimowl-light
- Open: `works` does not see that only the type of a lamp changes; no price for lamps (04); no pack has a number for `rule room light`
