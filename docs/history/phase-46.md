# Phase 46

### phase-46/01-facades-in-detail — done (HASH173)
- What exists: `look … joints upright 120 | lying 200 | 1200x600` (`model::Joints`), on elevations (`section::joint_lines`, `on_slope`: walls, gables, sloping roofs, fewer on small scales) and in `render` (`jointed()` in render.py, no two boards alike); the timber house has boards and tiles
- Next step will use: `geom::turning`, `geom::climbing`, `RailingType` as a pattern for a type of stair
- Run: `bimowl draw examples/timber-house --elevation south -o south.svg`
- Open: joints are not in the GLB of the web page nor in the IFC; no bond of bricks

### phase-46/00-what-the-runs-met — done (HASH172)
- What exists: `stud 160 timber wool` (`Layer::studs`, 15 % timber, half a percent steel) in quantities, cost, weight, U, IFC, sizes; `test` names walls and floors without a price (`carbon::unpaid`) and its last line says so; topic `layers`; `--also "draw … -o x.png"`; a storey of partitions is no ground (W0516, W0517)
- Next step will use: `Finish` (`look …`), `section::facade`, `Sides::free`, `render.py` `surface()`
- Run: `bimowl forms walls`; `bimowl qto <model> --by layer`
- Decision: D-336
- Open: a floor on joists has no form; studs of steel are a bridge nobody counts
