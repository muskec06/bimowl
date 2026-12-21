# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-7/04-progressive-design
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-6-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6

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
| 7 | Constraints and options | in progress |
| 8 | Visualization (photoreal stills and video) | planned |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 7

| Step | Status | Commit |
| --- | --- | --- |
| [01-parameters](steps/phase-7/01-parameters.md) | done | 3316cf4 |
| [02-regions](steps/phase-7/02-regions.md) | done | 79ab695 |
| [03-rooms-by-relation](steps/phase-7/03-rooms-by-relation.md) | done | 9763233 |
| [04-progressive-design](steps/phase-7/04-progressive-design.md) | pending | |
| [05-options](steps/phase-7/05-options.md) | pending | |
| [06-phase-8-plan](steps/phase-7/06-phase-8-plan.md) | pending | |

## Handoff notes (last 3)

### phase-7/03-rooms-by-relation — done (9763233)
- What exists: resolve/rooms.rs (`B::{rooms, wall_between}`, `Room`), ast `RoomsStmt`,
  `Target::Rooms`; bimowl-geom/src/poly.rs (`inside`, `covers`); qto `Row.within`,
  `Takeoff::{outer, part_of}`; residential-6 on regions and rooms (cost +4.6 %: partitions, doors).
- Next step will use: `Region` (massing outline), brief/src/eval.rs `evaluate`, `Takeoff::outer`.
- Run: `cargo run -q -p bimowl-cli -- show examples/residential-6 'L01/*/flat-1*'`
- Decision: D-054. Evals 15/15 on frozen starts (evals/start/).
- Open: rooms split in one direction at a time; overrides that change a wall's type do not move rooms.

### phase-7/02-regions — done (79ab695)
- What exists: crates/bimowl-core/src/resolve/regions.rs (`Region{w,e,s,n}` of `Edge{axis, off,
  at}`, `B::{read_regions, find_region, points}`, `Region::{point, minus}`), ast `PointPat`,
  `Corner`, `Side`, `RegionBase`; parser `region`, `rectangle`, `corners`; tower-30 has 0 offsets.
- Next step will use: `Region` and `find_region` as the area rooms are cut from.
- Run: `cargo test -q -p bimowl-core --test resolve_golden` (tests/golden/resolve/regions.bimowl)
- Decision: D-053. tower-30 model text 5,005 → 4,636 bytes (−7 %), IFC byte-identical.
- Open: regions belong to the project, not to one template; rectangles only.

### phase-7/01-parameters — done (3316cf4)
- What exists: crates/bimowl-core/src/lang/params.rs (`Params::{read, unused}`), parser.rs
  `parse_with`, `Cursor::{number, expr}`, resolve `load_with(entry, loader, sets)`, CLI `--set`
  (load.rs `read_sets`), MCP `set`; goldens lang/params, lang/err-params, resolve/params.
- Next step will use: parser.rs `Cursor::{anchor, number, expr}`; tower-30 now has `let bay`.
- Run: `cargo run -q -p bimowl-cli -- check examples/tower-30 --set bay=8700`
- Decision: D-052. Evals rerun: 15/15.
- Open: `--set` takes numbers only, not expressions.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
