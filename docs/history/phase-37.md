# Phase 37 history

### phase-37/01-pressure-of-heating — done (85c88bf)
- What exists: `crates/bimowl-pipes/src/press.rs` (`friction`, `flow`, `ways(net)` → Pa to each radiator there and back), `pump:` line and JSON of `heat --pipes`, docs/PIPES.md
- Next step will use: `press::friction(inside m, kg/s, (density, viscosity))`, `Net{levels, risers, source}`, `Branch{legs, up}`
- Run: `bimowl heat examples/villa --pipes`
- Decision: D-292 (no rule for it)
- Open: not held against a maker's table; valve 5 kPa and boiler 10 kPa are assumed
