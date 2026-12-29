# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-28/04-sheets-for-the-electrician.md
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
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
| [03-ways-of-cables](steps/phase-28/03-ways-of-cables.md) | done | HASH39 |
| [04-sheets-for-the-electrician](steps/phase-28/04-sheets-for-the-electrician.md) | pending | |
| [05-circuits-in-ifc-and-works](steps/phase-28/05-circuits-in-ifc-and-works.md) | pending | |
| [06-phase-end](steps/phase-28/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-28/03-ways-of-cables — done (HASH39)
- What exists: `bimowl_pipes::{Cables, Wired}` (the lattice of the pipes for cables), `bimowl_power::ways` (`Way.{length, far, on, lost}`, `On.{level, branches, length}`), `Kind::Cable` in `qto`, `cost` and `changes`, metres in `bimowl circuits`
- Next step will use: `ways(p, g, &found)[board][circuit].on[..].branches`, `Board.name()`, `draw::risers` for a diagram, `Point.at`
- Run: `cargo test -p bimowl-power`, `bimowl circuits examples/villa`
- Decision: D-245
- Open: with `works` the takeoff leaves cables out till 05; sample.prices has no price for them

### phase-28/02c-circuits-by-area — done (4cbedc4)
- What exists: `rule circuit lights min 2`, `rule circuit count min 4 [from 50 m2]` (`StmtKind::Circuits`, `Services::circuits`), `divide` and `warnings` (W0596) in bimowl-power, `Board.{home, area, count}`; pack `rules de`; `furnish <hall> --with fuseboard`
- Next step will use: `Found.points`, `Circuit.{rooms, points}` in the order they are walked, `Board.at`; ways as in bimowl-pipes/src/way.rs
- Run: `cargo test -p bimowl-power`, `bimowl circuits tests/fixtures/flats-40`
- Decision: D-244
- Open: DIN 18015-2 known from a table of Hager only; socket counts of EİTY 52(c)viii are not checked where `points` takes one away

### phase-28/02b-how-much-a-circuit-takes — done (b3d74ea)
- What exists: `rule circuit lights|sockets max N [for <use>]` (`StmtKind::Circuit`, `Services::{lights, sockets}`), `fill` in bimowl-power takes a limit for each room
- Next step will use: `Board.circuits`, `When` of `rule … from N storeys` as the pattern for `from 50 m2`, assets/rules
- Run: `cargo test -p bimowl-power`
- Decision: article 52 is read now (mevzuat.gov.tr, whole): 9 lights and 7 sockets are its numbers, `rules tr` has them
- Open: it asks for two circuits of lights in a home; we make one where one is enough (02c)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
