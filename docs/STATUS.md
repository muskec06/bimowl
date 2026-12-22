# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-10/04-autolisp
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-10-interim-3.md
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
| 11 | Productization | planned |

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
| [03-dwg-converter](steps/phase-10/03-dwg-converter.md) | done | PENDING03 |
| [04-autolisp](steps/phase-10/04-autolisp.md) | pending | |
| [05-revit-bridge](steps/phase-10/05-revit-bridge.md) | pending | |
| [06-phase-11-plan](steps/phase-10/06-phase-11-plan.md) | pending | |

## Handoff notes (last 3)

### phase-10/03-dwg-converter — done (PENDING03)
- What exists: bimowl-dwg (`Converter::find`, `convert`, `version`), `draw --dwg [--converter program]`; scripts/setup-libredwg.sh, scripts/dwg-check.py (122 drawings there and back: no entity, text, dimension, hatch or element id changed)
- Next step will use: element ids as XDATA `BIMOWL` in DXF and DWG
- Run: `bash scripts/setup-libredwg.sh && python3 scripts/dwg-check.py examples/house`
- Decision: D-091
- Open: no DWG of ours was opened in AutoCAD; ODA File Converter was not run (its agreement is the owner's to accept), its arguments are from the ezdxf source; dwg2dxf warns about hatch handles in files that dxf2dwg wrote; no `dwg` in the MCP tool

### phase-10/02-renderer-export — done (3eb7bba)
- What exists: `Tree` in glb.rs (storey, kind, element), `TEXCOORD_0` in metres, docs/RENDERERS.md; scripts/glb-check.js reads names, counts, volumes and image scale back against `bimowl qto`
- Next step will use: `bimowl draw --dxf` (bimowl-dxf) as the file a converter takes
- Run: `NODE_PATH=target/node/node_modules node scripts/glb-check.js examples/house`
- Decision: D-090
- Open: not opened in Twinmotion, D5 or Lumion; GLB files are larger by the texture coordinates

### phase-10/01j-curved-ramps — done (f9cfadd)
- What exists: `Ramp::rise`, `Project::ramp_track`; `Slope::{line, sides, arcs, winding}` in bimowl-geom; `chain` puts cut pieces together in sections; `winding` in ifcin recover.rs finds the arc again; tests/fixtures/winding
- Next step will use: `Item::worn` and the material looks (glb lib.rs `Solid`, `worn`), shots and tours, for a GLB a renderer can take
- Run: `cargo run -q -p bimowl-cli -- check tests/fixtures/winding`
- Decision: D-089
- Open: whether a car can take the bend is not checked; sections along an arc show a slight wave (some 20 mm) from the triangles; one turn at most

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
