# Phase 11 history

### phase-11/01-shafts — done (c399c32)
- What exists: `shaft <name> within <region> levels B1..RF [for air, water]` (parser, `B::shafts` in resolve/elements.rs), `Project.shafts` (`Shaft {name, levels, boundary, media}`, `outline(p)`), W0528/W0529 (`shafts` in bimowl-lint), cross and name on plans, a line each in `stats`
- Next step will use: `Shaft.media` (empty = lift or stair well) and `Shaft.outline(p)` for the distance from a wet room to a drain shaft
- Run: `bimowl check examples/tower-30`; goldens lang/shaft, resolve/shaft, resolve/err-shaft
- Decision: D-100 a shaft makes ordinary slab openings
- Speed: `check` on 19,866 elements 3.4 s -> 2.6 s; `outward` and W0527 went through all elements for every wall, now by level (`Floors` in bimowl-geom)
- Quantities: tower-30 and podium-tower unchanged; residential-6 has 12.7 m2 more slab, its ground slab had a hole under the stair with nothing below
- Open: shafts are rectangles along the axes; `within` cannot follow a round or cut core

### phase-11/02-wet-rooms-and-plant — done (c4d1c6b)
- What exists: crate `bimowl-services` (`rooms(p, g) -> Vec<Room>`, `warnings`, `distance`, `shared`), `Project.services` (`needs`, `reach`, `dry`), `needs`, `rule room shaft max [for]`, `rule wet over not`, W0530/W0531, command and MCP tool `services [--json]`, brief `>= 2 % of gross` (`Req.of_gross`)
- Next step will use: `Room.links[].shaft` (index in `Project.shafts`, distance) as the start of a run
- Run: `bimowl services examples/residential-6`
- Decision: D-101 distance is the shortest one in plan, edge to edge
- residential-6: its 10 baths had no riser; two were added with panels to the corridor. They cost TRY 33,000, so the example's budget went from 7,000,000 to 7,050,000 (said in its brief)
- Open: flats 2, 4 and 5 of residential-6 have no rooms, so nothing judges them; "below" is the next level down only

### phase-11/03a-runs — done (7628212)
- What exists: kinds `Duct`, `Pipe`, `Tray` as one `ElementData::Run` (`Run {kind, run_type, pieces, hang, gap}`), `Types.run`, statements `type duct|pipe|tray … medium`, `duct X along|from … under slab|under beams|above ceiling [gap]` (`run_ways` in resolve/elements.rs), bodies and heights in bimowl-geom `runs`, `qto` length and surface, W0532 (`loose_runs` in bimowl-services)
- Next step will use: `Run.pieces: Vec<WallPath>`, `runs::plans(lines, width)` (joins pieces end to end only; a branch needs its own rule), `bimowl_services::rooms` and `Shaft::outline`
- Run: `bimowl qto tests/golden/resolve/runs.bimowl`
- Decision: D-102 one element, one height, worked out from slab, beams or ceiling
- The cost workbook lists the measures, so its golden has one name more (`surface`)
- Open: runs are not in IFC (build says so), drawings or prices until 05, nor in clashes until 04; a bend sharper or wider than a right angle is not filled exactly

### phase-11/03b-routes — done (dcc4d6f)
- What exists: `duct|pipe|tray X from shaft S through A, B to R1, R2 …` (`Clause::FromShaft/Through/ToRooms`, `Body::Route`, resolve/routes.rs `places`, `route`, `lane`), `runs::plans` joins branches, E0133; examples/office has a riser, a corridor, supply, extract and a tray (6 lines, 3 of them types)
- Next step will use: `Geometry.items` of kind Duct/Pipe/Tray (bodies do not overlap within one run), `runs::datum`
- Run: `bimowl show examples/office 'L00/duct/*'`
- Decision: D-103 file order from the left as one walks from the shaft, no search
- The office's ceilings hang 600 below the slab, not 400: beams reach 220 below it and the ducts need the rest
- Open: a room of `through` must be a rectangle along the axes; a room beside several halls is served from the first named; branches cross other runs unless `gap` parts them, which nothing checks before 04; upper floor of the office has no runs

### phase-11/04a-ceiling-void — done (fb43871)
- What exists: runs in `clashes` (bimowl-lint), `check` reports those with a run in them (`clash_warning` in the CLI); bimowl-services `heights` (`clear(p, g) -> Vec<Clear {room, height, top}>`, W0533 to W0535), `rule room height min`, `Services.height(usage)`, `bearing_walls` in bimowl-structure, clear heights in `services [--json]`, runs cut and named in sections (layers M-DUCT, P-PIPE, E-TRAY)
- Next step will use: `Item.voids` of walls, `opened` in heights.rs (its test for a hole that takes a run), `runs::plans`
- Run: `bimowl services examples/office`
- Decision: D-104 beams do not count for the clear height; `check` itself tells about runs
- Open: runs do not cut the walls they pass until 04b; plans show no runs until 05; a round run is judged as the box around it

