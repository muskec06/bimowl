# Phase 2 history

Older handoff notes, newest first.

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
