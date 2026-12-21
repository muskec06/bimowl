# Phase 1 history

Older handoff notes, newest first.

### phase-1/02-step-writer — done (6ab75be)
- What exists: crate `bimowl-ifc` — `step::{Step, Ref, s, opt, real, list}`, `Ifc::new(&Project)`
  (header entities, units mm, project/site/building/storeys, IfcGrid), `Ifc::{gid, placement,
  finish}`, `write(p, file_name)`; core `ifc_global_id_path`; tests/golden/ifc/house.ifc.
- Next step will use: `Ifc.storeys[i] = (storey, placement)`, `Ifc.body` context, `Ifc::gid(path)`.
- Run: `BLESS=1 cargo test -q -p bimowl-ifc` (regenerate golden)
- Decision: no OwnerHistory (optional in IFC4); fixed header time stamp; grid in the building.
- Open: BuildingML source not found in one search, nothing borrowed (no NOTICE entry).
  `pip install ifcopenshell` (0.9.0.post1) works in the container: house.ifc validates clean.

### phase-1/01-geometry — done (f4846a0)
- What exists: crate `bimowl-geom` — `build(&Project) -> Geometry{items: Vec<Item>}`,
  `Item{id, kind, material, solids, voids}`, `Prism{profile, z0, z1}`, `Profile::{Polygon{outer,
  holes}, Circle}`, `area`, `volume`, `net_volume`; `TOP_STOREY` 3000, `MAX_RISER` 175.
- Next step will use: `Geometry::items` in model order; wall voids = hosted doors/windows/openings.
- Run: `cargo test -q -p bimowl-geom`
- Decision: all elements are vertical prisms in world coordinates (beams too); stairs are
  stacked step blocks; doors/windows carry the same box as their void.
- Open: no wall joins (corners overlap); tower geometry 0.07 s in a release test.
