# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-28/06-phase-end.md
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-28-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27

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
| 26 | Works one can price (finishes by room, works that cost what they cost, pipes of works in 3D, beams, renders, rooms under a roof) | done |
| 27 | Pipes one need not look for (waste in sight, pipes that stand stay, radiators, crossings) | done |
| 28 | Power one can wire (circuits from a board, ways of cables, sheets, IFC and works) | in progress |

## Phase 28

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](steps/phase-28/01-what-the-runs-met.md) | done | 89e9cc5 |
| [02a-circuits](steps/phase-28/02a-circuits.md) | done | 89e9cc5 |
| [02b-how-much-a-circuit-takes](steps/phase-28/02b-how-much-a-circuit-takes.md) | done | b3d74ea |
| [02c-circuits-by-area](steps/phase-28/02c-circuits-by-area.md) | done | 4cbedc4 |
| [03-ways-of-cables](steps/phase-28/03-ways-of-cables.md) | done | be81cd0 |
| [04-sheets-for-the-electrician](steps/phase-28/04-sheets-for-the-electrician.md) | done | ed2d194 |
| [05-circuits-in-ifc-and-works](steps/phase-28/05-circuits-in-ifc-and-works.md) | done | 4ba3434 |
| [06-phase-end](steps/phase-28/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-28/05-circuits-in-ifc-and-works — done (4ba3434)
- What exists: IfcDistributionSystem for each board and IfcDistributionCircuit for each circuit (crates/bimowl-ifc/src/power.rs), `bimowl_changes::electric::{between, Electric, Fed}`, `works` with a part "for the electrician" and new cable in its takeoff, `Way.drops`
- Seen: villa has 14 circuits in one system; the bath of `refit-pipes` asks for 3 lights, 2 sockets, 2 switches and 21 m of cable once a board is written
- Next step will use: scripts/eval-live.py, tasks `house-power` (new) and `refit-pipes`
- Run: `cargo test -p bimowl-changes --test works electrician`
- Decision: D-247
- Open: cable that comes down is not counted; an import of ours does not read circuits back

### phase-28/04-sheets-for-the-electrician — done (ed2d194)
- What exists: `draw --level L --power` (kind 13, sheets 2xx) and `--boards` (kind 14, 9xx), crates/bimowl-draw/src/power.rs (`levels`, `draw`, `boards`, `told`), `For::{Building, Services, Power}`, layer E-LITE-SWCH, both in `--all` where a board is written
- Next step will use: `ways` and its `Way.on`, bimowl-ifc/src/points.rs, `bimowl_changes::works`
- Run: `cargo test -p bimowl-draw --test power`, `bimowl draw examples/villa --level L00 --power --tell`
- Decision: D-246
- Open: flats-40 takes 13 s for one sheet in a debug build

### phase-28/03-ways-of-cables — done (be81cd0)
- What exists: `bimowl_pipes::{Cables, Wired}` (the lattice of the pipes for cables), `bimowl_power::ways` (`Way.{length, far, on, lost}`, `On.{level, branches, length}`), `Kind::Cable` in `qto`, `cost` and `changes`, metres in `bimowl circuits`
- Next step will use: `ways(p, g, &found)[board][circuit].on[..].branches`, `Board.name()`, `draw::risers` for a diagram, `Point.at`
- Run: `cargo test -p bimowl-power`, `bimowl circuits examples/villa`
- Decision: D-245
- Open: cables have no body in the GLB; with `works` the takeoff leaves them out till 05; sample.prices has no price for them

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
