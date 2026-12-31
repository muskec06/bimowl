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
