# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-13/05b-leaning-walls
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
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
| [04f-towers-with-enough-lifts](steps/phase-13/04f-towers-with-enough-lifts.md) | done | 0eb2e81 |
| [05a-split-levels](steps/phase-13/05a-split-levels.md) | done | 73af298 |
| [05b-leaning-walls](steps/phase-13/05b-leaning-walls.md) | pending | |
| [06-foundations](steps/phase-13/06-foundations.md) | pending | |
| [07-phase-end](steps/phase-13/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-13/05a-split-levels — done (73af298)
- What exists: `level E01 at 1500 use living part east` (`Level.part`), `project::next` (level over one of the same part, else of the main), `between` in resolve/elements.rs (ranges keep to a part), `stair … up half`
- Checks and drawings look at the half beside: wall ends (W0502), outer side of walls (`Floors::beside`), ways in (`paint`), stairs without a void (W0506), plans in grey (`half_beside`); IFC keeps the part in the storey's Description
- Example: tests/fixtures/split (house on a slope, no warning, no clash); form `bimowl forms split`
- Next step will use: `WallPath`, `Column.lean` as the model of a lean, `Item.pitched` for walls that are no prism
- Run: `bimowl draw tests/fixtures/split --level L00 -o l00.svg`
- Decision: D-144
- Open: ways out (`ways`) walk level by level and do not look at the part

### phase-13/04f-towers-with-enough-lifts — done (0eb2e81)
- What exists: `shaft … cars 3 P16 doors east stops L00, L21..L29 walls W20` (`Lift.passes`, walls in `shafts` of resolve/elements.rs); `Traffic::peak` takes the worst served floors
- tower-30: 20 lifts in three groups between the cores, 11.7 % in five minutes (was 2 %), 149 source lines; podium-tower: a second core, 17.9 %; round-tower: a longer core with two stairs and four lifts, 13.6 %
- Briefs: podium-tower asks for 6,900 m2 office, 95 places and 87 M (its second core takes room); both towers for two stairs on each storey
- Plans say the type of the first landing door of a shaft only
- Next step will use: `level`, `slab … within`, stairs with a landing; nothing of this step
- Run: `bimowl people examples/tower-30`
- Decision: D-143
- Open: a lobby at the ground floor for each group; the emergency lift; headroom under stairs

### phase-13/04e-people-and-stairs — done (05587a9)
- What exists: `people 10 m2 for office` / `people 30 for classroom` (`Project.people`), `bimowl people` (crates/bimowl-lint/src/people.rs `traffic`), `Project::{ground, storeys}`, `Climb::flight`
- Rules `from 4 storeys` and `without lift` (`When` in lang/ast.rs, chosen in `limits` of resolve/mod.rs), `for one|half` of lifts, `rule lift count|landing|interval|peak`, `rule stair flight|rise`
- Stairs take `riser 160` (steps no higher); `rules tr`: PAİY 34(1), (2), (4), (5), 31(2)a without lift, BYKHY 41(3), (6); residential-6 and school keep them
- Found by it: tower-30 lifts 2 % of its 4,400 people in five minutes, podium-tower 6 %, round-tower 7 %: 04f
- Next step will use: `Group` and `Traffic::peak`; people of a floor count for all lifts, a group has no floors of its own yet
- Run: `bimowl people examples/tower-30`
- Decision: D-142
- Open: headroom under stairs, people per width of stair, the emergency lift

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
