# bimowl progress report — 2026-12-22 — phase 10 interim 4

## Summary
The missing shapes are complete with curved ramps, and the bridges have begun: one GLB for every
renderer, DWG through a converter of the user, and AutoLISP for a plan inside an open drawing.
All three are checked by scripts here; none of them was tried in the program it is meant for.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-10/01j-curved-ramps | f9cfadd | Ramps that climb along an arc. |
| phase-10/02-renderer-export | 3eb7bba | GLB as a tree of storeys, kinds and elements, textures in metres. |
| phase-10/03-dwg-converter | 3f27ed2 | `draw --dwg` through ODA File Converter or LibreDWG. |
| phase-10/04-autolisp | PENDING04 | `draw --lisp`: a command that draws a plan and replaces it later. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 212 passed + the script checks | 205 passed | green |
| Drawings through DWG and back, nothing changed | 122 of 122 | – | all |
| AutoLISP files equal to their DXF | 122 of 122 | – | all |
| Agent eval: recorded runs passing | 27/33 on 9 tasks | the same | – |

## New decisions
- D-089: a curved ramp is a ramp along a track. D-090: one GLB for every renderer.
- D-091: DWG only through a converter the user has. D-092: AutoLISP is derived from our DXF.

## Risks and open questions
- DWG and AutoLISP files were not opened in AutoCAD → the owner tries them when convenient.
- The GLB was not opened in Twinmotion, D5 or Lumion; no IFC of ours in Revit or Archicad.
- No live agent has built any of the new shapes.

## Next
- phase-10/05-revit-bridge, then 06-phase-11-plan and the phase report.
- Needed from the user: a look at two DWG files and one AutoLISP file in AutoCAD (not blocking).
