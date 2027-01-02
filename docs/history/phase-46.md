# Phase 46

### phase-46/04-phase-end — done (9f7adee)
- What exists: live task `evals/tasks/garden-new`, one run each of opus (43 of 40 calls, counts as failed, its house right) and sonnet (32, passes); phase report; phase 47 planned
- Next step will use: `garden-new/opus-1`: its first ground floor had a wall of the storey above over 3.4 m of nothing, and `structure` said "no warnings"
- Run: `python3 scripts/eval.py garden-new`
- Decision: D-341
- Open: what the runs met is the list of docs/steps/phase-47/00-what-the-runs-met.md

### phase-46/03b-furniture-outdoors — done (a9e560d)
- What exists: `site paving … as patio` is a region; a `space terrace|garden|patio|court` beside all floors stands on the paving or ground there (`furniture::in_garden`, `site::surface`), its pieces too, no W0507, no m2 in `areas`, no screed in `cost`, drawn on layer L-FURN under the sizes (`furniture::garden`); pieces `lounger`, `parasol` (over a table), `bench`; villa with a table, loungers by the pool, timber house with a bench on its veranda
- Next step will use: docs/steps/phase-46/04-phase-end.md; frozen binary for live runs
- Run: `bimowl render examples/villa --shot pool --draft`
- Decision: D-340
- Open: `layout` does not furnish terraces; on ground that falls a room of the garden is level; paving is not read back from IFC, so what stood on it then stands on its level

### phase-46/03a-hedges-fences-beds — done (667ef71)
- What exists: `site hedge|fence|bed <side> [gap … [from house]] [at … length …] [gate …]` (`model::Edging`, `geom::borders`: `parts`, `shut`, `blocks`, `sprigs`), open where paving goes through, on falling ground, on the site plan, in `tell`, `stats`, `qto`, `cost` (`map … hedge`), IFC and back, leaves in `render`; W0636 no way in, W0635 counts hedges; a shot `at` a point beside all floors is one from outside (`shots::outside`); a path up to the street no longer closes the holes of pools and floors in the ground
- Next step will use: `Site.patches`, `patch_top`, `PIECES` (core types.rs), W0507 in lint
- Run: `bimowl render examples/villa --shot garden --draft`
- Decision: D-339
- Open: a gate is an opening without a leaf; a hedge through a tree or a street's corner is not told

### phase-46/02-stairs-one-can-build — done (4768356)
- What exists: `type stair OAK material oak strings steel steps open` or `… material concrete thickness 150`, `stair OAK within …` (`model::StairType`, `geom::steps::made`: parts of treads, boards, strings or a leaning slab); volume, weight, IfcStairType with `Bimowl_Stair` and back, sections (`draw::strings::outline`: only lines around what lies together), headroom counts the slab; a file's ids with `\` on Windows
- Next step will use: `model::site` (`Trees`, `Patch`), `geom::site::site` (bodies by name)
- Run: `bimowl render examples/timber-house --shot stairs --draft`
- Decision: D-337, D-338
- Open: the volume of a stair is one sum under its material, also if its strings are of another; elevations show treads, not strings; the plain IFC has the steps, `--detail high` the whole body

### phase-46/01-facades-in-detail — done (7ab18f6)
- What exists: `look … joints upright 120 | lying 200 | 1200x600` (`model::Joints`), on elevations (`section::joint_lines`, `on_slope`: walls, gables, sloping roofs, fewer on small scales) and in `render` (`jointed()` in render.py, no two boards alike); the timber house has boards and tiles
- Next step will use: `geom::turning`, `geom::climbing`, `RailingType` as a pattern for a type of stair
- Run: `bimowl draw examples/timber-house --elevation south -o south.svg`
- Open: joints are not in the GLB of the web page nor in the IFC; no bond of bricks

### phase-46/00-what-the-runs-met — done (0037798)
- What exists: `stud 160 timber wool` (`Layer::studs`, 15 % timber, half a percent steel) in quantities, cost, weight, U, IFC, sizes; `test` names walls and floors without a price (`carbon::unpaid`) and its last line says so; topic `layers`; `--also "draw … -o x.png"`; a storey of partitions is no ground (W0516, W0517)
- Next step will use: `Finish` (`look …`), `section::facade`, `Sides::free`, `render.py` `surface()`
- Run: `bimowl forms walls`; `bimowl qto <model> --by layer`
- Decision: D-336
- Open: a floor on joists has no form; studs of steel are a bridge nobody counts

## Phase 46 steps

| Step | File | Status |
| --- | --- | --- |
| 00 What the runs met | 00-what-the-runs-met.md | done |
| 01 Facades in detail | 01-facades-in-detail.md | done |
| 02 Stairs one can build | 02-stairs-one-can-build.md | done |
| 03a Hedges, fences, beds | 03a-hedges-fences-beds.md | done |
| 03b Furniture outdoors | 03b-furniture-outdoors.md | done |
| 04 Phase end | 04-phase-end.md | done |
