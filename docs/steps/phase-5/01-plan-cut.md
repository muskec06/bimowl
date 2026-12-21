# Phase 5 / 01 — Plan cut geometry

**Goal:** A horizontal section of one level as 2D linework, the shared base of SVG and DXF
plans.

**To do**
- New crate `bimowl-draw`: `plan(&Project, &Geometry, level, cut_height) -> Drawing` with
  typed primitives (polyline, polygon with hatch class, text, dimension) on named layers
  (`A-WALL`, `S-COLS`, `S-SLAB-EDGE`, `A-DOOR`, `A-GLAZ`, `A-AREA`, `S-GRID`, …).
- Cut elements (walls, columns at the cut height) drawn as closed outlines with joins
  merged; elements below the cut (slab edges, stairs) as projection lines; door swings and
  window lines from the hosted openings; grid lines with bubbles; space names and areas.
- Deterministic order and rounding (0.1 mm) so goldens are byte-stable.
- Tests: golden text dump of the house L00 plan; tower L05 plan count of primitives per
  layer; every wall of the level appears exactly once.

**Done when:** goldens pass; push.

**Out of scope:** File formats (02, 04), dimensions (03), sections/elevations (05).
