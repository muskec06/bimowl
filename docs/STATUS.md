# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-10/06-phase-11-plan
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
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
| [03-dwg-converter](steps/phase-10/03-dwg-converter.md) | done | 3f27ed2 |
| [04-autolisp](steps/phase-10/04-autolisp.md) | done | c14350b |
| [05-revit-bridge](steps/phase-10/05-revit-bridge.md) | done | PENDING05 |
| [06-phase-11-plan](steps/phase-10/06-phase-11-plan.md) | pending | |

## Handoff notes (last 3)

### phase-10/05-revit-bridge — done (PENDING05)
- What exists: docs/REVIT.md (what arrives as what, recipe beside Autodesk's MCP preview), tests/fixtures/ids/revit.ids, scripts/revit-check.py; bimowl-ifc writes `LoadBearing` for columns (`bearing`), material colours (`colour`), balconies as FLOOR
- Next step will use: open points of all phase-10 handoffs (docs/history/phase-10.md) for the phase-11 plan
- Run: `python3 scripts/revit-check.py examples/house && python3 scripts/ids-check.py tests/fixtures/ids/revit.ids examples/house`
- Decision: D-093
- Open: nothing was run in Revit; rooms arrive as generic models; doors and windows have no material in the IFC; Autodesk's MCP preview has no tool for IFC import, its terms were not found
- Remind the owner at the end of phase 10 (asked for): open house-L00.dwg, round-L00.dwg and house-L00.lsp in AutoCAD 2024; link tower-30.ifc in Revit if there is one

### phase-10/04-autolisp — done (c14350b)
- What exists: bimowl-dxf/src/lisp.rs (`lisp(drawing, subtitle, key)`), `draw --lisp`, scripts/lisp-check.py (evaluator, 122 files equal to their DXF), docs/AUTOCAD.md
- Next step will use: nothing of this; 05 starts from the IFC (stable ids, D-011) and scripts/ids-check.py
- Run: `python3 scripts/lisp-check.py examples/house`
- Decision: D-092
- Open: not run in AutoCAD or LT; every plan lies at the project's zero, so one storey per drawing; no `lisp` in the MCP tool
- Remind the owner at the end of phase 10 (asked for): open house-L00.dwg, round-L00.dwg and house-L00.lsp in AutoCAD 2024

### phase-10/03-dwg-converter — done (3f27ed2)
- What exists: bimowl-dwg (`Converter::find`, `convert`, `version`), `draw --dwg [--converter program]`; scripts/setup-libredwg.sh, scripts/dwg-check.py (122 drawings there and back: no entity, text, dimension, hatch or element id changed)
- Next step will use: element ids as XDATA `BIMOWL` in DXF and DWG
- Run: `bash scripts/setup-libredwg.sh && python3 scripts/dwg-check.py examples/house`
- Decision: D-091
- Open: no DWG of ours was opened in AutoCAD; ODA File Converter was not run (its agreement is the owner's to accept), its arguments are from the ezdxf source; dwg2dxf warns about hatch handles in files that dxf2dwg wrote; no `dwg` in the MCP tool

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
