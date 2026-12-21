# Phase 7 / 02 — Named regions

**Goal:** Cores, shafts and room groups are placed by name instead of repeated offsets.
tower-30 has 60 `+(dx,dy)` offsets today, nearly all for its two cores.

**To do**
- `region core-w within C/3 .. D/4 inset 400` and `region lift of core-w west 3400`
  (a strip along one side; `rest` for what is left), usable inside templates and overrides.
- A region name is accepted by `within` and `loop`; its corners (`core-w.sw`) and side middles
  (`core-w.n`) wherever a grid reference is.
- Rewrite both cores of tower-30 with regions; same elements, same IDs, same quantities.
- Located errors: empty region, unknown side, strip wider than its region.

**Done when:** tower-30 has at most 10 raw offsets, the same element IDs and quantities as
before, and fewer source tokens; evals pass; push.

**Out of scope:** Regions that are not rectangles.
