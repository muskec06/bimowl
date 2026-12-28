# Phase 20 history

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-say-it-once](../steps/phase-20/01-say-it-once.md) | done | 58fab61 |
| [02a-see-what-one-has-drawn](../steps/phase-20/02a-see-what-one-has-drawn.md) | done | ec2f325 |
| [02b-a-sheet-in-words](../steps/phase-20/02b-a-sheet-in-words.md) | done | 2d4c3b9 |
| [03-plans-with-gardens](../steps/phase-20/03-plans-with-gardens.md) | done | 5f9f572 |
| [04a-sizes-for-fitters](../steps/phase-20/04a-sizes-for-fitters.md) | done | 289adc2 |
| [04b-points-for-fitters](../steps/phase-20/04b-points-for-fitters.md) | done | 9f3b321 |
| [05a-works-to-the-end](../steps/phase-20/05a-works-to-the-end.md) | done | 852f56a |
| [05b-ifc-read-in](../steps/phase-20/05b-ifc-read-in.md) | done | c954588 |
| [06a-quick-checks](../steps/phase-20/06a-quick-checks.md) | done | 33aba5f |
| [06b-guards-of-flights](../steps/phase-20/06b-guards-of-flights.md) | done | 50f7d08 |
| [07-phase-end](../steps/phase-20/07-phase-end.md) | done | 11c80db |

### phase-20/01-say-it-once — done (58fab61)
- What exists: assets/words.txt, model/words.rs (`usual`, `part`); nearest word in hints of E0104; door names by `into` (`beside_another`); lint usable/advice.rs (`advice`, over `Trial::wrong`): "the room is fine with `table on …`"; `furnish --with shower,washer`, `TABLE-2`
- Next step will use: `svg` of bimowl-draw and the MCP tools in crates/bimowl-mcp/src/lib.rs
- Run: python3 scripts/eval.py fitter-new --verbose
- Decision: D-197
- Open: two windows in one bay still need `as` (the hint gives the name); W0518 waits for errors to be gone, as the wrong words that caused them are now known

### phase-20/02a-see-what-one-has-drawn — done (ec2f325)
- What exists: crates bimowl-svg (reader: `State::of`, `shape`, `clip`, `placed`, from bimowl-pdf) and bimowl-png (`png(svg, long) -> Png{bytes, size, missing, skipped}`; flat.rs, raster.rs, letters.rs, deflate.rs from bimowl-page); assets/letters.txt; CLI `write_sheet`, `Format::Png`; MCP `picture`, `Host{run, read}`
- Next step will use: bimowl-draw room.rs (walls of a room) and `Drawing` of a plan; flags of `draw` in crates/bimowl-cli/src/main.rs
- Run: bimowl draw examples/house --level L00 -o plan.png
- Decision: D-198
- Open: macOS and Windows compare the pictures in binaries.yml (scripts/package.sh); no runner for macOS came for 3d60dca

### phase-20/02b-a-sheet-in-words — done (2d4c3b9)
- What exists: crates/bimowl-draw/src/tell.rs (`room(p, g, word)`, `plan(p, g, level)`, at most `MOST` = 15 lines); room.rs `told`, `Wall::things` (doors, windows, holes and pieces of a wall with their places); `draw --tell` in the CLI and in MCP (`tell`)
- Next step will use: `sales::cut`, `coloured` plans and `tell::plan` for what is round a home
- Run: bimowl draw examples/villa --room villa.kitchen --tell
- Decision: D-199
- Open: balconies, railings and columns are not in the words of a plan; a door to a stair hall nobody drew as a space is "no named room"

### phase-20/03-plans-with-gardens — done (5f9f572)
- What exists: outside.rs `attached` (where sizes go round), `shown` (which plan a terrace is on), `give_way` (lines behind texts), `trimmed` (garden cut at border and title block, used by bimowl-dxf); labels.rs `taken`; svg.rs `windows`; lib.rs `annotate`: a room's label stays in its room
- Next step will use: room.rs `told`, `Wall::things`, `settle_dims` for sizes of pieces; `labels::Field::take` for places of points
- Run: bimowl draw tests/fixtures/slope --level B1 -o b1.png
- Decision: D-200
- Open: heights of `flats-40` in an elevation at 1:1000 lie on each other; small rooms at an angle have labels over their walls

### phase-20/04a-sizes-for-fitters — done (289adc2)
- What exists: draw/room.rs: `sides` + `Side::round` (a round wall is one side; `local`/`place` go along it), `View::rows` (sizes round the plan: `Wall.deep`, `Wall.holes`), `View::parts`/`elevation` (a wall in parts), `packed` (first sheet with room), `around` (own doors only); lint fit.rs `sills` (W0574)
- Next step will use: `Wall.things` (what is at a wall, x and z from its left corner), `Side::place` (point in plan for x), `Block::push`, `Kind::Piece` with `PieceType::sanitary`
- Run: `cargo test -p bimowl-draw --test room`; `bimowl draw examples/villa --room villa.kitchen --png`
- Decision: D-201; villa's linen cupboard stood before the laundry window (found by W0574) and went to the west wall; haiku-1 of flat-interior fails the new check, 15 → 14 of 40 pass
- Open: columns that stand free of a round wall have no size along it; a door in a round wall is measured on the inner face (895 of 900)

