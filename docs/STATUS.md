# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-27/05-phase-end.md
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-27-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26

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
| 27 | Pipes one need not look for (waste in sight, pipes that stand stay, radiators, crossings) | in progress |

## Phase 27

| Step | Status | Commit |
| --- | --- | --- |
| [01a-waste-nobody-has-to-look-for](steps/phase-27/01a-waste-nobody-has-to-look-for.md) | done | 03ed58b |
| [01b-small-things-the-runs-met](steps/phase-27/01b-small-things-the-runs-met.md) | done | 5fa0ebf |
| [02-pipes-that-stand-stay](steps/phase-27/02-pipes-that-stand-stay.md) | done | c52a216 |
| [03-radiators-of-the-right-size](steps/phase-27/03-radiators-of-the-right-size.md) | done | c52a216 |
| [04-pipes-that-cross](steps/phase-27/04-pipes-that-cross.md) | done | c52a216 |
| [05-phase-end](steps/phase-27/05-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-27/04-pipes-that-cross — done (c52a216)
- What exists: bimowl-pipes/src/crossing.rs (`cross`, `crossed`), `straight` (as works compare them); `parts`, 3D and IFC have the bends
- Seen: villa 42 places where level pipes ran through each other, none now; 7 pairs still touch where one comes up to a tap, told by `heat --pipes`
- Next step will use: scripts/eval-live.py, tasks `refit-pipes`, `attic-new`
- Run: `cargo test -p bimowl-pipes pipes_go_under`
- Decision: D-241
- Open: `clash` does not look at found pipes; bends are not in the metres

### phase-27/03-radiators-of-the-right-size — done (c52a216)
- What exists: bimowl-heat/src/sizes.rs (`fits`, `would`), `furniture::windows` in bimowl-geom; `heat --rooms` lists what would do; W0583 says it in its hint; `check` ends with a note over twice the need
- Seen: attic-new opus-4 has 16.8 kW for 5.8; living gets two of R06 (900 W) for 1371 W, checked by hand
- Next step will use: `bimowl_pipes::parts` (lines with height), `Floor` in way.rs
- Run: `cargo test -p bimowl-heat radiators`
- Open: cooler water is only named in a note, no `site` line says how warm it is

### phase-27/02-pipes-that-stand-stay — done (c52a216)
- What exists: bimowl-pipes/src/stood.rs (`before`, `here`, `risers`, `Net::thin`), `Floor::keep`, `Run` in way.rs, `Leg::size`, `Riser::size`, `Branch::apart`, `OnLevel::stood`; in the state after, parts are named `…-new` or stand
- Seen: the bathroom of `refit-pipes` opus-2 takes 38.5 m of new pipe and 12.1 m down, 53.5 and 22.7 before; the fall of waste counted as 2 % of new pipe in all works (`beyond`)
- Next step will use: `Heat.rooms` (`has`, `watts()`) in bimowl-heat, W0583, bimowl-layout `radiator`
- Run: `cargo test -p bimowl-changes --test works`
- Decision: D-240
- Open: two waste pipes side by side may still cross (27/04)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
