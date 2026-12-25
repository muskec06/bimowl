# Phase 13 history

### phase-13/01a-stairs-with-landings — done (e36fe18)
- What exists: `stair [width 1200] within <region> from south turn right [tread 280] as st`: two flights and a landing (`turning` in crates/bimowl-core/src/resolve/elements.rs, E0145), `Stair.back` (`Back {beside, landing}`), `Project::climb` (risers, riser, tread, walking line)
- Solids (`turning` in crates/bimowl-geom/src/lib.rs), plan with arrow, IFC HALF_TURN_STAIR and back, quantities, W0506, W0547 with `rule stair landing min`
- courtyard and round-tower have such stairs; the shaft is the hole of the stair only, the rest of the well is floor
- Next step will use: `region flight of stair-well north 5650 inset 300x200`, `shaft stair-well within flight …`
- Run: `bimowl draw examples/round-tower --level L05 -o plan.svg`
- Decision: D-138
- Open: in a tall ground storey the length of the region follows the longest flight, so landings above are deep (2.9 m); no handrail between the flights

### phase-13/01b-stairs-in-the-examples — done (9aaadfa)
- What exists: tower-30, podium-tower, office and house have stairs that turn; the cores of the towers have a stair well with a floor before the steps, a lobby and lift doors that open from it
- docs/TUTORIAL.md and the card in docs/AGENT-PROMPT.md show `region` + `stair within` + `void within`
- Goldens and hand calculations follow (the hole in the house is 3.24 x 2.00 m now)
- Next step will use: examples/residential-6/floors/typical.bimowl (core in bay C-D), docs/RULES.md (its answers are written by a test)
- Run: `bimowl draw examples/tower-30 --level L05 -o plan.svg`
- Decision: none
- Open: residential-6 keeps its straight stair until 02; the start models of old eval tasks stay as recorded

### phase-13/02-examples-by-the-rules — done (18bd8c2)
- What exists: examples/residential-6 has `rules tr` in the model and nothing against it: flats 6.0 m deep, doors D100, a hall with stair and lift, slab 250, columns 450; `bimowl forms rules`; docs/RULES.md judges the house instead
- The building is 1.8 m deeper; the hand calculation of a corner column in bimowl-structure follows (9.0 m2)
- Next step will use: the raster in crates/bimowl-lint/src/access.rs (`regions`, OUT cells are stairs, ramps, outside)
- Run: `bimowl check examples/residential-6 && bimowl forms rules`
- Decision: none
- Found: a stair or lift without a door on a level is not told (the ground floor of this example had none for a while): in 03
- Open: the lift shaft has a closed space behind it; flats 2, 4 and 5 have no rooms yet

### phase-13/03-ways-out — done (ffec9e6)
- What exists: `bimowl_lint::ways(p, g)` (crates/bimowl-lint/src/ways.rs): from the farthest point of each room, 400 mm off the walls, straight ways round corners to the first step of a stair or outside; `bimowl ways [--rooms] [--json]`, `rule room way max 30000 [for office]`, W0548 for a stair no door leads to
- The raster is `paint` in access.rs; with `walk` stairs, holes and shafts are in the way instead of ways out
- Agrees with a hand calculation (16.04 m) within 150 mm; tower-30 36.0 m, basement of podium-tower 45.3 m, flats of residential-6 15.9 m; at worst 2.5 s for a model in release
- Next step will use: the grid statement (`grid x`), regions, wall tracks: nothing of this step
- Run: `bimowl ways examples/tower-30`
- Decision: D-139 (the pack gets no limit for ways)
- W0548 found the same gap in our own reference run of the task residential-sales: a door added there; its numbers in docs/EVALS.md follow
- Open: not measured from the door of a flat but from its farthest room; a lift without a door is not told

