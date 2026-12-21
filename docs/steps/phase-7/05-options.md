# Phase 7 / 05 — Options and comparison

**Goal:** Variants of one building are compared in one short table.

**To do**
- `option narrow-core` blocks: overrides of `let` values and of levels; `--option <name>` on
  loading commands; an option that changes nothing is a warning.
- `bimowl compare <model> [--options a,b] [--prices book]`: per option levels, gross and net area,
  facade area, concrete volume, cost, brief result, clashes; differences against the base; `--json`;
  MCP tool.
- Works on `.ifc` against `.bimowl` too (areas and quantities only).

**Done when:** an example with three options prints the table, a golden test holds it; push.

**Out of scope:** Optimisation loops, charts.
