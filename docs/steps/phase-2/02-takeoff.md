# Phase 2 / 02 — Quantity takeoff

**Goal:** Quantities per element, type and level straight from the model, net of openings,
in a form the cost step and the agent can read.

**To do**
- New crate `bimowl-qto` (no dependencies; uses core + geom): `takeoff(&Project) -> Takeoff`
  with one row per element: id, kind, type, level, and the measures that apply —
  wall: length, height, gross/net side area (one face), net volume; slab: net area,
  perimeter, volume; column/beam: length, volume; door/window: count, area; opening: area;
  space: floor area, perimeter, volume; stair: risers, flight length.
- Units in output: m, m², m³ with fixed decimals (3); totals per kind+type and per level.
- CLI `bimowl qto <file|dir> [--by type|level|element] [--json]`: summary table by default
  (one line per kind+type), short enough for an agent.
- Tests: house by hand (walls, slabs, spaces), golden summary for the three examples,
  totals equal the sum of rows, tower takeoff < 0.5 s release.

**Done when:** check is clean; golden outputs committed; push.

**Out of scope:** Prices, formwork and reinforcement estimates (later rule packs), finishes.
