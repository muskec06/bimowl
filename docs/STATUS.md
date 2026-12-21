# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-2/01-wall-joins
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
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
| [01-wall-joins](steps/phase-2/01-wall-joins.md) | pending | |
| [02-takeoff](steps/phase-2/02-takeoff.md) | pending | |
| [03-price-book-and-cost](steps/phase-2/03-price-book-and-cost.md) | pending | |
| [04-budget-export](steps/phase-2/04-budget-export.md) | pending | |
| [05-ifc-quantities](steps/phase-2/05-ifc-quantities.md) | pending | |
| [06-phase-3-plan](steps/phase-2/06-phase-3-plan.md) | pending | |

## Handoff notes (last 3)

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

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
