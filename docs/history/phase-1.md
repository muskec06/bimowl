# Phase 1 history

Older handoff notes, newest first.

### phase-1/01-geometry — done (f4846a0)
- What exists: crate `bimowl-geom` — `build(&Project) -> Geometry{items: Vec<Item>}`,
  `Item{id, kind, material, solids, voids}`, `Prism{profile, z0, z1}`, `Profile::{Polygon{outer,
  holes}, Circle}`, `area`, `volume`, `net_volume`; `TOP_STOREY` 3000, `MAX_RISER` 175.
- Next step will use: `Geometry::items` in model order; wall voids = hosted doors/windows/openings.
- Run: `cargo test -q -p bimowl-geom`
- Decision: all elements are vertical prisms in world coordinates (beams too); stairs are
  stacked step blocks; doors/windows carry the same box as their void.
- Open: no wall joins (corners overlap); tower geometry 0.07 s in a release test.
