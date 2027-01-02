# Phase 50

### phase-50/01-ceilings-and-light — done (HASH194)
- What exists: `finishes::overhead` (white paint under concrete over rooms with painted walls, in `shots`, GLB and `render`, not counted), `CEILING` in view.rs, no sun indoors in `shots`, `Face::cuts` and `svg::edges` (a face cut to be painted shows no edge there)
- Next step will use: `bimowl_glb::site`, `site::Tree`
- Run: `cargo run -q -p bimowl-cli -- shots examples/villa`
- Decision: D-354
- Open: a room with a floor but no `walls` keeps its raw ceiling

### phase-50/00-what-the-runs-met — done (HASH193)
- What exists: `borders::swings` (leaves of gates, open on plans and site plans), `share_beds` in furnish.rs (`--for 4` over three bedrooms: 2, 1, 1), names of paving keep off furniture and lamps, one W0202 for all map lines that match nothing
- Next step will use: `finishes::coats`, `view::seen`, `svg::write_shot`
- Run: `cargo run -q -p bimowl-cli -- draw examples/villa --site`
- Decision: none
- Open: the level of a plan may be written over a tree; W0201 still has a line for each kind without a price
