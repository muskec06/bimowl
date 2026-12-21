# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-2/03-price-book-and-cost
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-1-phase-end.md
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
| [03-price-book-and-cost](steps/phase-2/03-price-book-and-cost.md) | pending | |
| [04-budget-export](steps/phase-2/04-budget-export.md) | pending | |
| [05-ifc-quantities](steps/phase-2/05-ifc-quantities.md) | pending | |
| [06-phase-3-plan](steps/phase-2/06-phase-3-plan.md) | pending | |

## Handoff notes (last 3)

### phase-2/02-takeoff — done (2b244f3)
- What exists: crate `bimowl-qto` — `takeoff(&Project, &Geometry) -> Takeoff{rows: Vec<Row>}`,
  `Row{id, kind, type_name, level, q: Vec<(Measure, f64)>}`, `Measure::{name, unit, parse}`,
  `Takeoff::{by_type, by_level}`, `fmt3`, `describe`; CLI `bimowl qto [--by type|level|element]
  [--json]`; goldens in tests/golden/examples/*.out; geom `Profile::perimeter`.
- Next step will use: `Measure::parse("net_volume"…)` names: count, length, height,
  gross_side_area, net_side_area, area, perimeter, volume, risers; `Row.type_name`.
- Run: `cargo run -q --release -p bimowl-cli -- qto examples/tower-30` (0.12 s)
- Open: space areas use the boundary on grid lines (gross, not net of walls).

### phase-2/01-wall-joins — done (b8b6648)
- What exists: bimowl-geom/src/joins.rs (`spans(p, walls) -> BTreeMap<usize, Span>`,
  `Span{u0, u1, gaps}.pieces()`); a wall item may now have several solids (crossings);
  GLB splits each solid around voids.
- Next step will use: `Item.solids` (sum over pieces), `Item.voids`, `net_volume()`.
- Run: `cargo test -q -p bimowl-geom`
- Decision: D-027 (join rules by model order). House L00 walls: 9300 / 7700 / 4250 mm.
- Open: true X crossings of equal walls cut only the later wall; voids reaching into a
  trimmed end are still subtracted in full (rare; lint in phase 3).

### phase-1/06-phase-2-plan — done (a1b6f03)
- What exists: docs/steps/phase-2/01–06 (wall joins, takeoff, price book + cost, CSV/XLSX
  budget, IFC base quantities + 0.5 % check, phase-3 plan); phase-1 table in docs/history.
- Next step will use: `bimowl_geom::build`, walls in `Geometry.items` (kind wall, solids[0]).
- Run: `bash scripts/check.sh`
- Decision: wall joins come first so phase-2 quantities never count corners twice.
- Open: tower 7,617 elements vs ~20,000 (§7); Revit open test is manual (phase 10).

## Tried and rejected
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
