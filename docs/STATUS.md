# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-20/05b-ifc-read-in
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-28-phase-20-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19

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
| 19 | Rooms, doors and gardens one can use (a way to every door, doors where one means them, steps of terraces, walls of a room, works all round, large models on the page) | done |
| 20 | Fewer rounds, sheets for the site (say it once, see what one has drawn, plans with gardens, sheets for fitters, works to the end, guards of flights) | in progress |

## Phase 20

| Step | Status | Commit |
| --- | --- | --- |
| [01-say-it-once](steps/phase-20/01-say-it-once.md) | done | 58fab61 |
| [02a-see-what-one-has-drawn](steps/phase-20/02a-see-what-one-has-drawn.md) | done | ec2f325 |
| [02b-a-sheet-in-words](steps/phase-20/02b-a-sheet-in-words.md) | done | 2d4c3b9 |
| [03-plans-with-gardens](steps/phase-20/03-plans-with-gardens.md) | done | 5f9f572 |
| [04a-sizes-for-fitters](steps/phase-20/04a-sizes-for-fitters.md) | done | 289adc2 |
| [04b-points-for-fitters](steps/phase-20/04b-points-for-fitters.md) | done | 9f3b321 |
| [05a-works-to-the-end](steps/phase-20/05a-works-to-the-end.md) | done | HASH2005A |
| [05b-ifc-read-in](steps/phase-20/05b-ifc-read-in.md) | pending | |
| [06-guards-and-quick-checks](steps/phase-20/06-guards-and-quick-checks.md) | pending | |
| [07-phase-end](steps/phase-20/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-20/05a-works-to-the-end — done (HASH2005A)
- What exists: changes/works.rs (`Altered`, `altered`, rooms as `Flat`), changes/lib.rs (`Note::Holes`, `Note::Balcony`, `layers`, `overlap`), cli/works.rs (`altered`, terrace rows, JSON), ifc/status.rs (terraces), tests/fixtures/stops
- Next step will use: ifcin/ground.rs `terraces` (its `Part`s have no bodies yet), ifcin/import.rs `swing`
- Run: `bimowl works tests/fixtures/stops`
- Decision: D-203 rooms are taken by their floor; a lift with other stops is altered and has no quantity
- Open: rooms are compared within one storey by name or by at least half of their floor

### phase-20/04b-points-for-fitters — done (9f3b321)
- What exists: crate bimowl-points (`points(p, g) -> Found {points}`, `warnings` W0575/W0576, `sums`; own.rs `asks` = what each piece brings), core `Points`/`PointItem` (`points` line), `Project::pieces_called`; draw/fitters.rs (signs, heights, legend), ifc/points.rs; `qto --by point`
- Next step will use: bimowl-changes `works::of`, geom `terraces`
- Run: `cargo run -q -p bimowl-cli -- draw examples/villa --room L01/villa.ensuite -o x.png`
- Decision: D-202; points in the IFC only of models with a `points` line; none in glass walls
- Open: drains in the floor and lights at the ceiling have no sizes from the walls; in a leaning wall the point is at the place of its foot

### phase-20/04a-sizes-for-fitters — done (289adc2)
- What exists: draw/room.rs: `sides` + `Side::round` (a round wall is one side; `local`/`place` go along it), `View::rows` (sizes round the plan: `Wall.deep`, `Wall.holes`), `View::parts`/`elevation` (a wall in parts), `packed` (first sheet with room), `around` (own doors only); lint fit.rs `sills` (W0574)
- Next step will use: `Wall.things` (what is at a wall, x and z from its left corner), `Side::place` (point in plan for x), `Block::push`, `Kind::Piece` with `PieceType::sanitary`
- Run: `cargo test -p bimowl-draw --test room`; `bimowl draw examples/villa --room villa.kitchen --png`
- Decision: D-201; villa's linen cupboard stood before the laundry window (found by W0574) and went to the west wall; haiku-1 of flat-interior fails the new check, 15 → 14 of 40 pass
- Open: columns that stand free of a round wall have no size along it; a door in a round wall is measured on the inner face (895 of 900)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
