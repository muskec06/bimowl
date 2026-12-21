# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-2/02-takeoff
**Report counter:** 1 completed step (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-1-phase-end.md
**Completed phases:** 0, 1

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | in progress |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | planned |
| 4 | Agent tooling (MCP, prompt, evals) | planned |
| 5 | Drawings (SVG, DXF) | planned |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 2

| Step | Status | Commit |
| --- | --- | --- |
| [01-wall-joins](steps/phase-2/01-wall-joins.md) | done | b8b6648 |
| [02-takeoff](steps/phase-2/02-takeoff.md) | pending | |
| [03-price-book-and-cost](steps/phase-2/03-price-book-and-cost.md) | pending | |
| [04-budget-export](steps/phase-2/04-budget-export.md) | pending | |
| [05-ifc-quantities](steps/phase-2/05-ifc-quantities.md) | pending | |
| [06-phase-3-plan](steps/phase-2/06-phase-3-plan.md) | pending | |

## Handoff notes (last 3)

### phase-2/01-wall-joins — done (b8b6648)
- What exists: bimowl-geom/src/joins.rs (`spans(p, walls) -> BTreeMap<usize, Span>`,
  `Span{u0, u1, gaps}.pieces()`); a wall item may now have several solids (crossings);
  GLB splits each solid around voids.
- Next step will use: `Item.solids` (sum over pieces), `Item.voids`, `net_volume()`.
- Run: `cargo test -q -p bimowl-geom`
- Decision: D-027 (join rules by model order). House L00 walls: 9300 / 7700 / 4250 mm.
- Open: true X crossings of equal walls cut only the later wall; voids reaching into a
  trimmed end are still subtracted in full (rare; lint in phase 3).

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

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
