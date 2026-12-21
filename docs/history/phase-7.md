# Phase 7 history

### phase-7/01-parameters — done (3316cf4)
- What exists: crates/bimowl-core/src/lang/params.rs (`Params::{read, unused}`), parser.rs
  `parse_with`, `Cursor::{number, expr}`, resolve `load_with(entry, loader, sets)`, CLI `--set`
  (load.rs `read_sets`), MCP `set`; goldens lang/params, lang/err-params, resolve/params.
- Next step will use: parser.rs `Cursor::{anchor, number, expr}`; tower-30 now has `let bay`.
- Run: `cargo run -q -p bimowl-cli -- check examples/tower-30 --set bay=8700`
- Decision: D-052. Evals rerun: 15/15.
- Open: `--set` takes numbers only, not expressions.

### phase-7/02-regions — done (79ab695)
- What exists: crates/bimowl-core/src/resolve/regions.rs (`Region{w,e,s,n}` of `Edge{axis, off,
  at}`, `B::{read_regions, find_region, points}`, `Region::{point, minus}`), ast `PointPat`,
  `Corner`, `Side`, `RegionBase`; parser `region`, `rectangle`, `corners`; tower-30 has 0 offsets.
- Next step will use: `Region` and `find_region` as the area rooms are cut from.
- Run: `cargo test -q -p bimowl-core --test resolve_golden` (tests/golden/resolve/regions.bimowl)
- Decision: D-053. tower-30 model text 5,005 → 4,636 bytes (−7 %), IFC byte-identical.
- Open: regions belong to the project, not to one template; rectangles only.
