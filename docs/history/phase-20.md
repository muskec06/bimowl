# Phase 20 history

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
