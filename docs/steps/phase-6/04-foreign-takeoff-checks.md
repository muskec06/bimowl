# Phase 6 / 04 — Takeoff, checks and drawings on imported IFC

**Goal:** Every read-only tool accepts an `.ifc` file in place of a model: qto, cost, clash,
lint, stats, draw (plans and elevations; sections need grid axes, which foreign files
rarely carry).

**To do**
- One loader entry: a path ending in `.ifc` goes through the importer; diagnostics name the
  IFC file and the `#id` of the entity.
- qto/cost/clash/stats/draw on imported geometry; MCP tools accept `.ifc` too.
- Acceptance (PROJECT.md §7): quantities from our model and from its re-imported IFC agree
  within 0.5 % for every measure of the three examples; a script prints the table.

**Done when:** the agreement table is green in CI; push.

**Out of scope:** Editing imported models, IDS beyond what phase 3 already runs.
