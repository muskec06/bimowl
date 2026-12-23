# Phase 11 / 04b — Openings where runs pass walls

**Goal:** A wall has the hole a run needs, without a line for it.

**To do**
- A run through a wall cuts it: the section of the run and a clearance the author may give
  (`gap` of the type or a property such as `sleeve 25`; default 0, no number of bimowl's own).
- The hole is a void of the wall in bimowl-geom, so that preview, sections, GLB and takeoff
  (net side area, volume, layers) follow; runs with overlapping holes share one.
- IFC: an `IfcOpeningElement` in the wall with a stable GlobalId; our import reads it back.
- `services` lists the holes per wall type (count, area), bearing walls first.

**Done when:** net area and volume of the corridor wall of examples/office match a hand
calculation, the IFC round trip holds; push.

**Out of scope:** Fire stopping, lintels, holes in slabs outside shafts, holes in beams.