### phase-13/04a-turned-grid — done (b0b9852)
- What exists: `grid x P..R every 6000 turned 30 at D/3` (`Grid.turned`, `Turned {at, degrees, x, y}` with `place`, `local`, `turn` in crates/bimowl-core/src/model/grid.rs); `Grid::{part, beside, local, degrees}`; E0146 for axes that do not cross
- `Grid::resolve` turns anchors, so walls, slabs, beams, openings, regions, rooms, furniture, stairs, IFC and quantities follow; columns take the angle of their axes; a second IfcGrid, bubbles in the plan
- tests/fixtures/wing goes through every script of check; a column of it by hand (`a_wing_stands_at_its_angle`)
- Next step will use: `dimensions` in crates/bimowl-draw/src/lib.rs (reads `p.grid.x`, `p.grid.y`), `sections` in resolve/mod.rs
- Run: `bimowl draw tests/fixtures/wing --level L00 -o plan.svg`
- Decision: D-140
- Open: dimensions and sections along the wing, an example with pictures: 04b; reading a turned IfcGrid back gives plain coordinates

### phase-13/04b-wing-in-drawings — done (58e04f9)
- What exists: axis and overall dimensions along the two outer sides of a turned grid (`dimensions` in crates/bimowl-draw/src/lib.rs), the rows of the building start outside its bubbles; `section s along Q from 11 to 13 look east` on turned axes (`Plane` was general already)
- `Grid::beside(axis, dir)` gives the axes that go together: use it instead of `grid.x` wherever an axis is named
- Next step will use: `grid x … turned 30 at D/3`, tests/fixtures/wing as a pattern, `bimowl forms rules`
- Run: `bimowl draw tests/fixtures/wing --section s -o section.svg`
- Decision: none
- Open: facade chains (openings) only on the straight sides; elevations look along the plan, not square to the wing

### phase-13/04c-wing-example — done (b4da252)
- What exists: examples/school (3 storeys, wing `turned 30 at E/4`, triangular entrance hall with a round hole, `rules tr`, `rule room way max 45000`), in every list of checks, tests, README, gallery (shots over, entrance, hall)
- Found by it and fixed: `Project::plot` reaches round turned grids; W0528/W0529 take a shaft along its own sides (`shafts` in crates/bimowl-lint/src/lib.rs); names of turned shafts beside them in plans
- The IFC reader takes thin strips along an arc (a round rail came back a third as long; `uneven` in recover.rs)
- E0133 for runs from a shaft at an angle (`route_shaft` in resolve/routes.rs); `needs` works
- Next step will use: `level`, `slab … within`, stairs with a landing; nothing of this step
- Run: `bimowl ways examples/school`
- Decision: none; open: the name of shaft stair-e lies on a dimension line of the wing; ducts at an angle

### phase-13/04d-lifts — done (20669c3)
- What exists: `type lift`, `shaft … cars 2 P13 doors east` (crates/bimowl-core/src/resolve/lifts.rs makes cars and landing doors), `Kind::Lift`, `Project::{shaft, stops}`, doors with `opens slide`
- Car in 3D, plan (layer A-LIFT), section, IFC (IfcTransportElement, read back as a car), takeoff and cost (sample price)
- W0549 fit and doors; `rule lift width|area|door … [for half]` in crates/bimowl-lint/src/lifts.rs, PAİY 34(2) in `rules tr`
- Examples: 1 to 4 cars in six of them; courtyard and school got lifts they did not have; tower-30 writes its cores once (141 lines)
- Next step will use: `Lift.persons`, `speed` of its type, `Project::stops`, crates/bimowl-lint/src/lifts.rs `cars`
- Run: `bimowl draw examples/tower-30 --level L05 -o plan.svg`
- Decision: D-141
- Open: number of lifts, free space before the doors, stair risers by storeys: 04e; the school's risers are 173, fine with a lift

