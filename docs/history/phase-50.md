# Phase 50

### phase-50/05-phase-end — done (da2e3a7)
- What exists: runs villa-new opus-1 and sonnet-2, office-interior opus-9 and sonnet-9; docs/reports/2027-01-02-phase-50-phase-end.md; docs/steps/phase-51
- Next step will use: `view::seen`, `svg::write_shot`, `lamps.rs` of bimowl-glb, `Camera::mood`
- Run: `python3 scripts/eval.py villa-new office-interior`
- Decision: D-355
- Open: dusk in `shots` looks like day, lamps are brown from below, glass partitions are blue from inside (51/00)

### phase-50/04-walls-without-seams — done (346b77d)
- What exists: `view::shared` (where two faces of one wall, or what a room wears, touch in one plane), `Face::seams`, `svg::left`; joints of boards, corners, openings and lines between levels stay
- Next step will use: `scripts/eval-live.py`, tasks `villa-new` and `office-interior`
- Run: `cargo run -q -p bimowl-cli -- shots examples/house`
- Decision: none
- Open: axonometries (`preview`) still show seams; a hairline of less than half a pixel may shimmer where pieces meet

### phase-50/03-cameras-that-stand-well — done (d4ed1bb)
- What exists: `shots::spoilt` (share of a picture behind high furniture nearer than 1.8 m), `well_placed` (steps of 250 mm within the corner), `lid` (ceiling at most a third), lint W0643; interim report
- Next step will use: `view::seen`, `svg::edges`
- Run: `cargo run -q -p bimowl-cli -- shots examples/villa`
- Decision: a step 04 (walls without seams) goes before the phase end
- Open: a camera from a door or a grid point is told, not moved; a stair rail may still stand before a camera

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
