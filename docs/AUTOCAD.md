# From bimowl to AutoCAD

| Way | Command | For |
| --- | --- | --- |
| DXF | `bimowl draw <model> --all --dxf` | a new drawing; nothing else is needed |
| DWG | `bimowl draw <model> --all --dwg` | the same as DWG, by a converter you have installed |
| AutoLISP | `bimowl draw <model> --level L00 --lisp` | a plan inside a drawing you have open, and its updates |

All three hold the same entities on the same layers, in millimetres; each entity carries the
element id of the model as extended data (`BIMOWL`).

## A plan in an open drawing
1. Load `<model>-L00.lsp` with `APPLOAD`, or drop it on the drawing. AutoCAD asks whether to trust
   the file unless its folder is a trusted one (`TRUSTEDPATHS`).
2. Go to the Model tab and run `BIMOWL`. One `U` takes the whole run back.
3. After a change of the model, write the file again, load it and run `BIMOWL` again: what the
   last run drew goes, the new plan comes. Your own lines, texts and other plans stay.

What to know:
- Entities that bimowl drew are replaced, so changes you made to them are lost. Move your work to
  your own entities, or change the model.
- The plan is found by model and view (`house-L00`), not by file name.
- Layers that are there keep your colours and line weights; missing ones are made.
- Entities on a locked layer stay; the command says how many.
- Every plan lies at the project's zero. Two storeys in one drawing lie on each other: use one
  drawing per storey, or freeze what you do not need.
- `BIMOWL` draws the file loaded last.
- Plain AutoLISP without ActiveX, so that AutoCAD LT 2024 and later should take it.

## What was tried
- DXF: three plans opened in AutoCAD 2024.
- DWG: not opened in AutoCAD yet; LibreDWG reads back every entity it wrote (scripts/dwg-check.py).
- AutoLISP: **not run in AutoCAD or AutoCAD LT yet**. scripts/lisp-check.py runs every file with a
  small evaluator of its own and compares what it draws with the DXF.