### phase-13/04e-people-and-stairs — done (05587a9)
- What exists: `people 10 m2 for office` / `people 30 for classroom` (`Project.people`), `bimowl people` (crates/bimowl-lint/src/people.rs `traffic`), `Project::{ground, storeys}`, `Climb::flight`
- Rules `from 4 storeys` and `without lift` (`When` in lang/ast.rs, chosen in `limits` of resolve/mod.rs), `for one|half` of lifts, `rule lift count|landing|interval|peak`, `rule stair flight|rise`
- Stairs take `riser 160` (steps no higher); `rules tr`: PAİY 34(1), (2), (4), (5), 31(2)a without lift, BYKHY 41(3), (6); residential-6 and school keep them
- Found by it: tower-30 lifts 2 % of its 4,400 people in five minutes, podium-tower 6 %, round-tower 7 %: 04f
- Next step will use: `Group` and `Traffic::peak`; people of a floor count for all lifts, a group has no floors of its own yet
- Run: `bimowl people examples/tower-30`
- Decision: D-142
- Open: headroom under stairs, people per width of stair, the emergency lift

### phase-13/04f-towers-with-enough-lifts — done (0eb2e81)
- What exists: `shaft … cars 3 P16 doors east stops L00, L21..L29 walls W20` (`Lift.passes`, walls in `shafts` of resolve/elements.rs); `Traffic::peak` takes the worst served floors
- tower-30: 20 lifts in three groups between the cores, 11.7 % in five minutes (was 2 %), 149 source lines; podium-tower: a second core, 17.9 %; round-tower: a longer core with two stairs and four lifts, 13.6 %
- Briefs: podium-tower asks for 6,900 m2 office, 95 places and 87 M (its second core takes room); both towers for two stairs on each storey
- Plans say the type of the first landing door of a shaft only
- Next step will use: `level`, `slab … within`, stairs with a landing; nothing of this step
- Run: `bimowl people examples/tower-30`
- Decision: D-143
- Open: a lobby at the ground floor for each group; the emergency lift; headroom under stairs

### phase-13/05a-split-levels — done (73af298)
- What exists: `level E01 at 1500 use living part east` (`Level.part`), `project::next` (level over one of the same part, else of the main), `between` in resolve/elements.rs (ranges keep to a part), `stair … up half`
- Checks and drawings look at the half beside: wall ends (W0502), outer side of walls (`Floors::beside`), ways in (`paint`), stairs without a void (W0506), plans in grey (`half_beside`); IFC keeps the part in the storey's Description
- Example: tests/fixtures/split (house on a slope, no warning, no clash); form `bimowl forms split`
- Next step will use: `WallPath`, `Column.lean` as the model of a lean, `Item.pitched` for walls that are no prism
- Run: `bimowl draw tests/fixtures/split --level L00 -o l00.svg`
- Decision: D-144
- Open: ways out (`ways`) walk level by level and do not look at the part

### phase-13/05b-leaning-walls — done (2b4358a)
- What exists: `wall … lean 500 south|out|in` (`Wall.lean`, right of its line; `leaning`, `leans` in resolve/elements.rs), body in crates/bimowl-geom/src/leans.rs (`Rake.head`: foot and head outline, corners of a loop meet)
- IFC as IfcPolygonalFaceSet, read back with its lean (`leaning` in ifcin/recover.rs); plan cut over the foot line; sections; GLB (`Solid.head`)
- tests/fixtures/leaning; tests/fixtures/guggenheim: gunite bands lean out before the strips of glass
- Next step will use: `structure --loads` (`crates/bimowl-structure/src/loads.rs`), `site ground`
- Run: `bimowl draw tests/fixtures/leaning --section S1 -o s1.svg`
- Decision: D-145
- Open: openings and curtain walls that lean; structure takes a leaning wall as an upright one at its head

