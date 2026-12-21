# Phase 1 / 01 — Geometry of prisms and openings

**Goal:** Turn the resolved model into explicit, deterministic 3D geometry that the IFC, GLB
and SVG writers share. No solid kernel: every element is a prism (D-003).

**To do**
- New crate `bimowl-geom` (no external dependencies): `Prism { profile: Vec<Point2>, z0, z1 }`
  in millimetres, plus `Placement` (origin, x-direction) for wall/beam local axes.
- Per element: wall = rectangle along its path (thickness from type, centred, `offset`
  applied), height to the next level or `height`; column = section at its point, rotated;
  slab = boundary polygon, top at the level, down by thickness; beam = section along its axis,
  top at level − drop; space = boundary prism of storey height; stair = one inclined flight
  as a stepped prism list (risers from storey height, going ≤ 300).
- Openings: door/window/opening → rectangle in wall coordinates (`at`, width, sill, height)
  and the void prism through the wall; slab voids → polygon holes in the slab profile.
- Wall joins: none yet (walls overlap at corners); note it in the handoff.
- `bimowl_geom::build(&Project) -> Geometry` keyed by `ElementId`, deterministic order.
- Tests: house volumes by hand (walls minus openings, slabs minus voids), tower element count
  equals stats, rotated column corners, void through slab area.

**Done when:** check is clean; volume tests pass; tower geometry builds in under 1 s (release).

**Out of scope:** Writing files, wall join cleanup, curved geometry.
