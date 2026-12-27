# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-18/03b-clouds
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-27-phase-17-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17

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
| 7 | Constraints and options | done |
| 8 | Visualization (photoreal stills and video) | done |
| 9 | Structure | done |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | done |
| 11 | Building services (room for them, main runs) | done |
| 12 | Productization | done |
| 13 | Real buildings (stairs, ways out, angles, half storeys, foundations) | done |
| 14 | Whole buildings, fewer mistakes (round trips, foundations, loads of services, schedule, round roofs) | done |
| 15 | To show and to sell (homes, sales plans, PDF, catalogue, boards, a villa, prices and sun, a page to choose on) | done |
| 16 | Checks and shapes left over (size before shape, footings at two depths, holes in slopes, the garden on plans) | done |
| 17 | The plot and a set of drawings (unnoticed mistakes, what the plot allows, lists, one numbered set, ground that falls) | done |
| 18 | Buildings that change (doors that open, sheets in the model's language, what changed, standing buildings, 20,000 elements, walls that hold earth) | in progress |

## Phase 18

| Step | Status | Commit |
| --- | --- | --- |
| [01-doors-that-open](steps/phase-18/01-doors-that-open.md) | done | 8ea1721 |
| [02-sheets-in-turkish](steps/phase-18/02-sheets-in-turkish.md) | done | 99c6e99 |
| [03a-what-changed](steps/phase-18/03a-what-changed.md) | done | HASH1803 |
| [03b-clouds](steps/phase-18/03b-clouds.md) | pending | |
| [04-standing-and-new](steps/phase-18/04-standing-and-new.md) | pending | |
| [05-twenty-thousand](steps/phase-18/05-twenty-thousand.md) | pending | |
| [06-walls-that-hold-earth](steps/phase-18/06-walls-that-hold-earth.md) | pending | |
| [07-phase-end](steps/phase-18/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-18/03a-what-changed — done (HASH1803)
- What exists: crate bimowl-changes (`changes(State, State)` → `Changes` with levels, axes, defined, elements, same, quantities; `Change { was, now, renamed, notes }`, `Change::by_type`); `bimowl changes`, the MCP tool of that name; tests/golden/changes (two issues)
- Next step will use: `Change::was`/`now` (places in `Project::elements` of each state) for where the clouds go, `svg::title_block` and `set::cover_marks` for the revision
- Run: cargo run -q -p bimowl-cli -- changes tests/golden/changes/old.bimowl tests/golden/changes/new.bimowl
- Decision: D-182 (pairs by id, then by place; geometry, not text); step 03 split into 03a and 03b
- Open: finishes, holes for runs and a slab's balcony word are seen in quantities or not at all, not as changes of an element; the macOS job of `binaries` got no machine for 965896c

### phase-18/02-sheets-in-turkish — done (99c6e99)
- What exists: assets/sheets.txt and bimowl-draw `say.rs` (`say`, `word`, `usage`, `stuff`, `name`, `decimal`), `Drawing::language`; `svg::Mark`, `title_block`, `from_sheet`, `set::cover_marks`; bimowl-dxf `stamped`; scripts/dxf-check.py knows the layer A-ANNO-TTLB
- Next step will use: `set::Entry` (number, title, scale, paper) and `Stamp::words` for the number of an issue
- Run: cargo test -q -p bimowl-draw --test language
- Decision: D-181 (English is the key of the table; border, title block and cover of DXF in model space)
- Open: on DXF the garden runs past the border and under the title block (the PDF clips it); a room name no table knows (`pass-up`) stays in the list of rooms; German words not read by a German speaker

### phase-18/01-doors-that-open — done (8ea1721)
- What exists: crates/bimowl-lint/src/usable/stairs.rs (`ends` W0566, `glass` W0567, `steep` W0568); usable.rs `swings` (W0542 also stairs and leaves that meet, on levels without rooms too); `into <room>` for doors (`Door.into`, `opens_to` in resolve/rooms.rs, `leaves` in bimowl-geom)
- Evals: Opus runs of homes-new and plot-new (best plans so far, over the call limit); six older live runs now fail, six references mended; `given` in scripts/eval.py leaves out warnings the start has itself
- Next step will use: `draw`/`set` text through one list of words per language
- Run: cargo test -q -p bimowl-lint --lib
- Decision: D-179, D-180
- Open: `at` counts from the wall's start, so on the north and west side of a `loop` it counts from the far end of `between A and B` (it misled our own references); the hinge side of a leaf cannot be chosen; IFC door swing does not follow `into`

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
