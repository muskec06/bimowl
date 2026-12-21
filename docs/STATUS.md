# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-1/04-glb-and-preview
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-0-phase-end.md
**Completed phases:** 0

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | in progress |
| 2 | Quantities and cost | planned |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | planned |
| 4 | Agent tooling (MCP, prompt, evals) | planned |
| 5 | Drawings (SVG, DXF) | planned |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 1

| Step | Status | Commit |
| --- | --- | --- |
| [01-geometry](steps/phase-1/01-geometry.md) | done | f4846a0 |
| [02-step-writer](steps/phase-1/02-step-writer.md) | done | 6ab75be |
| [03-ifc-elements](steps/phase-1/03-ifc-elements.md) | done | 8024d65 |
| [04-glb-and-preview](steps/phase-1/04-glb-and-preview.md) | pending | |
| [05-ifc-validation](steps/phase-1/05-ifc-validation.md) | pending | |
| [06-phase-2-plan](steps/phase-1/06-phase-2-plan.md) | pending | |

## Handoff notes (last 3)

### phase-1/03-ifc-elements — done (8024d65)
- What exists: bimowl-ifc/src/elements.rs (`Ifc::elements(&Geometry)`: IfcWall/Slab/Column/
  Beam/Stair/Space/Door/Window, IfcOpeningElement + voids/fills, types, materials, layer sets),
  `write`, `write_counted`; CLI `bimowl build <file|dir> [-o out.ifc]`; golden house.ifc (50 KB).
- Next step will use: `bimowl_geom::build` + `Item.material` for GLB/SVG.
- Run: `cargo run -q --release -p bimowl-cli -- build examples/tower-30 -o /tmp/t.ifc`
- Decision: walls/slabs keep full profiles, openings cut them; Psets skipped for now.
- Open: tower IFC 0.34 s, 8 MB; IfcOpenShell 0.9.0 validate (incl. EXPRESS rules): 0 issues
  on all examples; wall/slab volumes match bimowl-geom exactly.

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

## Tried and rejected
- (none yet)
