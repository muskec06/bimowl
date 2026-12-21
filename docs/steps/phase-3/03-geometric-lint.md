# Phase 3 / 03 — Geometric lint

**Goal:** Catch model mistakes that resolve fine but are wrong as a building, as located
warnings an agent can fix.

**To do**
- New module in bimowl-geom or crate `bimowl-lint` (no dependencies), run by `bimowl check`
  after resolve (opt out with `--no-lint`), codes W05xx with hints:
  overlapping collinear walls; wall ends that touch nothing (dangling, not on a grid line
  end); doors/windows/openings reaching past a trimmed wall end (from phase-2/01); columns
  without a column below (except the lowest level) — pre-sizing warning only (D-009);
  spaces overlapping each other; stairs without a slab hole on the level above; elements
  outside the grid extents.
- Diagnostics point at the source statement that made the element (resolver spans), merged
  across levels `(×N)` like resolver diagnostics.
- Tests per rule with small inline models; examples lint clean (fix them if not).

**Done when:** check is clean; examples have no lint warnings; push.

**Out of scope:** Structural analysis (D-009), code compliance, clash between disciplines.
