# Phase 5 history

Handoff notes moved out of STATUS.md.

### phase-5/01-plan-cut — done (3adc0fb)
- What exists: crate `bimowl-draw` (`plan(&Project, &Geometry, level, cut) -> Option<Drawing>`,
  `Drawing{title, prims}`, `Prim{layer, id, shape}`, `Shape::{Line, Polygon, Hatch, Circle,
  Arc, Text}`, `LAYERS`, `counts`, `bounds`, `dump`, `r1`; `merged_outline`, `Frame`).
- Next step will use: `Drawing.bounds()` for the sheet, layer names for CSS classes, Hatch
  `class` = material word, Arc angles CCW in degrees (SVG y axis flips).
- Run: `cargo test -q -p bimowl-draw` (goldens tests/golden/draw/)
- Decision: D-040. Open: door swing side is fixed (+normal), beams above the cut not drawn.

### phase-5/02-plan-svg — done (8fdcaf1)
- What exists: bimowl-draw/src/svg.rs (`svg(&Drawing, subtitle) -> String`, `scale`,
  `SCALES`, A3 sheet, title block); CLI `bimowl draw <model> --level L [-o f] | --all [-o dir]`;
  MCP `draw`; goldens tests/golden/draw/house-L00.svg; CI artifact out/plans/.
- Next step will use: `Shape` enum (add a dimension shape), `Place` paper transform in svg.rs,
  qto rows for room labels.
- Run: `cargo run -q -p bimowl-cli -- draw examples/tower-30 --level L05 -o /tmp/p.svg`
- Decision: D-041. Tower plans 1:200, ~80 KB each.

### phase-5/03-dimensions — done (5a6560f)
- What exists: bimowl-draw `Shape::Dim(a, b, off)`, `dim_text`, layers A-ANNO and A-DIMS,
  `dimensions()` (facade, grid and overall chains, level mark), `Labels::place` (collision
  shifts), door/window tags; svg.rs `dim()` (ticks, turned text) and `fit_scale(w, h)`.
- Next step will use: `Drawing.prims` incl. Dim (DXF DIMENSION or line+text), `LAYERS` (13).
- Run: `cargo test -q -p bimowl-draw` (dimension test checks grid spacing and qto length)
- Decision: D-042. Open: tiny 300 mm wall-end texts crowd at corners; facade chains of a
  non-rectangular footprint only use the extreme sides.
