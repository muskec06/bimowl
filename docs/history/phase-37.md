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

### phase-37/03b-units-that-cool — done (dca51c6)
- What exists: `shape cooler`, `cools 2500` (`Types::cools`), `Cool::has`, `bimowl_heat::unit`, W0617, `Mass` by the weight of slabs and walls; comparison in docs/HEAT.md
- Next step will use: `Types::heats/cools` as the pattern for `litres`, `Net::metres` for the water in pipes, `need().watts()` for the boiler
- Run: `bimowl heat examples/villa --cool`
- Decision: D-296 (mass by class, all W of a unit count)
- Open: a unit has no drain, no outer unit and no circuit of its own yet

### phase-37/04a-boiler-vessel-hot-water — done (0cfd3b6)
- What exists: crate `bimowl-plant` (`plants(p, g, heating, water)` → `Plant{coldest, persons, homes, water, high}`, `vessel`, `needs`, `warnings`), `boiler:` and `vessel:` lines and JSON `plant` in `heat --pipes`, `litres` and `watts` on boilers, W0618, W0619
- Next step will use: `Types::litres`, `PIECES` in `model/types.rs`, the `cooler` of 03b as a pattern for a new shape
- Run: `bimowl heat examples/villa --pipes`
- Decision: D-297 (a crate of its own, no new command)
- Open: heat pumps with a store, several boilers in a row; figures are usual ones, texts of standards not read

### phase-37/04b-cold-water-kept — done (d62b2c1)
- What exists: `shape tank`, `Types::keeps(name)` -> (litres, said), `rule piece litres min N for tank|boiler`, `bimowl_plant::kept` -> `Kept{tanks, persons, least}`, W0620, water of tanks in `structure --loads`, IFCTANK there and back
- Next step will use: `press::ways(net)`, `Need` of `bimowl-heat`, `Net{levels, risers, source}`
- Run: `bimowl heat <file> --pipes`
- Decision: D-298 (litres of a person are a rule of the model)
- Open: pump behind a tank, pipes to it, water for fire

### phase-37/05a-a-warm-floor — done (7b460f8)
- What exists: `RoomFinish.warm`, `bimowl_heat::Warm{room, every, area, over, inside}` (`most`, `watts`, `water(W)`, `pipe()` -> metres, loops), `Need::gives()`, lines in `heat --rooms` and JSON `floor`
- Next step will use: `Need.floor`, `bimowl_pipes::nets`, plan of heating `draw --level L00 --services`
- Run: `bimowl heat <file> --rooms`
- Decision: D-299 (a word of the finish; the water is told, not asked for)
- Open: `warm` is not in the IFC yet, `heat --pipes` does not feed floors; formula by heart, no maker's table read

### phase-37/06-a-file-for-epanet — done (3efac95)
- What exists: crate `bimowl-epanet` (`file(p, nets, medium)` -> text, taps), `heat <file> --epanet water.inp` (hot in `water-hot.inp`), section in docs/PIPES.md
- Next step will use: (05b) `Need.floor`, `Warm::pipe()`, `bimowl_pipes::nets`, plan `draw --level L00 --services`
- Run: `bimowl heat examples/villa --epanet /tmp/w.inp`
- Decision: D-300 (one file each for cold and hot, run by hand)
- Open: held against EPANET 2.2 by hand (friction 1.01 in all); heating, pumps and valves not written

### phase-37/05b-loops-on-the-plan — done (66a8652)
- What exists: `shape manifold`, `bimowl_pipes::floors` (`floors(p, g)` -> `Floors{loops, ways, without}`, `Loop::metres/flow/asks`, `parts`), W0621, loops in `draw --services`, `qto`, `heat --pipes` and the IFC (`warm` there and back)
- Next step will use: phase table, docs/PROJECT.md §5, handoff notes of docs/history/phase-37.md
- Run: `bimowl draw examples/villa --level L00 --services --png -o /tmp/s.png`
- Decision: D-301 (loops by a rule from a manifold, the pipe once round a tree of squares)
- Open: loops in works, valve settings; 50 W/m2 assumed. What only the owner can bring: docs/NEEDED.md

### phase-37/07-phase-end — done (41c9b0e)
- What exists: live task `office-climate` (start evals/start/office-bare), two runs; `floors::floors` shortens loops far from their manifold, `bimowl_heat::as_laid`, a boiler heats rooms that are in no home, `bare` looks past tiles
- Next step will use: the owner's choice of phase 38 (docs/reports/2026-12-31-phase-37-phase-end.md, Next); then docs/PROJECT.md §5 gets its row and docs/steps/phase-38/ its files
- Run: `python3 scripts/eval.py office-climate`
- Open: `draw --services --tell` is refused; supply air is in no load; after a heavier floor W0550 speaks of the footing only

## Phase 37 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-pressure-of-heating](../steps/phase-37/01-pressure-of-heating.md) | done | 85c88bf |
| [02a-pressure-of-water](../steps/phase-37/02a-pressure-of-water.md) | done | 17c54bd |
| [02b-pressure-of-air](../steps/phase-37/02b-pressure-of-air.md) | done | cc4c9ec |
| [03a-what-a-room-needs-cooled](../steps/phase-37/03a-what-a-room-needs-cooled.md) | done | 5fffdf7 |
| [03b-units-that-cool](../steps/phase-37/03b-units-that-cool.md) | done | dca51c6 |
| [04a-boiler-vessel-hot-water](../steps/phase-37/04a-boiler-vessel-hot-water.md) | done | 0cfd3b6 |
| [04b-cold-water-kept](../steps/phase-37/04b-cold-water-kept.md) | done | d62b2c1 |
| [05a-a-warm-floor](../steps/phase-37/05a-a-warm-floor.md) | done | 7b460f8 |
| [05b-loops-on-the-plan](../steps/phase-37/05b-loops-on-the-plan.md) | done | 66a8652 |
| [06-a-file-for-epanet](../steps/phase-37/06-a-file-for-epanet.md) | done | 3efac95 |
| [07-phase-end](../steps/phase-37/07-phase-end.md) | done | 41c9b0e |
