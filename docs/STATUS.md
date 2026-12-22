# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-10/02-renderer-export
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-9-phase-end.md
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
| [01-one-verdict](steps/phase-10/01-one-verdict.md) | done | PENDING101 |
| [02-renderer-export](steps/phase-10/02-renderer-export.md) | pending | |
| [03-dwg-converter](steps/phase-10/03-dwg-converter.md) | pending | |
| [04-autolisp](steps/phase-10/04-autolisp.md) | pending | |
| [05-revit-bridge](steps/phase-10/05-revit-bridge.md) | pending | |
| [06-phase-11-plan](steps/phase-10/06-phase-11-plan.md) | pending | |

## Handoff notes (last 3)

### phase-10/01-one-verdict — done (PENDING101)
- What exists: `Finish::of`, `Finish::verdict`, `clash_lines`, `lints` in crates/bimowl-cli/src/main.rs; `--final` in CLI, MCP and `--json` (`done`, `left`); live runs haiku-3 (12 calls) and sonnet-3 (9 calls), both pass
- Next step will use: crates/bimowl-glb, crates/bimowl-render, docs/PROJECT.md renderer part
- Run: `bimowl test examples/tower-30 --final`; `python3 scripts/eval.py office-frame`
- Decision: D-079; rust-version is now 1.88 (the code already needed it)
- Open: one run per model shows the direction, not a rate; office-frame live runs now pass 3 of 6

### phase-10/00b-plan-labels — done (f734250)
- What exists: crates/bimowl-draw/src/labels.rs (`Field::take`, `settle_dims`, `collisions`, `dim_text_at`), `annotate` and `spots` in lib.rs; test `labels_do_not_collide` (0 on every level of the three examples)
- Next step will use: `fn test` and `fn clash` in crates/bimowl-cli/src/main.rs, `test` in crates/bimowl-mcp/src/lib.rs, docs/AGENT-PROMPT.md, scripts/eval-live.py
- Run: `cargo test -q -p bimowl-draw`
- Decision: D-078
- Open: thin lines (grid, slab edge) may still pass under a text; sections and elevations keep the old placement; the text width in AutoCAD was estimated from one screenshot

### phase-10/00-autocad-opens-dxf — done (a6d756c)
- What exists: bimowl-dxf `plain` (`\U+XXXX`), plot styles, multiline style, CLASSES, more header variables; scripts/dxf-check.py `raw` (handles, plot styles, classes, ASCII)
- Next step will use: crates/bimowl-draw (`Shape::Text`, `Shape::Dim`, `text_size`), bimowl-dxf `dim_geom`
- Run: `python3 scripts/dxf-check.py examples/residential-6`
- Decision: D-077
- Open: confirmed 2026-12-22: the owner's AutoCAD 2024 opens the new residential-6 L01; the other drawings and other CAD programs are untried; labels collide (00b)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
