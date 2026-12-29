# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-29/04-sheets-ifc-and-works.md
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-28-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28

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
| 28 | Power one can wire (circuits from a board, ways of cables, sheets, IFC and works) | done |
| 29 | Air one can breathe (rooms without air, ways of extract, sheets, IFC and works) | in progress |

## Phase 29

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-the-runs-met](steps/phase-29/01-what-the-runs-met.md) | done | 17a1d05 |
| [02-air-of-rooms](steps/phase-29/02-air-of-rooms.md) | done | 1826cd3 |
| [03-ways-of-extract](steps/phase-29/03-ways-of-extract.md) | done | HASH45 |
| [04-sheets-ifc-and-works](steps/phase-29/04-sheets-ifc-and-works.md) | pending | |
| [05-phase-end](steps/phase-29/05-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-29/03-ways-of-extract — done (HASH45)
- What exists: `bimowl_air::{ways, passed, untold}` (`Floor.legs` with flows, `Stack.up`, `Ways::{size, metres}`), W0599, `Cables::ducts` in bimowl-pipes/src/way.rs, `cover_at` (roof over a place), ways in `bimowl air [--json]`
- Seen: flats-40 with 40 m3/h a bath: 73.7 m of duct a storey through walls (117.5 over doors only); its riser of 900 mm is too narrow from L17 up at 3 m/s
- Next step will use: `Floor.legs`, `Stack`, `bimowl_pipes::Line`, `heating` in bimowl-ifc/src/runs.rs as the pattern
- Run: `cargo test -p bimowl-air`, `bimowl air <model>` with `rule room extract min 40 for bath`
- Decision: round ducts by speed alone, 3 m/s where no rule says so; walls not of concrete may be gone through, at ten times the price of a free metre
- Open: beams, fire dampers, pressure; a shaft shared with kitchens is not told (PAİY 29(6))

### phase-29/02-air-of-rooms — done (1826cd3)
- What exists: crate `bimowl-air` (`rooms`, `Room::{aired, riser, stale}`, W0598 in `warnings`), `rule room window min`, `rule room extract min`, `bimowl air [--json]`, both in `rules tr` / `rules de`
- Seen: `rules tr` named the ten inner baths of residential-6, which had neither window nor shaft for air; its risers are `for … air` now; flats-40 has 312 baths, 4.5 to 6.1 m from a riser
- Next step will use: `Room.{extract, shaft, duct}`, the lattice of bimowl-pipes/src/way.rs, `rule duct speed`
- Run: `cargo test -p bimowl-air`, `bimowl air examples/residential-6`
- Decision: D-249
- Open: size of an air shaft (0.60 x 0.60, PAİY 32(3)) is not checked; the air `heat` counts is another number (`rule room air`)

### phase-29/01-what-the-runs-met — done (17a1d05)
- What exists: `rule circuit cable max <mm>` (`Services::cable`, W0597 in `bimowl_power::warnings`), `circuits::told` for `test --final`, `not_again` in bimowl-cli/src/main.rs, hint `socket x2`
- Seen: the washer of a flat is 16.7 m from its board by hand and by W0597; `furnish` near the shaft gained nothing (7.4 m before and after) and was taken out again
- Next step will use: `Services::needs`, `bimowl_core::model::Services`, the air of `bimowl-heat`, windows of bimowl-lint
- Run: `cargo test -p bimowl-power a_board`, `cargo test -p bimowl-cli --test cli a_finished`
- Open: agents still look at `circuits` and every plan after each change

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
