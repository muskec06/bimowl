# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-22/05b-radiators
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-28-phase-22-interim-2.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21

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
| 22 | Roofs, looks and warmth by room (what the runs met, looks from an IFC, water off the roof, dormers, heat by room) | in progress |

## Phase 22

| Step | Status | Commit |
| --- | --- | --- |
| [01a-what-the-runs-met](steps/phase-22/01a-what-the-runs-met.md) | done | c3b40a2 |
| [01b-areas-on-plans](steps/phase-22/01b-areas-on-plans.md) | done | 1e4e920 |
| [02-looks-from-an-ifc](steps/phase-22/02-looks-from-an-ifc.md) | done | 52cf89a |
| [03a-gutters](steps/phase-22/03a-gutters.md) | done | 8eb3db3 |
| [03b-flat-roofs](steps/phase-22/03b-flat-roofs.md) | done | e233e3f |
| [04a-dormers](steps/phase-22/04a-dormers.md) | done | 68095ac |
| [04b-rooms-under-a-slope](steps/phase-22/04b-rooms-under-a-slope.md) | done | 914c74b |
| [05a-heat-by-room](steps/phase-22/05a-heat-by-room.md) | done | HASH05A |
| [05b-radiators](steps/phase-22/05b-radiators.md) | pending | |
| [06-phase-end](steps/phase-22/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-22/05a-heat-by-room — done (HASH05A)
- What exists: `bimowl heat --rooms [--json]`: crate heat `rooms.rs` (`need(p, g, envelope, at, net)` → `Heat { at, rooms: Vec<Need> }`, `Need::watts`), `Envelope.between` and `.beside` (to unheated and to open rooms), `Line.rooms` (m2 before each room), `site cold -12`, `Project::least(measure, usage)` for `rule room temperature|air min`; a floor over air has the limit of roofs; MCP `heat` has `rooms`; villa has `site cold 0`
- Next step will use: `need` for W0583, `PiecePlace`, `furniture::stand`
- Run: `cargo run -q -p bimowl-cli -- heat examples/villa --rooms`
- Decision: D-216
- Open: heated rooms lose nothing to each other; a wall two storeys high counts for one of them; volume to the axes; wasm and the binary wrote 0 and -0 in GLB (fixed, 4f4362a)

### phase-22/04b-rooms-under-a-slope — done (914c74b)
- What exists: geom `loft.rs` (`Item.loft`: pieces from the floor to a plane each; `Item::top`, `Item::higher(h)`), homes `highs`, `Size.low`, `aloft` (windows of dormers and gables on the level of the roof), qto `HighArea`, `Project::headroom`, heat `under_a_roof`
- Next step will use: heat `envelope_of` (`walls`, `plates`, `Room`) by room; `Item::net_volume` of a room for its air
- Run: `cargo run -q -p bimowl-cli -- homes tests/fixtures/dormers`
- Decision: D-215
- Open: a room read back from an IFC is as high as on the average (no `high_area`); wall and ceiling coats of `finish` still end at the storey; round roofs do not count

### phase-22/04a-dormers — done (68095ac)
- What exists: `dormer W15 on house to south at B, C width … height … window F12 [gable 60 | fall 15] [inset …]`: core `model/dormer.rs` (`Dormer`, `Shape`), `resolve/dormers.rs` (roof, front, cheeks, window, hole), geom `Roof::dormer`/`cheek`, draw `dormers.rs` (`Outs`), fixture tests/fixtures/dormers
- Next step will use: `Slab.dormer`, `Wall.dormer` (name of its roof), `Shape::under(u, v)` (underside of the small roof), `Pitched::underside(q)`
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/dormers --elevation south --png -o /tmp/s.png`
- Decision: D-214 (expanded into kinds there are; carries nothing itself)
- Open: an elevation shows walls under a roof as boxes up to its ridge (as before this step); an IFC read back has the parts, not the `dormer` line; REVIT trial of the fixture not done

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
