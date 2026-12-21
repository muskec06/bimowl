# Phase 2 history

Older handoff notes, newest first.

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

### phase-2/01-wall-joins — done (b8b6648)
- What exists: bimowl-geom/src/joins.rs (`spans(p, walls) -> BTreeMap<usize, Span>`,
  `Span{u0, u1, gaps}.pieces()`); a wall item may now have several solids (crossings);
  GLB splits each solid around voids.
- Next step will use: `Item.solids` (sum over pieces), `Item.voids`, `net_volume()`.
- Run: `cargo test -q -p bimowl-geom`
- Decision: D-027 (join rules by model order). House L00 walls: 9300 / 7700 / 4250 mm.
- Open: true X crossings of equal walls cut only the later wall; voids reaching into a
  trimmed end are still subtracted in full (rare; lint in phase 3).

## Phase 2

| Step | Status | Commit |
| --- | --- | --- |
| [01-wall-joins](../steps/phase-2/01-wall-joins.md) | done | b8b6648 |
| [02-takeoff](../steps/phase-2/02-takeoff.md) | done | 2b244f3 |
| [03-price-book-and-cost](../steps/phase-2/03-price-book-and-cost.md) | done | 534e792 |
| [04-budget-export](../steps/phase-2/04-budget-export.md) | done | 30493e2 |
| [05-ifc-quantities](../steps/phase-2/05-ifc-quantities.md) | done | b2aa03a |
| [06-phase-3-plan](../steps/phase-2/06-phase-3-plan.md) | done | 19e0757 |
