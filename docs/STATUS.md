# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-18/06-walls-that-hold-earth
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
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
| [04b-demolition-plans](steps/phase-18/04b-demolition-plans.md) | done | 997439a |
| [05-twenty-thousand](steps/phase-18/05-twenty-thousand.md) | done | 308bf42 |
| [06-walls-that-hold-earth](steps/phase-18/06-walls-that-hold-earth.md) | pending | |
| [07-phase-end](steps/phase-18/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-18/05-twenty-thousand — done (308bf42)
- What exists: tests/fixtures/flats-40 (20,081 elements, 149 lines, no warnings); `Project::numbered_on(level)`; `labels::Field::near`; bimowl-homes keeps what the storey before had (`Last`); `rooms in flat-1, flat-2 …`, `door … between hall and bath of flat-1, flat-2`; `readme-numbers.py --times`
- Measured: before → now, seconds: check 8.3 → 2.3, IFC 4 to 7 → 1.1, draw --all 24 → 6.6 (before: beside other work); outputs of all examples and fixtures are byte-identical
- Next step will use: bimowl-geom `site.rs` (`outer`, `holes`, paving in `site`), `Patch` in bimowl-core `site.rs`, `check_patches` in resolve/mod.rs
- Run: python3 scripts/readme-numbers.py --times
- Decision: D-185
- Open: the 3D page was not tried with this model (its GLB is 2.7 MB); the resolver still goes through all drafts (0.2 to 0.4 s)

### phase-18/04b-demolition-plans — done (997439a)
- What exists: bimowl-draw `works.rs` (`Worked::of(p, g)`, `Worked::levels`, `plan`; layers A-DEMO, A-NEWW and their hatches, only in files that use them), `set::View::Works`, `foot(&Drawing)` (where a list goes under a drawing); `draw --level L00 --works`, 701 … in `draw --all`; words in assets/sheets.txt; check.sh builds the WebAssembly optimised
- Next step will use: `bimowl stats` (resolve time), scripts/readme-numbers.py, tests/fixtures/guggenheim (slowest to draw)
- Run: cargo run -q -p bimowl-cli -- draw tests/fixtures/refit --level L00 --works -o /tmp/works.svg
- Open: a level that the works take away altogether has no plan; furniture is left out; a label may touch the dashed arc of a door that goes; sections and elevations show the state after only

### phase-18/04a-standing-and-new — done (ee4c178)
- What exists: `works` line (`StmtKind::Works`, `Variant::before`, `Project::works` = `Works::Before|After` the other state); bimowl-changes `works.rs` (`of(p, g)` → `Works { down, new, t }`: share of each element, takeoff with `Row::down`; `done(p, g)`: what costs money); `bimowl works`, `--before`, MCP; `map … down` in price books; bimowl-ifc `status.rs`; tests/fixtures/refit
- Next step will use: `works::of`, `flat` in works.rs (outline and holes of a wall in its plane) for the pieces broken out and filled in; `LAYERS`, `STYLE` in svg.rs, `layer_style` in bimowl-dxf
- Run: cargo run -q -p bimowl-cli -- works tests/fixtures/refit --prices tests/fixtures/refit/refit.prices
- Decision: D-184 (one line splits the model; standing is told by place, not by name)
- Open: a room that changes counts as new, with all its finishes; joins of walls that change by less than their thickness are not counted; furniture of a room that is written again with the same name follows the new room

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
