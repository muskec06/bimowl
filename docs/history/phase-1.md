# Phase 1 history

Older handoff notes, newest first.

### phase-1/06-phase-2-plan — done (a1b6f03)
- What exists: docs/steps/phase-2/01–06 (wall joins, takeoff, price book + cost, CSV/XLSX
  budget, IFC base quantities + 0.5 % check, phase-3 plan); phase-1 table in docs/history.
- Next step will use: `bimowl_geom::build`, walls in `Geometry.items` (kind wall, solids[0]).
- Run: `bash scripts/check.sh`
- Decision: wall joins come first so phase-2 quantities never count corners twice.
- Open: tower 7,617 elements vs ~20,000 (§7); Revit open test is manual (phase 10).

### phase-1/05-ifc-validation — done (d976ac6)
- What exists: scripts/ifc-validate.py (IfcOpenShell validate + EXPRESS rules, IFC class counts
  vs `bimowl stats --json`, wall/slab kernel volumes within 0.5 % up to 1,000 elements,
  `--expect-invalid`); CI job `ifc-validate` (+ IFC/GLB artifacts, 14 days); check.sh `ifc:` line.
- Next step will use: `stats --json` now has `volume_m3` per kind (net prism volume).
- Run: `python3 scripts/ifc-validate.py examples/*/`
- Decision: D-026 (IfcOpenShell 0.9.0.post1 + pytest pinned in scripts/requirements-ifc.txt).
- Open: house and residential wall/slab volumes agree exactly; fixture tests/fixtures/ifc/broken.ifc.

### phase-1/04-glb-and-preview — done (11f2281)
- What exists: crate `bimowl-glb` — `shapes(p, level)`, `glb::write(p, level) -> Vec<u8>`
  (ear clipping with hole bridging), `svg::write(p, level) -> Preview{svg, elements, faces}`;
  CLI `bimowl build --glb out.glb`, `bimowl preview <file|dir> [-o out.svg] [--level L]`.
- Next step will use: `bimowl build` IFC output; tests/golden/preview/ (house.svg, GLB hash).
- Run: `cargo run -q --release -p bimowl-cli -- preview examples/tower-30 -o /tmp/t.svg`
- Decision: D-025 (one GLB node per element; SVG data-id groups, < 10 px faces dropped).
- Open: tower SVG 449 KB / 0.2 s, GLB 10.9 MB; trimesh loads both GLBs; no wall joins yet.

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

## Phase 1

| Step | Status | Commit |
| --- | --- | --- |
| [01-geometry](../steps/phase-1/01-geometry.md) | done | f4846a0 |
| [02-step-writer](../steps/phase-1/02-step-writer.md) | done | 6ab75be |
| [03-ifc-elements](../steps/phase-1/03-ifc-elements.md) | done | 8024d65 |
| [04-glb-and-preview](../steps/phase-1/04-glb-and-preview.md) | done | 11f2281 |
| [05-ifc-validation](../steps/phase-1/05-ifc-validation.md) | done | d976ac6 |
| [06-phase-2-plan](../steps/phase-1/06-phase-2-plan.md) | done | a1b6f03 |
