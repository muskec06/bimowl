# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-17/01-what-nobody-warned-of
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-26-phase-16-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16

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
| 17 | The plot and a set of drawings (unnoticed mistakes, what the plot allows, lists, one numbered set, ground that falls) | in progress |

## Phase 17

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-nobody-warned-of](steps/phase-17/01-what-nobody-warned-of.md) | pending | |
| [02-plot-rules](steps/phase-17/02-plot-rules.md) | pending | |
| [03-lists](steps/phase-17/03-lists.md) | pending | |
| [04-drawing-set](steps/phase-17/04-drawing-set.md) | pending | |
| [05-sloping-ground](steps/phase-17/05-sloping-ground.md) | pending | |
| [06-shown-to-a-buyer](steps/phase-17/06-shown-to-a-buyer.md) | pending | |
| [07-phase-end](steps/phase-17/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-16/05-phase-end — done (@@H05@@)
- What exists: agent task villa-new (villa with pool, trees and skylight) with a reference and two live runs, third runs of homes-new; W0560 columns on the highest level that carry nothing (`bare_columns` in crates/bimowl-lint/src/lib.rs); `stats` counts pools and terraces; pool and paving in `forms site`; the word skylight in the prompt; docs/steps/phase-17/ 01 to 07
- Next step will use: `ways` and crates/bimowl-lint/src/access.rs (doors, rooms), `bent_skylights`, runs homes-new/haiku-3 and villa-new/haiku-1
- Run: `python3 scripts/eval.py villa-new homes-new`
- Decision: D-170 (what phase 17 is)
- Open: docs/RELEASE.md (owner); AutoCAD, Revit and phone trials (owner)

### phase-16/04-outside-on-plans — done (71c5210)
- What exists: `outside.rs` in bimowl-draw (`site` the plot sheet, `add` garden under the ground-floor plan, `garden` part and scale for coloured sheets, `below` stair from the storey below), layers C-PROP C-ROAD C-BLDG L-PVMT L-POOL L-TREE A-OVHD, `Drawing.within`, `poly::both`
- Goldens: house-L00 has its plot and street, nothing else moved; tower-L05 lost 4 lines, the crosses over its two stairs (a well with a stair has none)
- Next step will use: `draw --site`, also in `--all` when the model has `site ground`; the report is the phase report
- Run: target/release/bimowl draw examples/villa --site -o site.svg
- Decision: D-169
- Open: a tree at the edge of a full sheet may be cut by it

### phase-16/03b-openings-in-leaning-walls — done (7a9b455)
- What exists: `Tilt::piece` and `less` in crates/bimowl-geom/src/leans.rs (`less`: the wall as exact pieces around its holes), `Item::holes`, `Part::rakes`, `in_leaning` in crates/bimowl-geom/src/lib.rs; W0503 at every height of a leaning wall; plan at the cut, section, elevation, IFC out and back (`slanted` in crates/bimowl-ifcin/src/import.rs).
- tests/fixtures/leaning (window, door, opening) agrees with a hand calculation and IfcOpenShell, round trip without a difference.
- Next step will use: plan drawings in crates/bimowl-draw/src/lib.rs, `Earth` and site elements
- Run: `target/debug/bimowl draw tests/fixtures/leaning --all -o /tmp/ln`
- Decision: D-168
- Open: round leaning walls take no openings (E0110); the preview shows joints of the pieces a wall is cut into

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
