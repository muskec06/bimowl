# Phase 10 history

### phase-10/00-autocad-opens-dxf — done (a6d756c)
- What exists: bimowl-dxf `plain` (`\U+XXXX`), plot styles, multiline style, CLASSES, more header variables; scripts/dxf-check.py `raw` (handles, plot styles, classes, ASCII)
- Next step will use: crates/bimowl-draw (`Shape::Text`, `Shape::Dim`, `text_size`), bimowl-dxf `dim_geom`
- Run: `python3 scripts/dxf-check.py examples/residential-6`
- Decision: D-077
- Open: confirmed 2026-12-22: the owner's AutoCAD 2024 opens the new residential-6 L01; the other drawings and other CAD programs are untried; labels collide (00b)
