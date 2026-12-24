# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-13/05-split-levels
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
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
| [04c-wing-example](steps/phase-13/04c-wing-example.md) | done | b4da252 |
| [05-split-levels](steps/phase-13/05-split-levels.md) | pending | |
| [06-foundations](steps/phase-13/06-foundations.md) | pending | |
| [07-phase-end](steps/phase-13/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-13/04c-wing-example — done (b4da252)
- What exists: examples/school (3 storeys, wing `turned 30 at E/4`, triangular entrance hall with a round hole, `rules tr`, `rule room way max 45000`), in every list of checks, tests, README, gallery (shots over, entrance, hall)
- Found by it and fixed: `Project::plot` reaches round turned grids; W0528/W0529 take a shaft along its own sides (`shafts` in crates/bimowl-lint/src/lib.rs); names of turned shafts beside them in plans
- The IFC reader takes thin strips along an arc (a round rail came back a third as long; `uneven` in recover.rs)
- E0133 for runs from a shaft at an angle (`route_shaft` in resolve/routes.rs); `needs` works
- Next step will use: `level`, `slab … within`, stairs with a landing; nothing of this step
- Run: `bimowl ways examples/school`
- Decision: none; open: the name of shaft stair-e lies on a dimension line of the wing; ducts at an angle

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

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
