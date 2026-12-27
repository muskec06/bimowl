# Phase 18 history

### phase-18/01-doors-that-open — done (8ea1721)
- What exists: crates/bimowl-lint/src/usable/stairs.rs (`ends` W0566, `glass` W0567, `steep` W0568); usable.rs `swings` (W0542 also stairs and leaves that meet, on levels without rooms too); `into <room>` for doors (`Door.into`, `opens_to` in resolve/rooms.rs, `leaves` in bimowl-geom)
- Evals: Opus runs of homes-new and plot-new (best plans so far, over the call limit); six older live runs now fail, six references mended; `given` in scripts/eval.py leaves out warnings the start has itself
- Next step will use: `draw`/`set` text through one list of words per language
- Run: cargo test -q -p bimowl-lint --lib
- Decision: D-179, D-180
- Open: `at` counts from the wall's start, so on the north and west side of a `loop` it counts from the far end of `between A and B` (it misled our own references); the hinge side of a leaf cannot be chosen; IFC door swing does not follow `into`

### phase-18/02-sheets-in-turkish — done (99c6e99)
- What exists: assets/sheets.txt and bimowl-draw `say.rs` (`say`, `word`, `usage`, `stuff`, `name`, `decimal`), `Drawing::language`; `svg::Mark`, `title_block`, `from_sheet`, `set::cover_marks`; bimowl-dxf `stamped`; scripts/dxf-check.py knows the layer A-ANNO-TTLB
- Next step will use: `set::Entry` (number, title, scale, paper) and `Stamp::words` for the number of an issue
- Run: cargo test -q -p bimowl-draw --test language
- Decision: D-181 (English is the key of the table; border, title block and cover of DXF in model space)
- Open: on DXF the garden runs past the border and under the title block (the PDF clips it); a room name no table knows (`pass-up`) stays in the list of rooms; German words not read by a German speaker

### phase-18/03a-what-changed — done (d120311)
- What exists: crate bimowl-changes (`changes(State, State)` → `Changes` with levels, axes, defined, elements, same, quantities; `Change { was, now, renamed, notes }`, `Change::by_type`); `bimowl changes`, the MCP tool of that name; tests/golden/changes (two issues)
- Next step will use: `Change::was`/`now` (places in `Project::elements` of each state) for where the clouds go, `svg::title_block` and `set::cover_marks` for the revision
- Run: cargo run -q -p bimowl-cli -- changes tests/golden/changes/old.bimowl tests/golden/changes/new.bimowl
- Decision: D-182 (pairs by id, then by place; geometry, not text); step 03 split into 03a and 03b
- Open: finishes, holes for runs and a slab's balcony word are seen in quantities or not at all, not as changes of an element; the macOS job of `binaries` got no machine for 965896c

### phase-18/03b-clouds — done (396e892)
- What exists: bimowl-draw `revised.rs` (`revised(old, new, sheet)`, `listed` → `Revised { clouds, places, gone }`), `svg::Mark::Cloud`, `Stamp::clouds`, `set::Entry::change`; crates/bimowl-cli/src/since.rs (`Since`); DXF layer A-ANNO-REVS; `title issue "B"`; `since` in the MCP tool `draw`; tests/golden/changes has issue A and B
- Next step will use: `LAYERS` and the styles in `svg.rs`, `layer_style` in bimowl-dxf for lines of what goes and what is new
- Run: cargo run -q -p bimowl-cli -- draw tests/golden/changes/new.bimowl --all --since tests/golden/changes/old.bimowl --pdf -o /tmp/new.pdf
- Decision: D-183 (clouds from the lines of two drawings, not from elements)
- Open: a type in the lists of doors and windows gets its cloud round the text under the picture only; DXF garden lines run past the border

### phase-18/04a-standing-and-new — done (ee4c178)
- What exists: `works` line (`StmtKind::Works`, `Variant::before`, `Project::works` = `Works::Before|After` the other state); bimowl-changes `works.rs` (`of(p, g)` → `Works { down, new, t }`: share of each element, takeoff with `Row::down`; `done(p, g)`: what costs money); `bimowl works`, `--before`, MCP; `map … down` in price books; bimowl-ifc `status.rs`; tests/fixtures/refit
- Next step will use: `works::of`, `flat` in works.rs (outline and holes of a wall in its plane) for the pieces broken out and filled in; `LAYERS`, `STYLE` in svg.rs, `layer_style` in bimowl-dxf
- Run: cargo run -q -p bimowl-cli -- works tests/fixtures/refit --prices tests/fixtures/refit/refit.prices
- Decision: D-184 (one line splits the model; standing is told by place, not by name)
- Open: a room that changes counts as new, with all its finishes; joins of walls that change by less than their thickness are not counted; furniture of a room that is written again with the same name follows the new room

