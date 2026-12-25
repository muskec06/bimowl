# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-13/04f-towers-with-enough-lifts
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-25-phase-13-interim-2.md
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
| [04d-lifts](steps/phase-13/04d-lifts.md) | done | 20669c3 |
| [04e-people-and-stairs](steps/phase-13/04e-people-and-stairs.md) | done | 05587a9 |
| [04f-towers-with-enough-lifts](steps/phase-13/04f-towers-with-enough-lifts.md) | pending | |
| [05-split-levels](steps/phase-13/05-split-levels.md) | pending | |
| [06-foundations](steps/phase-13/06-foundations.md) | pending | |
| [07-phase-end](steps/phase-13/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-13/04e-people-and-stairs — done (05587a9)
- What exists: `people 10 m2 for office` / `people 30 for classroom` (`Project.people`), `bimowl people` (crates/bimowl-lint/src/people.rs `traffic`), `Project::{ground, storeys}`, `Climb::flight`
- Rules `from 4 storeys` and `without lift` (`When` in lang/ast.rs, chosen in `limits` of resolve/mod.rs), `for one|half` of lifts, `rule lift count|landing|interval|peak`, `rule stair flight|rise`
- Stairs take `riser 160` (steps no higher); `rules tr`: PAİY 34(1), (2), (4), (5), 31(2)a without lift, BYKHY 41(3), (6); residential-6 and school keep them
- Found by it: tower-30 lifts 2 % of its 4,400 people in five minutes, podium-tower 6 %, round-tower 7 %: 04f
- Next step will use: `Group` and `Traffic::peak`; people of a floor count for all lifts, a group has no floors of its own yet
- Run: `bimowl people examples/tower-30`
- Decision: D-142
- Open: headroom under stairs, people per width of stair, the emergency lift

### phase-13/04d-lifts — done (20669c3)
- What exists: `type lift`, `shaft … cars 2 P13 doors east` (crates/bimowl-core/src/resolve/lifts.rs makes cars and landing doors), `Kind::Lift`, `Project::{shaft, stops}`, doors with `opens slide`
- Car in 3D, plan (layer A-LIFT), section, IFC (IfcTransportElement, read back as a car), takeoff and cost (sample price)
- W0549 fit and doors; `rule lift width|area|door … [for half]` in crates/bimowl-lint/src/lifts.rs, PAİY 34(2) in `rules tr`
- Examples: 1 to 4 cars in six of them; courtyard and school got lifts they did not have; tower-30 writes its cores once (141 lines)
- Next step will use: `Lift.persons`, `speed` of its type, `Project::stops`, crates/bimowl-lint/src/lifts.rs `cars`
- Run: `bimowl draw examples/tower-30 --level L05 -o plan.svg`
- Decision: D-141
- Open: number of lifts, free space before the doors, stair risers by storeys: 04e; the school's risers are 173, fine with a lift

### phase-13/04c-wing-example — done (b4da252)
- What exists: examples/school (3 storeys, wing `turned 30 at E/4`, triangular entrance hall with a round hole, `rules tr`, `rule room way max 45000`), in every list of checks, tests, README, gallery (shots over, entrance, hall)
- Found by it and fixed: `Project::plot` reaches round turned grids; W0528/W0529 take a shaft along its own sides (`shafts` in crates/bimowl-lint/src/lib.rs); names of turned shafts beside them in plans
- The IFC reader takes thin strips along an arc (a round rail came back a third as long; `uneven` in recover.rs)
- E0133 for runs from a shaft at an angle (`route_shaft` in resolve/routes.rs); `needs` works
- Next step will use: `level`, `slab … within`, stairs with a landing; nothing of this step
- Run: `bimowl ways examples/school`
- Decision: none; open: the name of shaft stair-e lies on a dimension line of the wing; ducts at an angle

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
