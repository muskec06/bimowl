# Phase 5 / 05b — Elevations

**Goal:** The four elevations of the building from the same model, split from 05 (05a did
the `section` statement and section drawings).

**To do**
- `bimowl::draw::elevation(p, g, Look)`: outer faces seen from north/south/east/west:
  walls, slab edges, columns at the facade, windows and doors as outlines; ground line;
  level lines with elevations and the grid axes along the facade (reuse section.rs:
  `Plane`, `Behind`, `levels`, `axes`).
- Hidden lines: only what is visible from outside (nearest element per facade strip),
  no hidden-line pass over the interior.
- SVG and DXF through the existing writers; `bimowl draw --elevation north`; `--all`
  writes the four elevations too; MCP argument.
- Tests: house north elevation golden; tower elevation shows 32 level lines and every
  facade window of one storey.

**Done when:** goldens pass; push.

**Out of scope:** Perspective views, rendering (phase 8), materials and shadows.
