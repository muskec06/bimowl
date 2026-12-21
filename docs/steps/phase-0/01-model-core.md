# Phase 0 / 01 — Model core

**Goal:** The semantic building model as plain Rust types (docs/PROJECT.md §3), with no parser yet.

**To do**
- `bimowl-core::model`: `Project`, `Level` (name, elevation), `Grid` (named axes in x and y with
  positions), `GridRef` (axis/axis intersection), element types (`WallType`, `SlabType`,
  `ColumnType`, `BeamType`, `DoorType`, `WindowType`) and elements (`Wall`, `Slab`, `Column`,
  `Beam`, `Opening`, `Door`, `Window`, `Space`) that refer to levels, grid references and types
  by name, not by coordinates.
- Placement that covers real plans without raw coordinates: a grid reference plus an optional
  offset from it (interior partitions, shafts), wall runs along an axis or between two
  references, slab boundaries as a polygon of references (non-rectangular floors, voids).
  Core walls, stairs and shafts must be expressible; foundations and roofs may wait.
- Stable element IDs derived from the element's path (D-011): e.g. `L03/column/C-2`. One
  function that turns an ID into a 22-character IFC GlobalId deterministically.
- Units: millimetres as `f64` (D-005); a small `Mm` newtype or alias, decided here.
- A builder API so tests can assemble a model in a few lines.
- Queries the later steps need: elements per level, elements by kind, grid intersection → point.
- Unit tests for IDs, grid lookup and queries.

**Done when:** `bash scripts/check.sh` is clean; a test builds a 3-storey frame (grid 3×2,
columns at every intersection, one slab per level) through the builder and counts elements; push.

**Out of scope:** Parsing, geometry generation, IFC, quantities, any external dependency.