### phase-18/04b-demolition-plans — done (997439a)
- What exists: bimowl-draw `works.rs` (`Worked::of(p, g)`, `Worked::levels`, `plan`; layers A-DEMO, A-NEWW and their hatches, only in files that use them), `set::View::Works`, `foot(&Drawing)` (where a list goes under a drawing); `draw --level L00 --works`, 701 … in `draw --all`; words in assets/sheets.txt; check.sh builds the WebAssembly optimised
- Next step will use: `bimowl stats` (resolve time), scripts/readme-numbers.py, tests/fixtures/guggenheim (slowest to draw)
- Run: cargo run -q -p bimowl-cli -- draw tests/fixtures/refit --level L00 --works -o /tmp/works.svg
- Open: a level that the works take away altogether has no plan; furniture is left out; a label may touch the dashed arc of a door that goes; sections and elevations show the state after only

### phase-18/05-twenty-thousand — done (308bf42)
- What exists: tests/fixtures/flats-40 (20,081 elements, 149 lines, no warnings); `Project::numbered_on(level)`; `labels::Field::near`; bimowl-homes keeps what the storey before had (`Last`); `rooms in flat-1, flat-2 …`, `door … between hall and bath of flat-1, flat-2`; `readme-numbers.py --times`
- Measured: before → now, seconds: check 8.3 → 2.3, IFC 4 to 7 → 1.1, draw --all 24 → 6.6 (before: beside other work); outputs of all examples and fixtures are byte-identical
- Next step will use: bimowl-geom `site.rs` (`outer`, `holes`, paving in `site`), `Patch` in bimowl-core `site.rs`, `check_patches` in resolve/mod.rs
- Run: python3 scripts/readme-numbers.py --times
- Decision: D-185
- Open: the 3D page was not tried with this model (its GLB is 2.7 MB); the resolver still goes through all drafts (0.2 to 0.4 s)

### phase-18/06-walls-that-hold-earth — done (1215ab9)
- What exists: `Patch::{level, wall, guard}`, `Project::{beside, patch_top, earth_at}` in bimowl-core site.rs; bimowl-geom `terraces.rs` (`terraces(p) -> Vec<Terrace>`: walls, guard, cut, fill; bodies `terrace.1.south[.guard]`); layer L-WALL; W0569, W0570; fixture `slope` has a terrace and a level garden
- Next step will use: scripts/eval.py and the evals folder for the live runs; `works` and `changes` for the task on a standing building
- Run: cargo run -q -p bimowl-cli -- stats tests/fixtures/slope
- Decision: D-186
- Open: every side with a step gets a wall (no opening, no steps down to the garden, so no drive up to a street); the terraces are not in the price, the spreadsheet or IFC; ground beside a terrace on a neighbour's side of the plot is not looked at

### phase-18/07-phase-end — done (9f461ef)
- What exists: agent tasks standing-new (work on a standing house) and slope-new (house with a terrace on ground that falls), evals/start/standing-house, four live runs, docs/reports/2026-12-27-phase-18-phase-end.md, docs/steps/phase-19/
- Found by looking at the plans: a path that ends at a wall, a stair hole without a guard, a door over the hole of a stair (our own first draft): no check says so → phase-19/01
- Next step will use: bimowl-lint access.rs (`paint`, `Project::earth_at`), usable.rs `Hole::strip`, usable/stairs.rs (`hole`), runs slope-new/*
- Run: BIMOWL=target/release/bimowl python3 scripts/eval.py slope-new standing-new
- Decision: D-187
- Open: the owner's trials and docs/RELEASE.md; live runs need target/release/bimowl in the checkout the runs are written to

## Phase 18 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-doors-that-open](../steps/phase-18/01-doors-that-open.md) | done | 8ea1721 |
| [02-sheets-in-turkish](../steps/phase-18/02-sheets-in-turkish.md) | done | 99c6e99 |
| [03a-what-changed](../steps/phase-18/03a-what-changed.md) | done | d120311 |
| [03b-clouds](../steps/phase-18/03b-clouds.md) | done | 396e892 |
| [04a-standing-and-new](../steps/phase-18/04a-standing-and-new.md) | done | ee4c178 |
| [04b-demolition-plans](../steps/phase-18/04b-demolition-plans.md) | done | 997439a |
| [05-twenty-thousand](../steps/phase-18/05-twenty-thousand.md) | done | 308bf42 |
| [06-walls-that-hold-earth](../steps/phase-18/06-walls-that-hold-earth.md) | done | 1215ab9 |
| [07-phase-end](../steps/phase-18/07-phase-end.md) | done | 9f461ef |
