# Phase 10 history

### phase-10/00-autocad-opens-dxf — done (a6d756c)
- What exists: bimowl-dxf `plain` (`\U+XXXX`), plot styles, multiline style, CLASSES, more header variables; scripts/dxf-check.py `raw` (handles, plot styles, classes, ASCII)
- Next step will use: crates/bimowl-draw (`Shape::Text`, `Shape::Dim`, `text_size`), bimowl-dxf `dim_geom`
- Run: `python3 scripts/dxf-check.py examples/residential-6`
- Decision: D-077
- Open: confirmed 2026-12-22: the owner's AutoCAD 2024 opens the new residential-6 L01; the other drawings and other CAD programs are untried; labels collide (00b)

### phase-10/00b-plan-labels — done (f734250)
- What exists: crates/bimowl-draw/src/labels.rs (`Field::take`, `settle_dims`, `collisions`, `dim_text_at`), `annotate` and `spots` in lib.rs; test `labels_do_not_collide` (0 on every level of the three examples)
- Next step will use: `fn test` and `fn clash` in crates/bimowl-cli/src/main.rs, `test` in crates/bimowl-mcp/src/lib.rs, docs/AGENT-PROMPT.md, scripts/eval-live.py
- Run: `cargo test -q -p bimowl-draw`
- Decision: D-078
- Open: thin lines (grid, slab edge) may still pass under a text; sections and elevations keep the old placement; the text width in AutoCAD was estimated from one screenshot

### phase-10/01-one-verdict — done (e1158fb)
- What exists: `Finish::of`, `Finish::verdict`, `clash_lines`, `lints` in crates/bimowl-cli/src/main.rs; `--final` in CLI, MCP and `--json` (`done`, `left`); live runs haiku-3 (12 calls) and sonnet-3 (9 calls), both pass
- Next step will use: crates/bimowl-glb, crates/bimowl-render, docs/PROJECT.md renderer part
- Run: `bimowl test examples/tower-30 --final`; `python3 scripts/eval.py office-frame`
- Decision: D-079; rust-version is now 1.88 (the code already needed it)
- Open: one run per model shows the direction, not a rate; office-frame live runs now pass 3 of 6
