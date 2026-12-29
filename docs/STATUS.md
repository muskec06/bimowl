# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-26/06-phase-end.md
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-26-interim-2.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25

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
| 24 | Corners, names and water (corners under a roof, what the runs met, names on plans, water and waste pipes) | done |
| 25 | Pipes one can see (what the runs met, riser diagrams, stacks and vents, pipes in pictures, finishes from an IFC) | done |
| 26 | Works one can price (finishes by room, works that cost what they cost, pipes of works in 3D, beams, renders, rooms under a roof) | in progress |

## Phase 26

| Step | Status | Commit |
| --- | --- | --- |
| [01a-finishes-where-one-means-them](steps/phase-26/01a-finishes-where-one-means-them.md) | done | 628fc4d |
| [01b-works-that-cost-what-they-cost](steps/phase-26/01b-works-that-cost-what-they-cost.md) | done | 628fc4d |
| [01c-small-things-the-runs-met](steps/phase-26/01c-small-things-the-runs-met.md) | done | 628fc4d |
| [02-pipes-of-works-in-3d](steps/phase-26/02-pipes-of-works-in-3d.md) | done | d6f0ed7 |
| [03a-pipes-and-beams](steps/phase-26/03a-pipes-and-beams.md) | done | d6f0ed7 |
| [03b-stacks-that-move-aside](steps/phase-26/03b-stacks-that-move-aside.md) | done | 3f09d2c |
| [04-pipes-in-renders](steps/phase-26/04-pipes-in-renders.md) | done | HASH29 |
| [05-rooms-under-a-roof](steps/phase-26/05-rooms-under-a-roof.md) | done | HASH29 |
| [06-phase-end](steps/phase-26/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-26/05-rooms-under-a-roof — done (HASH29)
- What exists: W0595 (`heights` in usable.rs, `Trial::low`): beds, wardrobes, basins, seats under a slope; `furnish` says why a piece was left out (`Room::why`: slope, walls, or `it fits without desk`)
- Next step will use: the runs of `attic-new` replay as before (1 of 7)
- Run: `cargo test -p bimowl-lint -p bimowl-layout slope`
- Decision: D-238
- Open: the `sill` of a window type in a dormer stays unused, on purpose; tables and desks count by their chairs

### phase-26/04-pipes-in-renders — done (HASH29)
- What exists: `render --shot garden --services` (`bimowl_render::pipes`, pipes.py): the building seen through, pipes and radiators in the colours of the plans; shot `garden-pipes` of the villa in gallery.json
- Next step will use: scripts/gallery.py `asked(shot)`: `<shot>-pipes` asks for it
- Run: `bimowl render examples/villa --shot garden --services --draft` (Blender by scripts/setup-blender.sh works in the container too)
- Decision: D-237
- Open: only from outside; works on a building that stands have no such picture; 74 s for one on 4 cores

### phase-26/03b-stacks-that-move-aside — done (3f09d2c)
- What exists: `stack::aside`, `waste::feet`, `Net.onto` in `bimowl-pipes`: homes over a garage need `shaft soil … levels L01..RF for drain` and `shaft pit … levels B1..L01 for drain`; `heat --pipes` and riser diagrams say `soil > pit`
- Next step will use: `bimowl_pipes::parts` as it is; the pipe between two stacks is one of `pit`
- Run: `cargo test -p bimowl-pipes a_stack_moves_aside`
- Decision: D-236
- Open: a second vent at the bend is not there; both stacks have a vent of their own over the roof even where the lower one could join

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
