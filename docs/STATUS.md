# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-17/03-lists
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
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
| [01-what-nobody-warned-of](steps/phase-17/01-what-nobody-warned-of.md) | done | b4da193 |
| [02-plot-rules](steps/phase-17/02-plot-rules.md) | done | daa191a |
| [03-lists](steps/phase-17/03-lists.md) | pending | |
| [04-drawing-set](steps/phase-17/04-drawing-set.md) | pending | |
| [05-sloping-ground](steps/phase-17/05-sloping-ground.md) | pending | |
| [06-shown-to-a-buyer](steps/phase-17/06-shown-to-a-buyer.md) | pending | |
| [07-phase-end](steps/phase-17/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-17/02-plot-rules — done (daa191a)
- What exists: `bimowl_geom::plot::built(p, g) -> Option<Built>` (plot, covered, storeys, free per side; exact, by a sweep over the outlines); a line in `stats`; briefs take `coverage`, `floor ratio`, `setback [side]` (`Brief::limits`, `eval::Ask`); `draw --site` has a table and the line up to which one may build (`bimowl_draw::Allowed`, layer C-SETB)
- By hand: villa 15.305 x 10.505 m twice, bend by the corners of its plate; both in tests of plot.rs
- Next step will use: the table of `draw --site` (`table` in outside.rs) as a pattern for lists on sheets
- Run: `target/release/bimowl test examples/villa`, `target/release/bimowl draw examples/villa --site -o site.svg`
- Decision: D-172
- Open: towns count balconies, cellars and shafts otherwise; no switches for that

### phase-17/01-what-nobody-warned-of — done (b4da193)
- What exists: crates/bimowl-lint/src/rooms.rs (`Plan`: the rooms and gaps of a level and which touch, `way`; W0562 no entrance, W0563 through a bedroom or bath), `open_roofs` (W0564) and W0561 overlapping openings in lib.rs; `foot` in access.rs
- Mended: examples/house (hall reaches the second bedroom; its brief asks 45 m2 of bedrooms), the tutorial, fixtures wing and savoye, the reference of podium-new (open lift shaft). curves and expand of tests/golden/resolve keep overlapping windows: they are not linted
- Next step will use: `p.site.ground`, bimowl-homes `Size` for areas, `rules tr` (docs/RULES.md)
- Run: `target/release/bimowl check examples/house`
- Decision: D-171
- Open: evals/tasks/house-clash still starts with the old house (W0563), its score does not ask for that

### phase-16/05-phase-end — done (4ea6c4f)
- What exists: agent task villa-new (villa with pool, trees and skylight) with a reference and two live runs, third runs of homes-new; W0560 columns on the highest level that carry nothing (`bare_columns` in crates/bimowl-lint/src/lib.rs); `stats` counts pools and terraces; pool and paving in `forms site`; the word skylight in the prompt; docs/steps/phase-17/ 01 to 07
- Next step will use: `ways` and crates/bimowl-lint/src/access.rs (doors, rooms), `bent_skylights`, runs homes-new/haiku-3 and villa-new/haiku-1
- Run: `python3 scripts/eval.py villa-new homes-new`
- Decision: D-170 (what phase 17 is)
- Open: docs/RELEASE.md (owner); AutoCAD, Revit and phone trials (owner)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
