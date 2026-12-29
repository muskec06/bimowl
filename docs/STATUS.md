# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-24/03-water-pipes.md
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-23-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23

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
| 20 | Fewer rounds, sheets for the site (say it once, see what one has drawn, plans with gardens, sheets for fitters, works to the end, guards of flights) | done |
| 21 | Fewer looks, a house one can heat (one answer, plans left over, landings and points, U-values and limits, the ground in the IFC) | done |
| 22 | Roofs, looks and warmth by room (what the runs met, looks from an IFC, water off the roof, dormers, heat by room) | done |
| 23 | What one sees (elevations that hide, plans and coats of attics, furniture from an IFC, pipes for heating) | done |
| 24 | Corners, names and water (corners under a roof, what the runs met, names on plans, water and waste pipes) | in progress |

## Phase 24

| Step | Status | Commit |
| --- | --- | --- |
| [01-corners-under-a-roof](steps/phase-24/01-corners-under-a-roof.md) | done | 226a25f |
| [02a-what-the-runs-met](steps/phase-24/02a-what-the-runs-met.md) | done | a5f633a |
| [02b-names-on-plans](steps/phase-24/02b-names-on-plans.md) | done | HASH242b |
| [03-water-pipes](steps/phase-24/03-water-pipes.md) | pending | |
| [04-waste-pipes](steps/phase-24/04-waste-pipes.md) | pending | |
| [05-services-to-the-end](steps/phase-24/05-services-to-the-end.md) | pending | |
| [06-phase-end](steps/phase-24/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-24/02b-names-on-plans — done (HASH242b)
- What exists: names of rooms on plans choose the cheapest place among all lines and those without the use or the part under a slope; rooms of a home by their own word (`master`); no "0 m2"; marks keep off the sizes (`labels::Field::sizes`); sizes of gables under a roof.
- Next step will use: `bimowl_points::points`, `bimowl_pipes::nets`, `parts`.
- Run: `cargo test -p bimowl-draw --test plan names_in`
- Open: a stair on its ground level has its name over a line of the steps; ends of walls show as lines in some elevations.

### phase-24/02a-what-the-runs-met — done (a5f633a)
- What exists: `furnish`: one toilet and basin in a wc of a home; the lowboard at most 5 m before the sofa, also on the wall beside; no table between them; nothing beside a doorway (`bimowl-layout` sets.rs, search.rs).
- Elevations draw the ground at `site ground at`. A house of one home: its stair counts as inside without `space stair` (`limits::sole`). `heat` names rooms without a slab (`Envelope.gaps`). `forms heating|stairs|dormer|…` lead to a topic. W0590: no layer of 50 mm over the pipes of a boiler.
- Next step will use: `annotate` in bimowl-draw/src/lib.rs, `labels::Field::take`, `say::title`.
- Run: `cargo test -p bimowl-cli --test snags`
- Open: beds under knee walls and why `furnish` leaves something out are not done; D90 of the prompt (800 clear) still misses the 900 of `rules tr`, whose message says so.

### phase-24/01-corners-under-a-roof — done (226a25f)
- What exists: geom joins.rs `spans(p, walls, over)` (`over`: height of a wall under a roof at a point), `height`, `through`; walls of unequal height join
- Next step will use: bimowl-layout sets.rs (`wc`, `table`, `beds`), search.rs `Room::new`; draw section.rs (ground); lint limits.rs; cli heat.rs
- Run: `cargo test -q -p bimowl-cli --test dormers`
- Decision: D-227
- Also mended: partitions lower than the wall they end on were counted half a wall too long (residential-6, office, courtyard)
- Open: plans give no sizes for windows in a gable `under roof`; seams between coplanar walls in elevations

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