### phase-11/04b-wall-openings — done (d648758)
- What exists: bimowl-geom `passes` (`Geometry.passes: Vec<Pass {wall, runs, bodies}>`, bodies also in `Item.voids` of the wall), `sleeve` of run types, `Run.shaft`, holes per wall type in `services [--json]` (`holes(p, g)`), W0535 from the passes, IFC `IfcOpeningElement` with ObjectType SLEEVE (cut by our import, no element there)
- Next step will use: `Geometry.passes`, `Run`, the empty `ElementData::Run` arm in bimowl-ifc elements.rs, the exemption in scripts/ifc-roundtrip.py
- Run: `bimowl services examples/office`
- Decision: D-105 holes are derived, size is the run plus the author's `sleeve`
- Open: no hole in glass walls, in walls `under roof`, or where a run ends inside a wall; the hole of a round pipe is square

### phase-11/05a-services-ifc — done (3bc401b)
- What exists: bimowl-ifc `runs` (segment with axis and body, `section` property set of the type, `systems`), quantities; bimowl-ifcin `run` (axis + section → `Run`, solids by `runs::plans`); fixture tests/fixtures/runs in every check script; prices for ducts, pipes, trays
- Next step will use: `runs::lines`, `Item.solids` of runs, `plan()` in bimowl-draw, layers M-DUCT, P-PIPE, E-TRAY, `Types.finish(word)`
- Run: `python3 scripts/ifc-validate.py tests/fixtures/runs`
- Decision: D-106 one segment per run, systems per medium and shaft; staged pictures ("mood") are in the phase 12 plan step
- Open: segments of foreign files stay W0602; no ports or fittings; not opened in Revit

### phase-11/05c-members-that-fit — done (64b4c49)
- What exists: bimowl-lint `fit` (W0536 to W0538), `Floors::open` in bimowl-geom (sees out past the walls) for the outside of walls over a terrace; savoye fixture on one slab, office outer wall 350 (wool 120) flush with its columns
- Next step will use: nothing new; 05b goes on with `plan()` in bimowl-draw
- Run: `bimowl check tests/fixtures/savoye`
- Decision: D-107 under 50 mm proud is a mistake, more is meant
- Open: cladding cannot pass in front of columns (thermal bridge in office); no rule for slender walls; no foundations; W0538 looks at straight beams and upright columns

### phase-11/05b-services-drawings — done (b2d2b1b)
- What exists: bimowl-draw `services(p, g, level)` and `has_runs`, layer A-BGND, `draw --level L --services` (also in `--all` and the MCP tool); bimowl-geom `Item.tubes` (`Tube` with a mitre), bimowl-glb `Solid.laid` (a prism on its side); medium words are built-in looks
- Next step will use: `services` command, `draw --services`, evals/tasks format, docs/AGENT-PROMPT.md (full: trim first)
- Run: `bimowl draw examples/office --level L00 --services`
- Decision: D-108 services on a sheet of their own, colour by medium
- Open: holes in walls are not marked on the sheet; round runs of an imported IFC show as boxes; bends of rectangular ducts are square corners; tees of round ducts are not cut to each other

### phase-11/06-services-eval — done (9d56af4)
- What exists: docs/FORMS.md and `bimowl forms <topic>` (services, site; also MCP); eval task office-services with a reference and 4 live runs; routes: a branch beside a column, shaft lanes per side (`leaves`, `Place::sides`); `check`/`clash` print a clash of a template once `(×N)` and name the `gap` that clears two runs; office with a plant room and runs on L01
- Next step will use: findings below; `python3 scripts/eval.py office-services --verbose`
- Run: `bimowl forms services`
- Decision: D-109 topics outside the card, D-110 branches beside columns
- Finding: agents can plan services: Haiku 2 of 2, Sonnet 1 of 2 (the other needed 28 calls, 25 allowed; its model is sound). Most calls went on runs that cross; the `gap` hint came after these runs and is not measured yet. No case for more depth (sizing, devices) so far
- Open: a room without a door is not reported (one passing run shut its plant room and stores); a `through` room that holds the shaft can lead a run along the shaft wall

### phase-11/07-phase-12-plan — done (fe6af2d)
- What exists: docs/steps/phase-12/01 to 08 (twelve steps), docs/reports/2026-12-23-phase-11-phase-end.md, README status up to date and office in its table
- Next step will use: `lints` in the CLI, bimowl-lint, `bimowl_core` rooms and doors; recorded runs in evals/runs to measure false alarms
- Run: `python3 scripts/progress.py`
- Decision: D-111 order of phase 12
- Open: ten library crates compile for wasm32-unknown-unknown unchanged (tried, not in CI)

## Phase 11 steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-shafts](../steps/phase-11/01-shafts.md) | done | c399c32 |
| [02-wet-rooms-and-plant](../steps/phase-11/02-wet-rooms-and-plant.md) | done | c4d1c6b |
| [03a-runs](../steps/phase-11/03a-runs.md) | done | 7628212 |
| [03b-routes](../steps/phase-11/03b-routes.md) | done | dcc4d6f |
| [04a-ceiling-void](../steps/phase-11/04a-ceiling-void.md) | done | fb43871 |
| [04b-wall-openings](../steps/phase-11/04b-wall-openings.md) | done | d648758 |
| [05a-services-ifc](../steps/phase-11/05a-services-ifc.md) | done | 3bc401b |
| [05c-members-that-fit](../steps/phase-11/05c-members-that-fit.md) | done | 64b4c49 |
| [05b-services-drawings](../steps/phase-11/05b-services-drawings.md) | done | b2d2b1b |
| [06-services-eval](../steps/phase-11/06-services-eval.md) | done | 9d56af4 |
| [07-phase-12-plan](../steps/phase-11/07-phase-12-plan.md) | done | fe6af2d |
