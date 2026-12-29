# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-25/04-pipes-in-pictures.md
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-29-phase-25-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24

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
| 25 | Pipes one can see (what the runs met, riser diagrams, stacks and vents, pipes in pictures, finishes from an IFC) | in progress |

## Phase 25

| Step | Status | Commit |
| --- | --- | --- |
| [01a-what-the-runs-met](steps/phase-25/01a-what-the-runs-met.md) | done | 5202355 |
| [01b-doors-and-furniture](steps/phase-25/01b-doors-and-furniture.md) | done | 5202355 |
| [02-riser-diagrams](steps/phase-25/02-riser-diagrams.md) | done | eca299d |
| [03-stacks-and-vents](steps/phase-25/03-stacks-and-vents.md) | done | HASH253 |
| [04-pipes-in-pictures](steps/phase-25/04-pipes-in-pictures.md) | pending | |
| [05-finishes-from-ifc](steps/phase-25/05-finishes-from-ifc.md) | pending | |
| [06-phase-end](steps/phase-25/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-25/03-stacks-and-vents — done (HASH253)
- What exists: bimowl-pipes stack.rs (`stack`, `ends`, `OnLevel::far`), `Medium::Stack`, `Riser::low`; one `Net` for each shaft `for drain`, from its lowest level to 500 mm over the roof; W0593; `falling` in bimowl-ifc runs.rs; size, height and units at the foot of the waste diagram, vent on top.
- Waste legs fall 20 mm on a metre in parts and IFC; `b.up` of a branch is that much longer.
- Next step will use: `bimowl_pipes::parts` (`Part { id, level, medium, diameter, lines }`), `glb::write_built`, `Tree::group`.
- Run: `cargo test -p bimowl-pipes`; `bimowl heat examples/villa --pipes`
- Decision: D-232.
- Open: a tower of `flats-40` with stacks is only in crates/bimowl-draw/tests/risers.rs, its shafts would take the model over 150 lines; no offsets of a stack; upright pipes in shafts for water and heating keep their sizes by load.

### phase-25/02-riser-diagrams — done (eca299d)
- What exists: bimowl-draw `risers::sheets` (heating, water, waste; `Tree` of a level, `Column` for each source, alike levels once), `draw … --risers`, sheets 901 … in `--all`, `Drawing::free` for sheets without a scale.
- `flats-40` (39 storeys, 8 flats each) takes two A3 sheets; the test adds up all lengths on the sheets and compares them with `Net::metres`.
- Next step will use: `Riser`, `parts_of` (bimowl-pipes), `Column` (risers.rs), `heating` (bimowl-ifc runs.rs).
- Run: `cargo test -p bimowl-draw --test risers`; `bimowl draw examples/villa --risers --png`
- Open: one row of very many radiators is drawn smaller, not broken; what runs up in a shaft has no size (25/03 for waste).

### phase-25/01b-doors-and-furniture — done (5202355)
- What exists: W0542 for a leaf that hits a flight over one's head (`Level::high`); a kitchen gets no table if its home eats elsewhere (cli furnish.rs `tables`); `Trial` knows radiators under a dormer; names on plans keep off the 1.80 m line.
- The new check found a door that hits the stair in our own reference of `villa-new`; mended.
- Next step will use: `Net`, `Riser`, `OnLevel` (bimowl-pipes), `Drawing`, `View` and `set.rs` (bimowl-draw).
- Run: `cargo test -p bimowl-cli --test snags one_table`
- Open: the riser of 160 without a lift inside a home: the regulation was not looked up.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
