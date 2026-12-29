# Phase 23 history

## Steps

| Step | Status | Commit |
| --- | --- | --- |
| [01-elevations-that-hide](steps/phase-23/01-elevations-that-hide.md) | done | 13831ae |
| [02a-what-the-runs-met](steps/phase-23/02a-what-the-runs-met.md) | done | cf938e7 |
| [02b-plans-of-an-attic](steps/phase-23/02b-plans-of-an-attic.md) | done | 4f9ea5e |
| [02c-doors-stairs-windows](steps/phase-23/02c-doors-stairs-windows.md) | done | 5f2ea75 |
| [03-coats-under-a-slope](steps/phase-23/03-coats-under-a-slope.md) | done | be421d5 |
| [04-furniture-from-an-ifc](steps/phase-23/04-furniture-from-an-ifc.md) | done | 9f457c9 |
| [05a-pipes-for-heating](steps/phase-23/05a-pipes-for-heating.md) | done | f2ef8af |
| [05b-pipes-beyond-the-plan](steps/phase-23/05b-pipes-beyond-the-plan.md) | done | 87bd46b |
| [06-phase-end](steps/phase-23/06-phase-end.md) | done | 2220838 |

## Handoff notes

### phase-23/01-elevations-that-hide — done (13831ae)
- What exists: draw `hide.rs` (`Side`: a flat piece with its depth, `Sides::free(of, line, far)`: the parts of a line nothing hides), section.rs `Plane::sides` (pieces of upright, leaning and pitched bodies), `facade` draws polygons where all is seen and lines where not
- Next step will use: resolve/dormers.rs (`at`, `offset`), furnish.rs (`Under`), lint usable.rs and fit.rs, cli `furnish`
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/dormers --elevation south --png -o south.png`
- Decision: D-219
- Open: walls that lie in one face keep the line between them; through an open arcade nothing behind it is shown; sections still show whole outlines behind their cut

### phase-23/02a-what-the-runs-met — done (cf938e7)
- What exists: W0586 (lint fit.rs `sunk`), W0541 for pieces through a slope (usable.rs `slope`), `radiator under <dormer>.window` from the room below (resolve/furnish.rs, geom furniture.rs `under`), `Trial::heated` (radiators stay where they are while `furnish` tries), errors of `dormer … at B+1300` and `between` that name `offset`
- Next step will use: draw lib.rs (plan of walls), section.rs `Plane`, geom `Item::pitched`, `Roof::whole`, `Item::top`
- Run: `cargo test -p bimowl-cli --test dormers --test snags`
- Decision: a wc under 5 m2 is for one at a time, whatever `--for` says
- Open: doors towards stairs, furniture before deep windows, the level of a roof in FORMS are 02c; attic-new/opus-1 loses its place in replay (its `furnish --write` now writes fewer lines)

### phase-23/02b-plans-of-an-attic — done (4f9ea5e)
- What exists: draw lib.rs `knee` and `LOW` (walls under a roof lower than the cut are cut, whole where 500 high everywhere), geom `Face::strip`, `Item::over(q)`, layers of pitched walls (geom `Item::layers`, section.rs), room.rs head from the room itself and the window of a dormer, `Room.top` (`1200 to 3920 high`)
- Next step will use: usable.rs, falls.rs, lint tests; docs/steps/phase-23/02c
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/dormers --level L01 --png -o attic.png`
- Decision: the plan steps down for knee walls instead of drawing them from above; a room's area over 1.80 m has a line of its own
- Open: coplanar walls keep the line between them in elevations; ends of layered walls at a corner are not mitred

### phase-23/02c-doors-stairs-windows — done (5f2ea75)
- What exists: W0542 also for a leaf over the way down a stair (usable.rs `wells`), W0587 landing across a window (fit.rs `landings`), W0588 room mostly under 1.80 m, so also a roof on the floor of its rooms (limits.rs `low`), W0574 for a lowboard; `furnish` keeps lowboards off low windows and tables off the rug (layout search.rs `plain`)
- Next step will use: layers of pitched walls and `Face::strip`; docs/steps/phase-23/03
- Run: `cargo test -q -p bimowl-lint -p bimowl-layout`
- Decision: D-221; a piece before its radiator was already told (W0541)
- Open: W0587 does not look at curtain walls or at the flights themselves; the examples house, school, the tutorial and the language card had such faults and are mended

