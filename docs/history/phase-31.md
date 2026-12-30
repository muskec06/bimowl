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
