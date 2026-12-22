# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-10/05d-wall-layers
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-10-interim-4.md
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
| [05c-live-runs-on-shapes](steps/phase-10/05c-live-runs-on-shapes.md) | done | PENDINGC |
| [05d-wall-layers](steps/phase-10/05d-wall-layers.md) | pending | |
| [05e-facades](steps/phase-10/05e-facades.md) | pending | |
| [06-phase-11-plan](steps/phase-10/06-phase-11-plan.md) | pending | |

## Handoff notes (last 3)

### phase-10/05c-live-runs-on-shapes — done (PENDINGC)
- What exists: evals/tasks/shapes-new (sonnet 2/2, haiku 0/2), podium-new round 3 (sonnet pass, haiku fail); `parking::short`, `rule parking aisle`, shape line in `show`; docs/reports/2026-12-22-famous-buildings.md with fixtures `savoye`, `guggenheim`
- Fixed: windows in curved walls in GLB and preview (`chords`, `band_pieces`); outer face at a terrace or without floors (`Faces`); false W0507/W0102 at a bowed front
- Next step will use: `Type` in crates/bimowl-core/src/model/project.rs, `Sides` in bimowl-geom, the takeoff in bimowl-qto
- Run: `python3 scripts/eval.py shapes-new`
- Decision: D-095 layers and facades before services; hard tasks go to Sonnet or above
- Open: partial basement, ground cut as a rectangle, W0516 on skylights (all in 05e)

### phase-10/05b-review-fixes — done (8a8dc09)
- What exists: `Storeys` (structure/lib.rs) remembers what stands at a height; one `Near` per height and room boxes in loads.rs; `clashes` skips pairs on other storeys; `warnings_on` for callers that have path and measures
- Next step will use: scripts/eval-live.py, evals/tasks/podium-new
- Run: `bimowl clash examples/tower-30`
- Decision: D-094 (building services are phase 11, productization phase 12)
- Open: tower of 119 typical storeys (19,866 elements, not in the repo), best of three, before and after: clash 4.2 → 0.4 s, structure 4.1 → 1.4 s, check 3.4 → 2.6 s; tower-30: 271 → 43, 845 → 321, 477 → 365 ms. What is left grows with the floor area; IFC of that tower takes 0.7 s (§7 asks for 2 s)

### phase-10/05-revit-bridge — done (ac4c89a)
- What exists: docs/REVIT.md (what arrives as what, recipe beside Autodesk's MCP preview), tests/fixtures/ids/revit.ids, scripts/revit-check.py; bimowl-ifc writes `LoadBearing` for columns (`bearing`), material colours (`colour`), balconies as FLOOR
- Next step will use: open points of all phase-10 handoffs (docs/history/phase-10.md) for the phase-11 plan
- Run: `python3 scripts/revit-check.py examples/house && python3 scripts/ids-check.py tests/fixtures/ids/revit.ids examples/house`
- Decision: D-093
- Open: nothing was run in Revit; rooms arrive as generic models; doors and windows have no material in the IFC; Autodesk's MCP preview has no tool for IFC import, its terms were not found
- Remind the owner at the end of phase 10 (asked for): open house-L00.dwg, round-L00.dwg and house-L00.lsp in AutoCAD 2024; link tower-30.ifc in Revit if there is one

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
