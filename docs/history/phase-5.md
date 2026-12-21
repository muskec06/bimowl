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
