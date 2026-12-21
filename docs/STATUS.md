# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-2/05-ifc-quantities
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-2-interim.md
**Completed phases:** 0, 1

## Phases

| Phase | Name | Status |
| --- | --- | --- |
| 0 | Foundation (model core, language v0, resolver, examples) | done |
| 1 | IFC and 3D (own IFC4 writer, GLB, SVG preview, CI validation) | done |
| 2 | Quantities and cost | in progress |
| 3 | Checks (brief-as-tests, lint, clash, IDS) | planned |
| 4 | Agent tooling (MCP, prompt, evals) | planned |
| 5 | Drawings (SVG, DXF) | planned |
| 6 | IFC in (reader adapter) | planned |
| 7 | Constraints and options | planned |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 2

| Step | Status | Commit |
| --- | --- | --- |
| [01-wall-joins](steps/phase-2/01-wall-joins.md) | done | b8b6648 |
| [02-takeoff](steps/phase-2/02-takeoff.md) | done | 2b244f3 |
| [03-price-book-and-cost](steps/phase-2/03-price-book-and-cost.md) | done | 534e792 |
| [04-budget-export](steps/phase-2/04-budget-export.md) | done | 30493e2 |
| [05-ifc-quantities](steps/phase-2/05-ifc-quantities.md) | pending | |
| [06-phase-3-plan](steps/phase-2/06-phase-3-plan.md) | pending | |

## Handoff notes (last 3)

### phase-2/04-budget-export — done (30493e2)
- What exists: bimowl-cost/src/export.rs (`csv(&Cost) -> String`, `xlsx(&Cost, &Takeoff) ->
  Vec<u8>`, `zip(&[(name, bytes)])` stored ZIP); CLI `bimowl cost … --csv f --xlsx f`;
  scripts/xlsx-check.py (openpyxl totals and rows, CI and check.sh); goldens tests/golden/cost/.
- Next step will use: `bimowl_qto::takeoff` rows for IfcElementQuantity; ifc-validate.py.
- Run: `python3 scripts/xlsx-check.py examples/sample.prices examples/*/`
- Decision: D-029 (own XLSX writer; openpyxl as CI reader; scripts/requirements-ci.txt).
- Open: tower XLSX 2.9 MB (stored, no compression).

### phase-2/03-price-book-and-cost — done (534e792)
- What exists: crate `bimowl-cost` — `parse(entry, loader) -> (Book, diags)`, `cost(&Book,
  &Takeoff) -> (Cost{currency, lines: Vec<Line>, total, unpriced}, diags)`, `money`, `decimal`,
  `milli`; qto `Row.material`, `Measure::of(kind)`; CLI `bimowl cost <model> --prices <book>
  [--json]`; docs/PRICEBOOK.md; examples/sample.prices (made-up prices).
- Next step will use: `Line{code, description, unit, quantity (milli), price, amount (minor)}`.
- Run: `cargo run -q -p bimowl-cli -- cost examples/house --prices examples/sample.prices`
- Decision: D-028 (format, integer money, codes E0201–E0208 / W0201–W0202).

### phase-2/02-takeoff — done (2b244f3)
- What exists: crate `bimowl-qto` — `takeoff(&Project, &Geometry) -> Takeoff{rows: Vec<Row>}`,
  `Row{id, kind, type_name, level, q: Vec<(Measure, f64)>}`, `Measure::{name, unit, parse}`,
  `Takeoff::{by_type, by_level}`, `fmt3`, `describe`; CLI `bimowl qto [--by type|level|element]
  [--json]`; goldens in tests/golden/examples/*.out; geom `Profile::perimeter`.
- Next step will use: `Measure::parse("net_volume"…)` names: count, length, height,
  gross_side_area, net_side_area, area, perimeter, volume, risers; `Row.type_name`.
- Run: `cargo run -q --release -p bimowl-cli -- qto examples/tower-30` (0.12 s)
- Open: space areas use the boundary on grid lines (gross, not net of walls).

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
