# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-18/04b-demolition-plans
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-27-phase-18-interim.md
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
| [03a-what-changed](steps/phase-18/03a-what-changed.md) | done | d120311 |
| [03b-clouds](steps/phase-18/03b-clouds.md) | done | 396e892 |
| [04a-standing-and-new](steps/phase-18/04a-standing-and-new.md) | done | ee4c178 |
| [04b-demolition-plans](steps/phase-18/04b-demolition-plans.md) | pending | |
| [05-twenty-thousand](steps/phase-18/05-twenty-thousand.md) | pending | |
| [06-walls-that-hold-earth](steps/phase-18/06-walls-that-hold-earth.md) | pending | |
| [07-phase-end](steps/phase-18/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-18/04a-standing-and-new — done (ee4c178)
- What exists: `works` line (`StmtKind::Works`, `Variant::before`, `Project::works` = `Works::Before|After` the other state); bimowl-changes `works.rs` (`of(p, g)` → `Works { down, new, t }`: share of each element, takeoff with `Row::down`; `done(p, g)`: what costs money); `bimowl works`, `--before`, MCP; `map … down` in price books; bimowl-ifc `status.rs`; tests/fixtures/refit
- Next step will use: `works::of`, `flat` in works.rs (outline and holes of a wall in its plane) for the pieces broken out and filled in; `LAYERS`, `STYLE` in svg.rs, `layer_style` in bimowl-dxf
- Run: cargo run -q -p bimowl-cli -- works tests/fixtures/refit --prices tests/fixtures/refit/refit.prices
- Decision: D-184 (one line splits the model; standing is told by place, not by name)
- Open: a room that changes counts as new, with all its finishes; joins of walls that change by less than their thickness are not counted; furniture of a room that is written again with the same name follows the new room

### phase-18/03b-clouds — done (396e892)
- What exists: bimowl-draw `revised.rs` (`revised(old, new, sheet)`, `listed` → `Revised { clouds, places, gone }`), `svg::Mark::Cloud`, `Stamp::clouds`, `set::Entry::change`; crates/bimowl-cli/src/since.rs (`Since`); DXF layer A-ANNO-REVS; `title issue "B"`; `since` in the MCP tool `draw`; tests/golden/changes has issue A and B
- Next step will use: `LAYERS` and the styles in `svg.rs`, `layer_style` in bimowl-dxf for lines of what goes and what is new
- Run: cargo run -q -p bimowl-cli -- draw tests/golden/changes/new.bimowl --all --since tests/golden/changes/old.bimowl --pdf -o /tmp/new.pdf
- Decision: D-183 (clouds from the lines of two drawings, not from elements)
- Open: a type in the lists of doors and windows gets its cloud round the text under the picture only; DXF garden lines run past the border

### phase-18/03a-what-changed — done (d120311)
- What exists: crate bimowl-changes (`changes(State, State)` → `Changes` with levels, axes, defined, elements, same, quantities; `Change { was, now, renamed, notes }`, `Change::by_type`); `bimowl changes`, the MCP tool of that name; tests/golden/changes (two issues)
- Next step will use: `Change::was`/`now` (places in `Project::elements` of each state) for where the clouds go, `svg::title_block` and `set::cover_marks` for the revision
- Run: cargo run -q -p bimowl-cli -- changes tests/golden/changes/old.bimowl tests/golden/changes/new.bimowl
- Decision: D-182 (pairs by id, then by place; geometry, not text); step 03 split into 03a and 03b
- Open: finishes, holes for runs and a slab's balcony word are seen in quantities or not at all, not as changes of an element; the macOS job of `binaries` got no machine for 965896c

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