### phase-13/06-foundations — done (8c277ad)
- What exists: `footing P18 under column *`, `footing S9 under wall …`, `footing R12 within … margin 1500` (`Footing`, `Base` in model/element.rs; resolve/footings.rs), solids in crates/bimowl-geom/src/footings.rs (under the slab of the level, strips meet at corners and stop at pads)
- `structure`: pressure on the soil (`pressed`, `bare` in crates/bimowl-structure/src/soil.rs), `rule footing pressure max 200` (no default), W0550, W0551; `draw --level L00 --foundations`; IfcFooting, a raft as IfcSlab BASESLAB; `bimowl forms foundations`
- tower-30 has a raft 59.7 x 39.0 x 2.0 m: 4,656.6 m3; by hand (1,028,204 + 4,656.6 x 24.525) kN / 2,328.3 m2 = 491 kN/m2, as printed
- Next step will use: scripts/eval.py and evals/ (new tasks), docs/reports/TEMPLATE.md
- Run: `bimowl draw examples/tower-30 --level B01 --foundations -o raft.svg`
- Decision: D-146
- Open: piles, footings at another depth, the floor on the ground in the pressure of a raft; only tower-30 has foundations

### phase-13/07-phase-end — done (4aaba29)
- What exists: evals/tasks/{core-stair,wing-new} with reference runs and live runs (Sonnet 2 of 2, Haiku 0 of 2: 41 and 31 calls); `bimowl forms wing`; docs/reports/2026-12-25-phase-13-phase-end.md
- scripts/wasm-check.mjs runs its models side by side (6 min → 2 min)
- Live runs need `cargo build --release` first: scripts/eval-live.py takes target/release/bimowl
- Next step will use: evals/runs/*/*.jsonl, scripts/eval-live.py, `check`, `test --final` in crates/bimowl-cli/src/main.rs
- Run: `python3 scripts/eval.py`
- Decision: D-147 (order of phase 14; the owner may change it)
- Open: docs/RELEASE.md (owner); AutoCAD and Revit trials (owner)

## Phase 13

| Step | Status | Commit |
| --- | --- | --- |
| [01a-stairs-with-landings](../steps/phase-13/01a-stairs-with-landings.md) | done | e36fe18 |
| [01b-stairs-in-the-examples](../steps/phase-13/01b-stairs-in-the-examples.md) | done | 9aaadfa |
| [02-examples-by-the-rules](../steps/phase-13/02-examples-by-the-rules.md) | done | 18bd8c2 |
| [03-ways-out](../steps/phase-13/03-ways-out.md) | done | ffec9e6 |
| [04a-turned-grid](../steps/phase-13/04a-turned-grid.md) | done | b0b9852 |
| [04b-wing-in-drawings](../steps/phase-13/04b-wing-in-drawings.md) | done | 58e04f9 |
| [04c-wing-example](../steps/phase-13/04c-wing-example.md) | done | b4da252 |
| [04d-lifts](../steps/phase-13/04d-lifts.md) | done | 20669c3 |
| [04e-people-and-stairs](../steps/phase-13/04e-people-and-stairs.md) | done | 05587a9 |
| [04f-towers-with-enough-lifts](../steps/phase-13/04f-towers-with-enough-lifts.md) | done | 0eb2e81 |
| [05a-split-levels](../steps/phase-13/05a-split-levels.md) | done | 73af298 |
| [05b-leaning-walls](../steps/phase-13/05b-leaning-walls.md) | done | 2b4358a |
| [06-foundations](../steps/phase-13/06-foundations.md) | done | 8c277ad |
| [07-phase-end](../steps/phase-13/07-phase-end.md) | done | 4aaba29 |

## Open lines looked at again (phase-14/06)
- Done: headroom over stairs (W0554), a corridor behind a room (W0553), persons a metre of stair (`people`), foundations in every
  example (14/02).
- Held already, now tried: `structure` with a leaning wall reads its foot below and its head above; `ways` over half storeys counts
  the flight to the other half as a stair, as from any floor; a door or window in a leaning wall and a leaning curtain wall are errors (E0110).
- The word of the shape in the name of a type is a rule of two agent tasks, not of the language: the shape stands in the statement.
- A lobby for each group of lifts: a design choice; `rule lift landing` measures the free floor before the doors.
- The way of a flat from its door: `ways` measures from the farthest room, the longer and safer figure; no rule needs the other.
- Left for a step of its own: footings at two depths (cellar, stepped slope) and punching of flat slabs; a turned IfcGrid read back
  gives plain coordinates; a raft counts nothing for the floor on it.
