# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-26/01a-finishes-where-one-means-them.md
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-25-phase-end.md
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
| [01a-finishes-where-one-means-them](steps/phase-26/01a-finishes-where-one-means-them.md) | pending | |
| [01b-works-that-cost-what-they-cost](steps/phase-26/01b-works-that-cost-what-they-cost.md) | pending | |
| [01c-small-things-the-runs-met](steps/phase-26/01c-small-things-the-runs-met.md) | pending | |
| [02-pipes-of-works-in-3d](steps/phase-26/02-pipes-of-works-in-3d.md) | pending | |
| [03-pipes-and-beams](steps/phase-26/03-pipes-and-beams.md) | pending | |
| [04-pipes-in-renders](steps/phase-26/04-pipes-in-renders.md) | pending | |
| [05-rooms-under-a-roof](steps/phase-26/05-rooms-under-a-roof.md) | pending | |
| [06-phase-end](steps/phase-26/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-25/06-phase-end — done (2720d20)
- What exists: runs `house-pipes` opus-2, sonnet-2 (clean after 34 and 48 calls) and `refit-pipes` opus-1, sonnet-1 (33 and 48); the task `refit-pipes`; docs/steps/phase-26.
- Next step will use: `types.finishes` (bimowl-core), `finish` in resolve, `bimowl_geom::layers::hang`, `Slabs::headroom`, W0592 in bimowl-pipes, W0534 in bimowl-lint.
- Run: `python3 scripts/eval.py refit-pipes`
- Decision: D-233
- Open: trials of the owner (AutoCAD 2024, Revit, a phone), docs/RELEASE.md; 25/04b goes on as 26/04

### phase-25/05b-pipes-of-works — done (6c3c0fb)
- What exists: `bimowl_changes::works::pipes` (`Piped`: straight pieces with their `Fate`), `View::WorksPipes`, `draw --level L00 --works --services`, sheets `…-works-services` in `--all`; layer `P-PIPE-EXST` on drawings of works only.
- viewer-check read `&pipes=1` of a gallery link as part of the name: it reads the address properly now.
- Next step will use: scripts/eval-live.py prepare/finish; live runs by the same models as in 24/06.
- Run: `cargo test -p bimowl-draw --test works`
- Open: pipes of works are not in 3D nor on the page; 04b (pipes in renders) needs a session with Blender.

### phase-25/05a-finishes-from-ifc — done (6c3c0fb)
- What exists: bimowl-ifcin worn.rs (`rooms`: `IfcCovering` of spaces to `types.finishes`), `bimowl_geom::layers::hang`; W0602 for rooms that differ from most of their use and coverings without a material.
- Next step will use: `bimowl_changes::works` (bodies, fates), `bimowl_pipes::parts` before and after, `draw --works`.
- Run: `cargo test -p bimowl-ifcin --test import wear`
- Open: finishes under a slope come back without their drop unless a light tells it; 04b needs Blender.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
