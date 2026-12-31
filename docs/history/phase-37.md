# Phase 37 history

### phase-37/01-pressure-of-heating — done (85c88bf)
- What exists: `crates/bimowl-pipes/src/press.rs` (`friction`, `flow`, `ways(net)` → Pa to each radiator there and back), `pump:` line and JSON of `heat --pipes`, docs/PIPES.md
- Next step will use: `press::friction(inside m, kg/s, (density, viscosity))`, `Net{levels, risers, source}`, `Branch{legs, up}`
- Run: `bimowl heat examples/villa --pipes`
- Decision: D-292 (no rule for it)
- Open: not held against a maker's table; valve 5 kPa and boiler 10 kPa are assumed

### phase-37/02a-pressure-of-water — done (17c54bd)
- What exists: `press::taps(p, net)` → `Tap{to, pipes, high}`, `press::at_once` (l/s that run together), `asks for … kPa` and JSON `asks` in `heat --pipes`, docs/PIPES.md
- Next step will use: `press::friction(inside m, kg/s, (density, viscosity))` also for air
- Run: `bimowl heat examples/villa --pipes`
- Decision: D-293 (no line for what the mains give)
- Open: the riser in a shaft for water of many homes and a booster are not worked out

### phase-37/02b-pressure-of-air — done (cc4c9ec)
- What exists: `crates/bimowl-air/src/press.rs` (`fans(ways)` → `Fan{shaft, room, flow, ducts, stack}`), `a fan of … Pa` and JSON `fan` in `bimowl air`, `Floor::rooms`, docs/PIPES.md
- Next step will use: `need()` and `heat --rooms` of `bimowl-heat`, sun of `heat --year`
- Run: `bimowl air examples/residential-6`
- Decision: D-294 (once the pressure of speed for each piece)
- Open: grille 40 Pa and hood 20 Pa are assumed; kitchen hoods and filters are not in it

### phase-37/03a-what-a-room-needs-cooled — done (5fffdf7)
- What exists: `crates/bimowl-heat/src/cool.rs` (`cool(p, g, envelope, net)` → `Cool{room, area, hours, most}`, `clear` sky by hour, `outside`), `site hot 36`, `bimowl heat --cool [--json]`
- Next step will use: `Cool::peak()` → (hour, W), `types.heats` as the pattern for `cools`, `bimowl-energy` and EnergyPlus (`Site:Location`, a design day) for the comparison
- Run: `bimowl heat <model> --cool` with `site hot` and `site latitude`
- Decision: D-295 (a switch of `heat`, one clear day of July)
- Open: not held against EnergyPlus yet; moisture and the low sun of September are not in it