### phase-20/04b-points-for-fitters — done (9f3b321)
- What exists: crate bimowl-points (`points(p, g) -> Found {points}`, `warnings` W0575/W0576, `sums`; own.rs `asks` = what each piece brings), core `Points`/`PointItem` (`points` line), `Project::pieces_called`; draw/fitters.rs (signs, heights, legend), ifc/points.rs; `qto --by point`
- Next step will use: bimowl-changes `works::of`, geom `terraces`
- Run: `cargo run -q -p bimowl-cli -- draw examples/villa --room L01/villa.ensuite -o x.png`
- Decision: D-202; points in the IFC only of models with a `points` line; none in glass walls
- Open: drains in the floor and lights at the ceiling have no sizes from the walls; in a leaning wall the point is at the place of its foot

### phase-20/05a-works-to-the-end — done (852f56a)
- What exists: changes/works.rs (`Altered`, `altered`, rooms as `Flat`), changes/lib.rs (`Note::Holes`, `Note::Balcony`, `layers`, `overlap`), cli/works.rs (`altered`, terrace rows, JSON), ifc/status.rs (terraces), tests/fixtures/stops
- Next step will use: ifcin/ground.rs `terraces` (its `Part`s have no bodies yet), ifcin/import.rs `swing`
- Run: `bimowl works tests/fixtures/stops`
- Decision: D-203 rooms are taken by their floor; a lift with other stops is altered and has no quantity
- Open: rooms are compared within one storey by name or by at least half of their floor

### phase-20/05b-ifc-read-in — done (c954588)
- What exists: ifcin/solid.rs (`pieces`, `under_plane`), ifcin/ground.rs (`around`), ifcin/import.rs (`operation`), `Frame::leaves`, geom/doors.rs (`swing` in leaning walls), geom/terraces.rs (`standing`), `preview x.ifc --site`
- Next step will use: `ElementData::Stair` / `Ramp`, `geom::railing`, lint/falls.rs (W0572)
- Run: `cargo test -q -p bimowl-ifcin`
- Decision: a file without ground shows what stands of its terraces, no ground made up
- Open: the look of a glazed door is not read (it is brown in a picture); ground and paving are not in the IFC

### phase-20/06a-quick-checks — done (33aba5f)
- What exists: structure/loads.rs (`Alike`: storeys alike share where the pieces of a floor go), lint/street.rs (`shut`, stops when every door is reached), access.rs (`runs`, `fill`), rooms.rs (`Plan::new` with the storey before), `Track::places`, words.rs (`ROWS`)
- Found: loads were found piece by piece on each storey, and the street was walked over the whole plot; the same machine: tower-30 0.77 → 0.42 s, flats-40 1.24 → 0.99 s, output of `check --all` and `structure` of 33 models unchanged
- Page: the crates `check` runs in are built for speed (bimowl.wasm 1.94 → 2.15 MB gzipped); warnings after an edit of flats-40 2.2 → 1.3–1.5 s
- Run: `python3 scripts/readme-numbers.py --times`; `NODE_PATH=$(npm root -g) node scripts/page-times.mjs`
- Open: the goals (0.3 s, 1 s) are not reached; what is left is spread thin (raster of each storey, ways past furniture, options resolved again), the next big gain would be threads

### phase-20/06b-guards-of-flights — done (50f7d08)
- What exists: `stair … railing R11 [left|right|both]`, ramps too: `Clause::Guard`, core/resolve/flights.rs (`guards`, `settle`), `Railing.foot`; geom `climbing`; lint/flights.rs (W0577); ifcin `climbing`, `round_strip`; draw `hidden` (walls of two storeys hide a guard together)
- Next step will use: scripts/eval.py, the tasks of evals/ (`fitter-new`), docs/PROJECT.md §5
- Run: `bimowl draw examples/office --section S1`; `cargo test -p bimowl-lint a_flight_has_a_guard`
- Decision: D-205 (without a side: the well side of a stair that turns, else both)
- All examples have their guards; every stair of theirs was open along its well before. 4 recorded runs that passed now miss W0577 and say so in their record; the budgets of residential-6 and round-tower went up by 1 % and 0.1 % for the guards
- Open: the side of a landing is not looked at; fixtures guggenheim and savoye keep their open sides; two rails stand side by side where the flights touch

### phase-20/07-phase-end — done (11c80db)
- What exists: evals task storey-new with reference; live runs of it and of fitter-new (`opus-2`, `sonnet-2`); docs/steps/phase-21; the phase report
- Next step will use: scripts/eval.py, crates/bimowl-cli/src/main.rs (`draw --tell`, `furnish --with`), assets/words.txt, core lang errors
- Run: `python3 scripts/eval.py storey-new --verbose`
- Decision: D-206
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
