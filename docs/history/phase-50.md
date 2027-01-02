# Phase 50

### phase-50/02-trees-one-believes — done (d6fbea8)
- What exists: `crown` in bimowl-glb (rings of nine corners, every tree turned another way, the same each time) in `shots` and GLB; trees show no edges; IFC, sections and shade keep the plain `Tree::bodies`; `render` has trees of its own
- Next step will use: `shots::camera`, `shots::blocked`
- Run: `cargo run -q -p bimowl-cli -- shots examples/timber-house`
- Decision: none
- Open: walls in `shots` show the seams of the pieces beside and over windows

### phase-50/01-ceilings-and-light — done (d2f8c34)
- What exists: `finishes::overhead` (white paint under concrete over rooms with painted walls, in `shots`, GLB and `render`, not counted), `CEILING` in view.rs, no sun indoors in `shots`, `Face::cuts` and `svg::edges` (a face cut to be painted shows no edge there)
- Next step will use: `bimowl_glb::site`, `site::Tree`
- Run: `cargo run -q -p bimowl-cli -- shots examples/villa`
- Decision: D-354
- Open: a room with a floor but no `walls` keeps its raw ceiling

### phase-50/00-what-the-runs-met — done (7158682)
- What exists: `borders::swings` (leaves of gates, open on plans and site plans), `share_beds` in furnish.rs (`--for 4` over three bedrooms: 2, 1, 1), names of paving keep off furniture and lamps, one W0202 for all map lines that match nothing
- Next step will use: `finishes::coats`, `view::seen`, `svg::write_shot`
- Run: `cargo run -q -p bimowl-cli -- draw examples/villa --site`
- Decision: none
- Open: the level of a plan may be written over a tree; W0201 still has a line for each kind without a price

## Phase 50 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the runs met | 00-what-the-runs-met.md | done |
| 01 Ceilings that are white | 01-ceilings-and-light.md | done |
| 02 Trees one believes | 02-trees-one-believes.md | done |
| 03 Cameras that stand well | 03-cameras-that-stand-well.md | done |
| 04 Walls without seams | 04-walls-without-seams.md | done |
| 05 Phase end | 05-phase-end.md | done |