### phase-23/03-coats-under-a-slope — done (be421d5)
- What exists: geom lining.rs (`Geometry::lining(p, i)` → `Lining`: ceiling faces, wall `Sheet`s, `over`, `around`, `foot`), used by finishes.rs `coats`, layers.rs `ceilings`, qto, IFC, sections and room drawings; `Geometry.lids`: roofs of dormers
- Next step will use: bimowl-ifcin import.rs; docs/steps/phase-23/04
- Run: `cargo test -q -p bimowl-geom -p bimowl-qto`
- Decision: D-222; areas by hand in qto tests, the IFC kernel measures the same ceiling
- Also mended: a camera under a slope comes forward, no ceiling lamps under one, knee walls under a gable are cut in plans, no spikes in room views at a ridge; gallery/attic is new
- Open: sides of skylights and the ledge before a dormer's front are not counted; a flat ceiling under a slope is not possible

### phase-23/04-furniture-from-an-ifc — done (9f457c9)
- What exists: ifcin import.rs `piece`, `rain`, `part`; recover.rs `drains`, `Rooms`; solid.rs `round` (box of any body); core `PiecePlace::Free(Spot)`; geom furniture.rs `set` (places all pieces, ours and read ones), `under_slope`; piece shape `box`
- In the IFC: a piece stands by its own placement (middle of its back, front along Y) with `Bimowl_Piece` (shape, sizes) on its type; gutters and downpipes have an `Axis` line, and their side as description
- Next step will use: `type pipe`, bimowl-heat, `Rooms`; docs/steps/phase-23/05
- Run: `cargo test -q -p bimowl-ifcin --test import`
- Decision: D-223; villa 72 pieces and 3 drains written, read and written again are the same
- Also mended: a lamp in an attic hung in the air, its cord now goes up to the slope
- Open: sockets, lights and what rooms wear are not read back; maker and price of a product neither; a room under a slope is read as high as on the average

### phase-23/05a-pipes-for-heating — done (f2ef8af)
- What exists: crate bimowl-pipes (`nets(p, g) -> Vec<Net>`: levels with branches of `Leg {a, b, watts}`, risers, `metres(level)`, `lost`; way.rs lattice and cheapest way; `size`, `name`); piece shape `boiler`; draw pipes.rs; `bimowl heat --pipes [--json]`; W0589
- Next step will use: `Net`, `OnLevel`, ifc runs.rs `axis_context`, `systems`; docs/steps/phase-23/05b
- Run: `cargo run -q -p bimowl-cli -- heat examples/villa --pipes` and `draw examples/villa --level L00 --services`
- Decision: D-224; a residential building of 100 radiators is laid in 0.1 s
- Open: a place without a `space` lets no pipe through (told as W0589); only lines square to the axes; one boiler feeds a home, a second one nothing

### phase-23/05b-pipes-beyond-the-plan — done (87bd46b)
- What exists: bimowl-pipes parts.rs (`parts(p, g) -> Vec<Part>`, `bare` floors without a screed, `Branch::line`); ifc runs.rs `heating`, `serve`; qto rows after all elements; ifcin import.rs `joined` (homes from zones)
- Next step will use: scripts/eval-live.py; docs/steps/phase-23/06
- Run: `cargo run -q -p bimowl-cli -- qto examples/villa` (rows `pipe heating-…`)
- Decision: D-225; examples/villa has a screed upstairs now (`FL`), the rooms below are 60 lower
- Open: takeoff of `works` leaves the pipes out; not in GLB and pictures; what needs more than 63x4.5 is counted as that size and told as `over`

### phase-23/06-phase-end — done (2220838)
- What exists: runs `attic-new` opus-2, sonnet-2 and `warm-new` opus-4, sonnet-4, all over 25 calls with plans one can use; docs/steps/phase-24
- Next step will use: resolution of wall ends (`under roof` keeps the end on the axis, a plain wall goes on to the outer face); `Item::pitched`; evals/tasks/attic-new
- Run: `python3 scripts/eval.py attic-new`
- Decision: D-226
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md
