# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-11/04b-wall-openings
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-23-phase-11-interim.md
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
| [03a-runs](steps/phase-11/03a-runs.md) | done | 7628212 |
| [03b-routes](steps/phase-11/03b-routes.md) | done | dcc4d6f |
| [04a-ceiling-void](steps/phase-11/04a-ceiling-void.md) | done | PENDINGHASH |
| [04b-wall-openings](steps/phase-11/04b-wall-openings.md) | pending | |
| [05-services-out](steps/phase-11/05-services-out.md) | pending | |
| [06-services-eval](steps/phase-11/06-services-eval.md) | pending | |
| [07-phase-12-plan](steps/phase-11/07-phase-12-plan.md) | pending | |

## Handoff notes (last 3)

### phase-11/04a-ceiling-void — done (PENDINGHASH)
- What exists: runs in `clashes` (bimowl-lint), `check` reports those with a run in them (`clash_warning` in the CLI); bimowl-services `heights` (`clear(p, g) -> Vec<Clear {room, height, top}>`, W0533 to W0535), `rule room height min`, `Services.height(usage)`, `bearing_walls` in bimowl-structure, clear heights in `services [--json]`, runs cut and named in sections (layers M-DUCT, P-PIPE, E-TRAY)
- Next step will use: `Item.voids` of walls, `opened` in heights.rs (its test for a hole that takes a run), `runs::plans`
- Run: `bimowl services examples/office`
- Decision: D-104 beams do not count for the clear height; `check` itself tells about runs
- Open: runs do not cut the walls they pass until 04b; plans show no runs until 05; a round run is judged as the box around it

### phase-11/03b-routes — done (dcc4d6f)
- What exists: `duct|pipe|tray X from shaft S through A, B to R1, R2 …` (`Clause::FromShaft/Through/ToRooms`, `Body::Route`, resolve/routes.rs `places`, `route`, `lane`), `runs::plans` joins branches, E0133; examples/office has a riser, a corridor, supply, extract and a tray (6 lines, 3 of them types)
- Next step will use: `Geometry.items` of kind Duct/Pipe/Tray (bodies do not overlap within one run), `runs::datum`
- Run: `bimowl show examples/office 'L00/duct/*'`
- Decision: D-103 file order from the left as one walks from the shaft, no search
- The office's ceilings hang 600 below the slab, not 400: beams reach 220 below it and the ducts need the rest
- Open: a room of `through` must be a rectangle along the axes; a room beside several halls is served from the first named; branches cross other runs unless `gap` parts them, which nothing checks before 04; upper floor of the office has no runs

### phase-11/03a-runs — done (7628212)
- What exists: kinds `Duct`, `Pipe`, `Tray` as one `ElementData::Run` (`Run {kind, run_type, pieces, hang, gap}`), `Types.run`, statements `type duct|pipe|tray … medium`, `duct X along|from … under slab|under beams|above ceiling [gap]` (`run_ways` in resolve/elements.rs), bodies and heights in bimowl-geom `runs`, `qto` length and surface, W0532 (`loose_runs` in bimowl-services)
- Next step will use: `Run.pieces: Vec<WallPath>`, `runs::plans(lines, width)` (joins pieces end to end only; a branch needs its own rule), `bimowl_services::rooms` and `Shaft::outline`
- Run: `bimowl qto tests/golden/resolve/runs.bimowl`
- Decision: D-102 one element, one height, worked out from slab, beams or ceiling
- The cost workbook lists the measures, so its golden has one name more (`surface`)
- Open: runs are not in IFC (build says so), drawings or prices until 05, nor in clashes until 04; a bend sharper or wider than a right angle is not filled exactly

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
