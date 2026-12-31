# Phase 36 history

### phase-36/01-damp-in-a-wall — done (a729188)
- What exists: `crates/bimowl-heat/src/damp.rs` (`damp`, `wet`, `Wet`, `Damp`, W0616), `vapour <material> 8 | sd 100` (`Types::vapour`), `bimowl heat --damp`, docs/HEAT.md
- Next step will use: `bimowl_heat::need(p, g, e, at, net)` at the mean degrees of a month, `site cold` in lang/parser.rs as a pattern for `site months`
- Run: `cargo run -q -p bimowl-cli -- heat examples/residential-6 --damp`
- Decision: D-287
- Open: DIN 4108-3 read only as ubakus.de retells it; a planted roof or one with its water above the insulation is told, but asks for a simulation

### phase-36/02-what-a-year-needs — done (ba1ddbc)
- What exists: `crates/bimowl-heat/src/year.rs` (`year`, `sun_on`, `Year`, `Month`, `assumed`), `Line::each` (element, room, m2), `site months`, `site sun`, `g` on glass (`Types::passes`), `bimowl heat --year`, `bimowl heat <weather>.epw`
- Next step will use: `bimowl_sides::pieces` for what adjoins what, `bimowl_heat::need` for degrees and air of a room
- Run: `cargo test -q -p bimowl-heat a_year_by_hand`
- Decision: D-288
- Open: a0 and tau0 for months known by heart (EN ISO 13790 not read); shade of neighbours and own balconies only as one usual share

### phase-36/03-a-file-for-energyplus — done (5edcd32)
- What exists: `crates/bimowl-energy` (`model` → `Model{zones,surfaces,makes}`, `idf::write` for 24.2), `bimowl_sides::faces` (every face between rooms with its corners), `heat --idf`
- Tried in EnergyPlus here: house, villa, office, residential-6 and bend without a severe error; docs/HEAT.md has its yearly heat beside ours
- Found: without sun both agree within 4 % where walls are insulated; where the sun is strong ours is up to 1.8 times too much, as sun on walls and roofs is left out and trees and curtains are assumed
- Run: `cargo test -p bimowl-energy`; `bimowl heat examples/house --idf /tmp/house.idf`
- Decision: D-289
- Open: sun on opaque walls and roofs in `heat --year`; skylights, balconies as shade and neighbours in the file

### phase-36/04-gbxml — done (c65d620)
- What exists: `bimowl_energy::gbxml::write` (6.01), `heat --gbxml`; a face between two rooms once, with both
- Tried: all examples hold against the schemas 6.01 and 8.01; outer walls add up to `bimowl heat` within 1 to 5 % (middle lines against outer faces)
- Next step will use: `bimowl_energy::Model` or `bimowl_heat::envelope` with `Line::each` (element, room, m2) for areas by direction
- Run: `bimowl heat examples/villa --gbxml /tmp/villa.xml`
- Open: no program of others has read the file yet, only the schema

### phase-36/05-what-a-certificate-asks — done (dd209d4)
- What exists: `bimowl_heat::{areas, looks, compass}` (`Areas{heated,volume,storeys,sides}`), `heat --areas [--csv|--json]` in `crates/bimowl-cli/src/areas.rs`: heated area, volume, A/V, envelope by eighth of the compass, U, g, layers, each with `from`; what the model could say and does not; what it never says
- Next step will use: live task `house-warm` (start evals/start/house-cold)
- Run: `bimowl heat examples/villa --areas`
- Decision: D-290
- Open: the handbook of BEP-TR could not be opened; no certifier has tried the table
- Open: a room counts its whole outline times the whole storey as air in `heat --rooms` and `--year`, about a quarter too much

### phase-36/06-phase-end — done (593014b)
- What exists: live task `house-warm` (start evals/start/house-cold), four runs; `bimowl_geom::joins::{moved, spans}`: what ends on the axis of a wall moved by `offset` follows it, no W0502 there; `forms heat` says how a wall grows inside only
- Next step will use: `bimowl heat --pipes` (crates/bimowl-pipes, crates/bimowl-heat/src/sizes.rs): ways, W and sizes
- Run: `python3 scripts/eval.py house-warm`
- Decision: D-291
- Open: no run within its 20 calls; mould at cold corners is not looked at; air counts rooms to the axes; sun on walls and roofs

## Phase 36 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-damp-in-a-wall](../steps/phase-36/01-damp-in-a-wall.md) | done | a729188 |
| [02-what-a-year-needs](../steps/phase-36/02-what-a-year-needs.md) | done | ba1ddbc |
| [03-a-file-for-energyplus](../steps/phase-36/03-a-file-for-energyplus.md) | done | 5edcd32 |
| [04-gbxml](../steps/phase-36/04-gbxml.md) | done | c65d620 |
| [05-what-a-certificate-asks](../steps/phase-36/05-what-a-certificate-asks.md) | done | dd209d4 |
| [06-phase-end](../steps/phase-36/06-phase-end.md) | done | 593014b |
