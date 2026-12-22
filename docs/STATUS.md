# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-10/05eb-ribbon-windows
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-10-interim-5.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | done |
| 4 | Agent tooling (MCP, prompt, evals) | done |
| 5 | Drawings (SVG, DXF) | done |
| 6 | IFC in (own reader) | done |
| 7 | Constraints and options | done |
| 8 | Visualization (photoreal stills and video) | done |
| 9 | Structure | done |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | in progress |
| 11 | Building services (room for them, main runs) | planned |
| 12 | Productization | planned |

## Phase 10

| Step | Status | Commit |
| --- | --- | --- |
| [00-autocad-opens-dxf](steps/phase-10/00-autocad-opens-dxf.md) | done | a6d756c |
| [00b-plan-labels](steps/phase-10/00b-plan-labels.md) | done | f734250 |
| [01-one-verdict](steps/phase-10/01-one-verdict.md) | done | e1158fb |
| [01b-transfer-beams](steps/phase-10/01b-transfer-beams.md) | done | 6c2b614 |
| [01ca-ramp](steps/phase-10/01ca-ramp.md) | done | ac47fff |
| [01cb-parking-bays](steps/phase-10/01cb-parking-bays.md) | done | b62c688 |
| [01d-podium-example](steps/phase-10/01d-podium-example.md) | done | 9bc5df4 |
| [01e-round-outlines](steps/phase-10/01e-round-outlines.md) | done | 6d50585 |
| [01f-curved-walls](steps/phase-10/01f-curved-walls.md) | done | 6b0dc12 |
| [01g-curved-beams](steps/phase-10/01g-curved-beams.md) | done | 7379e9e |
| [01h-inclined-columns](steps/phase-10/01h-inclined-columns.md) | done | e8ac572 |
| [01i-pitched-roofs](steps/phase-10/01i-pitched-roofs.md) | done | d7a9aa5 |
| [01j-curved-ramps](steps/phase-10/01j-curved-ramps.md) | done | f9cfadd |
| [02-renderer-export](steps/phase-10/02-renderer-export.md) | done | 3eb7bba |
| [03-dwg-converter](steps/phase-10/03-dwg-converter.md) | done | 3f27ed2 |
| [04-autolisp](steps/phase-10/04-autolisp.md) | done | c14350b |
| [05-revit-bridge](steps/phase-10/05-revit-bridge.md) | done | ac4c89a |
| [05b-review-fixes](steps/phase-10/05b-review-fixes.md) | done | 8a8dc09 |
| [05c-live-runs-on-shapes](steps/phase-10/05c-live-runs-on-shapes.md) | done | 8ba44f3 |
| [05da-wall-layers](steps/phase-10/05da-wall-layers.md) | done | 1ecbca1 |
| [05db-finishes-in-the-model](steps/phase-10/05db-finishes-in-the-model.md) | done | f654fef |
| [05ea-panels](steps/phase-10/05ea-panels.md) | done | PLACE05EA |
| [05eb-ribbon-windows](steps/phase-10/05eb-ribbon-windows.md) | pending | |
| [06-phase-11-plan](steps/phase-10/06-phase-11-plan.md) | pending | |

## Handoff notes (last 3)

### phase-10/05ea-panels — done (PLACE05EA)
- What exists: `Curtain.{panels,shift,head}` and `Types::glass()` in bimowl-core; `Part.{glass,own}` and `outward()` in bimowl-geom; `Face::{Glass,Panel}` and crates/bimowl-qto/src/facade.rs (`Skin`, `facade`); `bimowl facade` and the MCP tool; W0527 in bimowl-lint
- Prices: named glass is in the wall's `glass_area` and never reported as unpriced; solid panels are (`map … layer on panel`)
- Next step will use: `wall_hole`, `Hole` and `parts` in bimowl-geom (windows), W0503 in bimowl-lint
- Run: `cargo run -q -p bimowl-cli -- facade examples/tower-30`
- Decision: D-098; step 05e is split into 05ea and 05eb
- Open: IFC still gives a curtain wall one material and one style; floor edges are not in the facade

### phase-10/05db-finishes-in-the-model — done (f654fef)
- What exists: crates/bimowl-geom/src/layers.rs (`Strip`, `Item.layers`, `layer_bodies`, `Slabs::headroom`, ceilings as `parts` of the space); `fill_wall` in bimowl-draw, layers A-WALL-LAYR and A-CLNG; `coverings`, `laid` (IfcMaterialLayerSetUsage) in bimowl-ifc; W0526 in bimowl-lint
- Changed: straight layered walls have a placement along their centre line in IFC; floor and ceiling finishes leave out slab openings
- Checked: scripts/ifc-validate.py compares ceilings in the IfcOpenShell kernel with `qto --by layer`, and body and layer usage of each wall and slab
- Next step will use: `Item.layers`, `outside()`/`Faces`, `Curtain` in bimowl-core
- Run: `cargo run -q -p bimowl-cli -- draw examples/office --section S1 -o /tmp/s.svg`
- Decision: D-097
- Open: curved layered walls have the order in their type only; finishes have no weight; our IFC import does not read coverings

### phase-10/05da-wall-layers — done (1ecbca1)
- What exists: `Layer`, `core()`, `RoomFinish` in crates/bimowl-core/src/model/types.rs; `Takeoff.layers` (`Face`, `by_layer`), crates/bimowl-qto/src/finishes.rs; `map … layer on …` in bimowl-cost; examples/office with its own price book
- Changed: `Measure::CoreVolume`; prices, briefs and concrete totals use `Row::of_material`, so `volume` of a layered wall priced by material is that of its core
- Next step will use: `p.types.finishes`, `finishes::clear` (height to the ceiling), `Sides`/`Faces` in bimowl-geom, `types()` in bimowl-ifc/src/elements.rs
- Run: `cargo run -q -p bimowl-cli -- qto examples/office --by layer`
- Decision: D-096
- Open: finishes have no body and no weight; the order of layers in IFC does not follow the outside yet

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
