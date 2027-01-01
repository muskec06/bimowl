# Phase 44

## Steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the daylight runs met | 00-what-the-daylight-runs-met.md | done |
| 01 A book of carbon | 01-a-book-of-carbon.md | done |
| 02 What a year gives off | 02-what-a-year-gives-off.md | done |
| 03 Two ways to build | 03-two-ways-to-build.md | done |
| 04 A limit and a sheet | 04-a-limit-and-a-sheet.md | done |
| 05 Phase end | 05-phase-end.md | done |

### phase-44/05-phase-end — done (eba17e6)
- What exists: eval task `carbon-less` with runs opus-1 (41 calls, over the 30) and sonnet-1 (10), report, steps of phase 45
- Next step will use: `bimowl_structure::bearing_walls`, `presize::{DEFAULTS, limits}`, docs/FORMS.md
- Run: `python3 scripts/eval.py carbon-less`
- Decision: phase 45 is timber one can build (D-331)
- Open: walls of timber carry nothing in `structure`, floors of timber are not sized, and nobody is told

### phase-44/04-a-limit-and-a-sheet — done (26dafbc)
- What exists: `require carbon <= 400 kg/m2` (or kg, t) with what weighs most in the hint, `test` names what the book has no value for (`carbon::left_out`), `draw --carbon --prices <book>` (crates/bimowl-draw/src/carbon.rs)
- Next step will use: the task `carbon-less`, `scripts/eval-live.py`
- Run: `bimowl draw examples/house --carbon --prices examples/sample.prices -o out`
- Decision: a limit does not fail for what has no value, it is told on a line of its own
- Open: `draw --all` has no sheet of carbon, as a model does not name its book; no such view over MCP

### phase-44/03-two-ways-to-build — done (6923e70)
- What exists: `compare --swap W30=W30T[,S20=S22]` (`resolve/swap.rs`: `Swapped` loader, words changed while reading), rows `CO2 kg, built` and `heating kWh/year`, MCP option `swap`, interim report
- Next step will use: `bimowl_cost::carbon::carbon`, `brief_total`, `bimowl_draw::areas` as a pattern for a sheet
- Run: `bimowl compare examples/villa --swap EW=IB --prices examples/sample.prices`
- Open: heating shows only for models with weather; a type of a template in another file is changed there too

### phase-44/02-what-a-year-gives-off — done (9cb154e)
- What exists: `energy heat|power carbon …` in a book (`Book.energy`), `carbon --years 50 [--hours 8-18]` (`takes` in carbon.rs), `heat --year` tells brought air and fans beside the rooms (`year::brought`)
- Next step will use: `compare`, `Loader`, `bimowl_cost::carbon::carbon`, `heat::year`
- Run: `bimowl carbon examples/house --prices examples/sample.prices --years 50`
- Decision: brought air stays beside the kWh of rooms, as the unit and not a radiator warms it
- Open: no cooling through a year, no hot water, no repairs in the years

### phase-44/01-a-book-of-carbon — done (9d65118)
- What exists: `item … carbon 250 from "EPD …"` in a price book (`Item.{price: Option, carbon, from}`), `bimowl_cost::carbon::carbon`, `bimowl carbon <model> --prices <book> [--json]`, W0207, in `--also` and MCP
- Next step will use: crates/bimowl-cli/src/carbon.rs, `heat::year`, `services::fresh`, `air::fans`, `day::lamps::year`
- Run: `bimowl carbon examples/house --prices examples/sample.prices`
- Decision: D-329, D-330, one book for both
- Open: a `type piece … price` has no `carbon` word; the values of the sample are made up

### phase-44/00-what-the-daylight-runs-met — done (2d34a73)
- What exists: the hint of E0145 names the floor a stair needs before its first step, the agent card shows the name of a room split again, `light --year` tells of rooms without `rule room light min` (`Lamps.asked`)
- Next step will use: `bimowl_cost::{Book, cost}`, `works::done`
- Run: `cargo test -p bimowl-day`
- Decision: E0111 already had the right hint; a wrong name is still an error and not read as meant
- Open: a neighbour 3 m off its place is seen by no check
