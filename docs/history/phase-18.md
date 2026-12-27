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
