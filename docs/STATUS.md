# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-24/05b-services-from-ifc.md
**Report counter:** 6 completed steps (interim report at 4; phase report at phase end)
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
| [02b-names-on-plans](steps/phase-24/02b-names-on-plans.md) | done | 499470e |
| [03-water-pipes](steps/phase-24/03-water-pipes.md) | done | c3dac46 |
| [04-waste-pipes](steps/phase-24/04-waste-pipes.md) | done | 4202ac8 |
| [05a-services-in-works](steps/phase-24/05a-services-in-works.md) | done | 17a4d1d |
| [05b-services-from-ifc](steps/phase-24/05b-services-from-ifc.md) | pending | |
| [06-phase-end](steps/phase-24/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-24/05a-services-in-works — done (17a4d1d)
- What exists: `Works::pipes` and `Laid` (bimowl-changes works.rs): found pipes count in `works`, `cost`, `schedule` and as `Status` in IFC by how much of their way is new or goes; `bimowl_pipes::nearest`: of several boilers in a home each feeds what is nearest, hot water too.
- Next step will use: `import.rs` of `bimowl-ifcin` (the list of skipped classes), `points.rs` of `bimowl-ifc`, `PointItem::On`.
- Run: `cargo test -p bimowl-changes --test works pipes`
- Open: plans of works do not show pipes.

### phase-24/04-waste-pipes — done (4202ac8)
- What exists: `bimowl_pipes` waste.rs (`waste` in `water_on`, `steep`, `WASTE`, `UNITS`, `FALL`), `Medium::Waste`, `Medium::name`, `OnLevel::depth`; W0592. A shaft up to 500 wide is the casing of a stack (no W0529). The holes of a shaft carry `Bimowl_Shaft` in IFC and the import has its shafts again.
- Next step will use: `parts` after the elements of a takeoff, `Homes`, `props` of the import.
- Run: `bimowl heat examples/villa --pipes`
- Decision: D-229
- Open: the stack itself, vents and beams in the way; pipes lie level in IFC, their fall is only told.

### phase-24/03-water-pipes — done (c3dac46)
- What exists: `bimowl_pipes::water` (water.rs), `Medium`, `Source`; cold from a piece of shape `meter`, a written pipe of a medium `water` that ends in the home, or a `shaft … for water`; hot from the boiler. W0591. Parts `cold-16x2`, `hot-16x2` in plan (P-DOMW-COLD, P-DOMW-HOTW), `heat --pipes`, takeoff, cost and IFC (D-228).
- Next step will use: `bimowl_points::points` (sort `waste`), `way::Floor`, `Known` (storeys alike are laid once), `parts_of`.
- Run: `bimowl heat examples/villa --pipes`
- Decision: D-228
- Open: pipes of different kinds cross at one height; no pressure.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
