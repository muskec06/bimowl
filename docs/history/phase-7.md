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

### phase-7/03-rooms-by-relation — done (9763233)
- What exists: resolve/rooms.rs (`B::{rooms, wall_between}`, `Room`), ast `RoomsStmt`,
  `Target::Rooms`; bimowl-geom/src/poly.rs (`inside`, `covers`); qto `Row.within`,
  `Takeoff::{outer, part_of}`; residential-6 on regions and rooms (cost +4.6 %: partitions, doors).
- Next step will use: `Region` (massing outline), brief/src/eval.rs `evaluate`, `Takeoff::outer`.
- Run: `cargo run -q -p bimowl-cli -- show examples/residential-6 'L01/*/flat-1*'`
- Decision: D-054. Evals 15/15 on frozen starts (evals/start/).
- Open: rooms split in one direction at a time; overrides that change a wall's type do not move rooms.

### phase-7/04-progressive-design — done (48edbca)
- What exists: `massing` statement (elements.rs `B::massing`, `Space.massing`), model/project.rs
  `Stage`, `Project::{stage, open_levels}`; brief eval.rs `Outcome.later`; `test --final`,
  `qto --by use`, MCP `final`; eval task office-new (empty start; Sonnet 5 calls, Haiku 22).
- Next step will use: resolve `load_with`, `Params::read`, `Takeoff::{outer, by_use}`, brief `evaluate`.
- Run: `cargo run -q -p bimowl-cli -- test tests/golden/test/massing.bimowl --brief tests/golden/test/massing.req`
- Decision: D-055. Interim report: docs/reports/2026-12-21-phase-7-interim.md.
- Open: massing is a rectangle per line; the stage is advice, agents may skip it.

### phase-7/05-options — done (4c3cabd)
- What exists: `option` blocks (ast `StmtKind::Option`, params.rs `Params::read(.., option, ..)`,
  resolve/files.rs `State::apply`, `Variant`, `Loaded.options`), `--option`; bimowl-qto/src/summary.rs
  `summary`; bimowl-cli/src/compare.rs `run`; MCP `compare` and `option`; tower-30 has three options.
- Next step will use: docs/PROJECT.md §5 and §7, D-016, D-017 (phase 8 plan).
- Run: `cargo run -q -p bimowl-cli -- compare examples/tower-30`
- Decision: D-056. DECISIONS.md is over 60 lines, but no changed decision is left to archive.
- Open: options do not combine; facade area counts parapets; tower-30 `low-floors` has 54 real
  beam-partition clashes on purpose: the table shows them.

### phase-7/06-phase-8-plan — done (591d80f)
- What exists: docs/steps/phase-8/01–08 (railings and balconies, frames and curtain walls, looks
  and site, shots, Blender bridge, material library, video, phase-9 plan); phase 7 report.
- Next step will use: resolve/elements.rs `B` (wall and slab placement), model/element.rs `Kind`,
  bimowl-qto/src/summary.rs (balconies must not hide the facade behind them).
- Run: `cat docs/steps/phase-8/01a-railings.md`
- Decision: none. download.blender.org, Poly Haven and ambientCG answer from the container (HTTP 200).
- Open: no live eval run used `option` or `compare` yet.


## Phase 7 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-parameters](../steps/phase-7/01-parameters.md) | done | 3316cf4 |
| [02-regions](../steps/phase-7/02-regions.md) | done | 79ab695 |
| [03-rooms-by-relation](../steps/phase-7/03-rooms-by-relation.md) | done | 9763233 |
| [04-progressive-design](../steps/phase-7/04-progressive-design.md) | done | 48edbca |
| [05-options](../steps/phase-7/05-options.md) | done | 4c3cabd |
| [06-phase-8-plan](../steps/phase-7/06-phase-8-plan.md) | done | 591d80f |
