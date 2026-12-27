# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-19/01-a-way-to-every-door
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-27-phase-18-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18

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
| 17 | The plot and a set of drawings (unnoticed mistakes, what the plot allows, lists, one numbered set, ground that falls) | done |
| 18 | Buildings that change (doors that open, sheets in the model's language, what changed, standing buildings, 20,000 elements, walls that hold earth) | done |
| 19 | Rooms, doors and gardens one can use (a way to every door, doors where one means them, steps of terraces, walls of a room, works all round, large models on the page) | in progress |

## Phase 19

| Step | Status | Commit |
| --- | --- | --- |
| [01-a-way-to-every-door](steps/phase-19/01-a-way-to-every-door.md) | pending | |
| [02-doors-as-one-means-them](steps/phase-19/02-doors-as-one-means-them.md) | pending | |
| [03-the-way-down-to-the-garden](steps/phase-19/03-the-way-down-to-the-garden.md) | pending | |
| [04-walls-of-a-room](steps/phase-19/04-walls-of-a-room.md) | pending | |
| [05-works-all-round](steps/phase-19/05-works-all-round.md) | pending | |
| [06-large-models-on-the-page](steps/phase-19/06-large-models-on-the-page.md) | pending | |
| [07-phase-end](steps/phase-19/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-18/07-phase-end — done (9f461ef)
- What exists: agent tasks standing-new (work on a standing house) and slope-new (house with a terrace on ground that falls), evals/start/standing-house, four live runs, docs/reports/2026-12-27-phase-18-phase-end.md, docs/steps/phase-19/
- Found by looking at the plans: a path that ends at a wall, a stair hole without a guard, a door over the hole of a stair (our own first draft): no check says so → phase-19/01
- Next step will use: bimowl-lint access.rs (`paint`, `Project::earth_at`), usable.rs `Hole::strip`, usable/stairs.rs (`hole`), runs slope-new/*
- Run: BIMOWL=target/release/bimowl python3 scripts/eval.py slope-new standing-new
- Decision: D-187
- Open: the owner's trials and docs/RELEASE.md; live runs need target/release/bimowl in the checkout the runs are written to

### phase-18/06-walls-that-hold-earth — done (1215ab9)
- What exists: `Patch::{level, wall, guard}`, `Project::{beside, patch_top, earth_at}` in bimowl-core site.rs; bimowl-geom `terraces.rs` (`terraces(p) -> Vec<Terrace>`: walls, guard, cut, fill; bodies `terrace.1.south[.guard]`); layer L-WALL; W0569, W0570; fixture `slope` has a terrace and a level garden
- Next step will use: scripts/eval.py and the evals folder for the live runs; `works` and `changes` for the task on a standing building
- Run: cargo run -q -p bimowl-cli -- stats tests/fixtures/slope
- Decision: D-186
- Open: every side with a step gets a wall (no opening, no steps down to the garden, so no drive up to a street); the terraces are not in the price, the spreadsheet or IFC; ground beside a terrace on a neighbour's side of the plot is not looked at

### phase-18/05-twenty-thousand — done (308bf42)
- What exists: tests/fixtures/flats-40 (20,081 elements, 149 lines, no warnings); `Project::numbered_on(level)`; `labels::Field::near`; bimowl-homes keeps what the storey before had (`Last`); `rooms in flat-1, flat-2 …`, `door … between hall and bath of flat-1, flat-2`; `readme-numbers.py --times`
- Measured: before → now, seconds: check 8.3 → 2.3, IFC 4 to 7 → 1.1, draw --all 24 → 6.6 (before: beside other work); outputs of all examples and fixtures are byte-identical
- Next step will use: bimowl-geom `site.rs` (`outer`, `holes`, paving in `site`), `Patch` in bimowl-core `site.rs`, `check_patches` in resolve/mod.rs
- Run: python3 scripts/readme-numbers.py --times
- Decision: D-185
- Open: the 3D page was not tried with this model (its GLB is 2.7 MB); the resolver still goes through all drafts (0.2 to 0.4 s)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
