# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-3/01-brief-format
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-2-phase-end.md
**Completed phases:** 0, 1, 2

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | done |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | in progress |
| 4 | Agent tooling (MCP, prompt, evals) | planned |
| 5 | Drawings (SVG, DXF) | planned |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 3

| Step | Status | Commit |
| --- | --- | --- |
| [01-brief-format](steps/phase-3/01-brief-format.md) | pending | |
| [02-brief-checks](steps/phase-3/02-brief-checks.md) | pending | |
| [03-geometric-lint](steps/phase-3/03-geometric-lint.md) | pending | |
| [04-clash](steps/phase-3/04-clash.md) | pending | |
| [05-ids](steps/phase-3/05-ids.md) | pending | |
| [06-phase-4-plan](steps/phase-3/06-phase-4-plan.md) | pending | |

## Handoff notes (last 3)

### phase-2/06-phase-3-plan — done (19e0757)
- What exists: docs/steps/phase-3/01–06 (brief format, `bimowl test`, geometric lint, clash,
  IDS via IfcTester, phase-4 plan); phase-2 table and notes in docs/history/phase-2.md.
- Next step will use: language/price-book line style for the brief; `bimowl_qto::takeoff`
  and `Measure::parse` for requirement subjects.
- Run: `bash scripts/check.sh`
- Decision: the brief is its own file (`<dir>/brief.req`), not part of the model (D-002 keeps
  the model the single source of truth for the building; the brief is the client's).
- Open: IfcTester licence/offline check is part of phase-3/05.

### phase-2/05-ifc-quantities — done (b2aa03a)
- What exists: bimowl-ifc `Ifc::elements` returns id → product; `Ifc::quantities(&Takeoff,
  &products)` writes IfcElementQuantity + IfcRelDefinesByProperties; ifc-validate.py compares
  every stored quantity with `qto --by element --json` and kernel volumes/slab areas (≤ 1,000
  elements) within 0.5 %.
- Next step will use: nothing new; phase 3 plans checks on top of qto/geom.
- Run: `python3 scripts/ifc-validate.py examples/*/` (house 129, residential 1,066 quantities)
- Decision: D-030. Open: tower IFC 10.2 MB, 0.30 s.

### phase-2/04-budget-export — done (30493e2)
- What exists: bimowl-cost/src/export.rs (`csv(&Cost) -> String`, `xlsx(&Cost, &Takeoff) ->
  Vec<u8>`, `zip(&[(name, bytes)])` stored ZIP); CLI `bimowl cost … --csv f --xlsx f`;
  scripts/xlsx-check.py (openpyxl totals and rows, CI and check.sh); goldens tests/golden/cost/.
- Next step will use: `bimowl_qto::takeoff` rows for IfcElementQuantity; ifc-validate.py.
- Run: `python3 scripts/xlsx-check.py examples/sample.prices examples/*/`
- Decision: D-029 (own XLSX writer; openpyxl as CI reader; scripts/requirements-ci.txt).
- Open: tower XLSX 2.9 MB (stored, no compression).

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
