# Phase 5 / 02 — Plans as SVG

**Goal:** `bimowl draw <model> --level L01 [-o plan.svg]` gives a readable, printable plan an
agent can look at.

**To do**
- SVG writer for `Drawing`: layers as `<g>` with CSS classes, line weights per layer, hatch
  patterns for cut concrete/masonry, A3 sheet with a title block (building, level, scale
  1:100, date from the model, not the clock).
- `--all` writes one file per level; summary line (levels, primitives, bytes).
- MCP tool `draw`; AGENTS.md row.
- Tests: house plan SVG golden; tower plan under 300 KB.

**Done when:** golden passes, CI artifact contains the example plans; push.

**Out of scope:** DXF (04), dimension chains (03).
