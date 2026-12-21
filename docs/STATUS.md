# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-5/03-dimensions
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-4-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | in progress |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 5

| Step | Status | Commit |
| --- | --- | --- |
| [01-plan-cut](steps/phase-5/01-plan-cut.md) | done | 3adc0fb |
| [02-plan-svg](steps/phase-5/02-plan-svg.md) | done | 8fdcaf1 |
| [03-dimensions](steps/phase-5/03-dimensions.md) | pending | |
| [04-dxf](steps/phase-5/04-dxf.md) | pending | |
| [05-sections-elevations](steps/phase-5/05-sections-elevations.md) | pending | |
| [06-phase-6-plan](steps/phase-5/06-phase-6-plan.md) | pending | |

## Handoff notes (last 3)

### phase-5/02-plan-svg — done (8fdcaf1)
- What exists: bimowl-draw/src/svg.rs (`svg(&Drawing, subtitle) -> String`, `scale`,
  `SCALES`, A3 sheet, title block); CLI `bimowl draw <model> --level L [-o f] | --all [-o dir]`;
  MCP `draw`; goldens tests/golden/draw/house-L00.svg; CI artifact out/plans/.
- Next step will use: `Shape` enum (add a dimension shape), `Place` paper transform in svg.rs,
  qto rows for room labels.
- Run: `cargo run -q -p bimowl-cli -- draw examples/tower-30 --level L05 -o /tmp/p.svg`
- Decision: D-041. Tower plans 1:200, ~80 KB each.

### phase-5/01-plan-cut — done (3adc0fb)
- What exists: crate `bimowl-draw` (`plan(&Project, &Geometry, level, cut) -> Option<Drawing>`,
  `Drawing{title, prims}`, `Prim{layer, id, shape}`, `Shape::{Line, Polygon, Hatch, Circle,
  Arc, Text}`, `LAYERS`, `counts`, `bounds`, `dump`, `r1`; `merged_outline`, `Frame`).
- Next step will use: `Drawing.bounds()` for the sheet, layer names for CSS classes, Hatch
  `class` = material word, Arc angles CCW in degrees (SVG y axis flips).
- Run: `cargo test -q -p bimowl-draw` (goldens tests/golden/draw/)
- Decision: D-040. Open: door swing side is fixed (+normal), beams above the cut not drawn.

### phase-4/06-phase-5-plan — done (b67e239)
- What exists: docs/steps/phase-5/01–06 (plan cut, plan SVG, dimensions, DXF with ezdxf
  oracle, sections/elevations with a `section` statement, phase-6 plan); phase-4 report.
- Next step will use: `bimowl_geom::Geometry` prisms and `joins::spans`, qto rows for labels,
  the SVG style of bimowl-glb/src/svg.rs.
- Run: `cat docs/steps/phase-5/01-plan-cut.md`

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
