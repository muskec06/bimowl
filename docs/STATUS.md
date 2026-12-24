# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-13/04c-wing-example
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-24-phase-13-interim-1.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12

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
| 13 | Real buildings (stairs, ways out, angles, half storeys, foundations) | in progress |

## Phase 13

| Step | Status | Commit |
| --- | --- | --- |
| [01a-stairs-with-landings](steps/phase-13/01a-stairs-with-landings.md) | done | e36fe18 |
| [01b-stairs-in-the-examples](steps/phase-13/01b-stairs-in-the-examples.md) | done | 9aaadfa |
| [02-examples-by-the-rules](steps/phase-13/02-examples-by-the-rules.md) | done | 18bd8c2 |
| [03-ways-out](steps/phase-13/03-ways-out.md) | done | ffec9e6 |
| [04a-turned-grid](steps/phase-13/04a-turned-grid.md) | done | b0b9852 |
| [04b-wing-in-drawings](steps/phase-13/04b-wing-in-drawings.md) | done | 58e04f9 |
| [04c-wing-example](steps/phase-13/04c-wing-example.md) | pending | |
| [05-split-levels](steps/phase-13/05-split-levels.md) | pending | |
| [06-foundations](steps/phase-13/06-foundations.md) | pending | |
| [07-phase-end](steps/phase-13/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-13/04b-wing-in-drawings — done (58e04f9)
- What exists: axis and overall dimensions along the two outer sides of a turned grid (`dimensions` in crates/bimowl-draw/src/lib.rs), the rows of the building start outside its bubbles; `section s along Q from 11 to 13 look east` on turned axes (`Plane` was general already)
- `Grid::beside(axis, dir)` gives the axes that go together: use it instead of `grid.x` wherever an axis is named
- Next step will use: `grid x … turned 30 at D/3`, tests/fixtures/wing as a pattern, `bimowl forms rules`
- Run: `bimowl draw tests/fixtures/wing --section s -o section.svg`
- Decision: none
- Open: facade chains (openings) only on the straight sides; elevations look along the plan, not square to the wing

### phase-13/04a-turned-grid — done (b0b9852)
- What exists: `grid x P..R every 6000 turned 30 at D/3` (`Grid.turned`, `Turned {at, degrees, x, y}` with `place`, `local`, `turn` in crates/bimowl-core/src/model/grid.rs); `Grid::{part, beside, local, degrees}`; E0146 for axes that do not cross
- `Grid::resolve` turns anchors, so walls, slabs, beams, openings, regions, rooms, furniture, stairs, IFC and quantities follow; columns take the angle of their axes; a second IfcGrid, bubbles in the plan
- tests/fixtures/wing goes through every script of check; a column of it by hand (`a_wing_stands_at_its_angle`)
- Next step will use: `dimensions` in crates/bimowl-draw/src/lib.rs (reads `p.grid.x`, `p.grid.y`), `sections` in resolve/mod.rs
- Run: `bimowl draw tests/fixtures/wing --level L00 -o plan.svg`
- Decision: D-140
- Open: dimensions and sections along the wing, an example with pictures: 04b; reading a turned IfcGrid back gives plain coordinates

### phase-13/03-ways-out — done (ffec9e6)
- What exists: `bimowl_lint::ways(p, g)` (crates/bimowl-lint/src/ways.rs): from the farthest point of each room, 400 mm off the walls, straight ways round corners to the first step of a stair or outside; `bimowl ways [--rooms] [--json]`, `rule room way max 30000 [for office]`, W0548 for a stair no door leads to
- The raster is `paint` in access.rs; with `walk` stairs, holes and shafts are in the way instead of ways out
- Agrees with a hand calculation (16.04 m) within 150 mm; tower-30 36.0 m, basement of podium-tower 45.3 m, flats of residential-6 15.9 m; at worst 2.5 s for a model in release
- Next step will use: the grid statement (`grid x`), regions, wall tracks: nothing of this step
- Run: `bimowl ways examples/tower-30`
- Decision: D-139 (the pack gets no limit for ways)
- W0548 found the same gap in our own reference run of the task residential-sales: a door added there; its numbers in docs/EVALS.md follow
- Open: not measured from the door of a flat but from its farthest room; a lift without a door is not told

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
