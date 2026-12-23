# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-11/03b-routes
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-10-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10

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
| 11 | Building services (room for them, main runs) | in progress |
| 12 | Productization | planned |

## Phase 11

| Step | Status | Commit |
| --- | --- | --- |
| [01-shafts](steps/phase-11/01-shafts.md) | done | c399c32 |
| [02-wet-rooms-and-plant](steps/phase-11/02-wet-rooms-and-plant.md) | done | c4d1c6b |
| [03a-runs](steps/phase-11/03a-runs.md) | done | PENDINGHASH |
| [03b-routes](steps/phase-11/03b-routes.md) | pending | |
| [04-ceiling-void](steps/phase-11/04-ceiling-void.md) | pending | |
| [05-services-out](steps/phase-11/05-services-out.md) | pending | |
| [06-services-eval](steps/phase-11/06-services-eval.md) | pending | |
| [07-phase-12-plan](steps/phase-11/07-phase-12-plan.md) | pending | |

## Handoff notes (last 3)

### phase-11/03a-runs — done (PENDINGHASH)
- What exists: kinds `Duct`, `Pipe`, `Tray` as one `ElementData::Run` (`Run {kind, run_type, pieces, hang, gap}`), `Types.run`, statements `type duct|pipe|tray … medium`, `duct X along|from … under slab|under beams|above ceiling [gap]` (`run_ways` in resolve/elements.rs), bodies and heights in bimowl-geom `runs`, `qto` length and surface, W0532 (`loose_runs` in bimowl-services)
- Next step will use: `Run.pieces: Vec<WallPath>`, `runs::plans(lines, width)` (joins pieces end to end only; a branch needs its own rule), `bimowl_services::rooms` and `Shaft::outline`
- Run: `bimowl qto tests/golden/resolve/runs.bimowl`
- Decision: D-102 one element, one height, worked out from slab, beams or ceiling
- The cost workbook lists the measures, so its golden has one name more (`surface`)
- Open: runs are not in IFC (build says so), drawings or prices until 05, nor in clashes until 04; a bend sharper or wider than a right angle is not filled exactly

### phase-11/02-wet-rooms-and-plant — done (c4d1c6b)
- What exists: crate `bimowl-services` (`rooms(p, g) -> Vec<Room>`, `warnings`, `distance`, `shared`), `Project.services` (`needs`, `reach`, `dry`), `needs`, `rule room shaft max [for]`, `rule wet over not`, W0530/W0531, command and MCP tool `services [--json]`, brief `>= 2 % of gross` (`Req.of_gross`)
- Next step will use: `Room.links[].shaft` (index in `Project.shafts`, distance) as the start of a run
- Run: `bimowl services examples/residential-6`
- Decision: D-101 distance is the shortest one in plan, edge to edge
- residential-6: its 10 baths had no riser; two were added with panels to the corridor. They cost TRY 33,000, so the example's budget went from 7,000,000 to 7,050,000 (said in its brief)
- Open: flats 2, 4 and 5 of residential-6 have no rooms, so nothing judges them; "below" is the next level down only

### phase-11/01-shafts — done (c399c32)
- What exists: `shaft <name> within <region> levels B1..RF [for air, water]` (parser, `B::shafts` in resolve/elements.rs), `Project.shafts` (`Shaft {name, levels, boundary, media}`, `outline(p)`), W0528/W0529 (`shafts` in bimowl-lint), cross and name on plans, a line each in `stats`
- Next step will use: `Shaft.media` (empty = lift or stair well) and `Shaft.outline(p)` for the distance from a wet room to a drain shaft
- Run: `bimowl check examples/tower-30`; goldens lang/shaft, resolve/shaft, resolve/err-shaft
- Decision: D-100 a shaft makes ordinary slab openings
- Speed: `check` on 19,866 elements 3.4 s -> 2.6 s; `outward` and W0527 went through all elements for every wall, now by level (`Floors` in bimowl-geom)
- Quantities: tower-30 and podium-tower unchanged; residential-6 has 12.7 m2 more slab, its ground slab had a hole under the stair with nothing below
- Open: shafts are rectangles along the axes; `within` cannot follow a round or cut core

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
