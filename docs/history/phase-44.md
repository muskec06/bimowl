# Phase 44

### phase-44/01-a-book-of-carbon — done (HASH160)
- What exists: `item … carbon 250 from "EPD …"` in a price book (`Item.{price: Option, carbon, from}`), `bimowl_cost::carbon::carbon`, `bimowl carbon <model> --prices <book> [--json]`, W0207, in `--also` and MCP
- Next step will use: crates/bimowl-cli/src/carbon.rs, `heat::year`, `services::fresh`, `air::fans`, `day::lamps::year`
- Run: `bimowl carbon examples/house --prices examples/sample.prices`
- Decision: D-329, D-330, one book for both
- Open: a `type piece … price` has no `carbon` word; the values of the sample are made up

### phase-44/00-what-the-daylight-runs-met — done (HASH159)
- What exists: the hint of E0145 names the floor a stair needs before its first step, the agent card shows the name of a room split again, `light --year` tells of rooms without `rule room light min` (`Lamps.asked`)
- Next step will use: `bimowl_cost::{Book, cost}`, `works::done`
- Run: `cargo test -p bimowl-day`
- Decision: E0111 already had the right hint; a wrong name is still an error and not read as meant
- Open: a neighbour 3 m off its place is seen by no check
