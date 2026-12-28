# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-22/03-water-off-the-roof
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-28-phase-21-phase-end.md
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
| [02-looks-from-an-ifc](steps/phase-22/02-looks-from-an-ifc.md) | done | HASH2202 |
| [03-water-off-the-roof](steps/phase-22/03-water-off-the-roof.md) | pending | |
| [04-dormers](steps/phase-22/04-dormers.md) | pending | |
| [05-heat-by-room](steps/phase-22/05-heat-by-room.md) | pending | |
| [06-phase-end](steps/phase-22/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-22/02-looks-from-an-ifc — done (HASH2202)
- What exists: types with a `look` write the property set `Bimowl_Looks` (ifc/elements.rs `looks`, `matter`); ifcin/looks.rs reads it, colours of materials and of bodies of other tools; geom/dress.rs gives read bodies layers and sides; the villa's IFC grows by 0.2 %
- Next step will use: geom roofs (`pitched`), core `site`/openings for relations, draw plans, qto, price books
- Run: `cargo test -p bimowl-ifcin looks`
- Decision: D-211
- Open: panes of a window side by side are not read back (one pane instead); pieces are not read at all; other viewers show the material, not the look; leaning and curved walls show their outer look on both sides

### phase-22/01b-areas-on-plans — done (1e4e920)
- What exists: homes `nets` (net area of every space, by the measure `homes` uses), qto `net_area`, IFC `NetFloorArea` beside `GrossFloorArea`; plans, coloured plans, lists, room sheets and `--tell` say the net one; cli/tests/areas.rs holds homes, words and IFC of the villa against each other
- Next step will use: ifc/elements.rs (`colour`, constituents of doors), ifcin/import.rs (`finish`, `worn`), core `Worn`, glb/lib.rs (what a part shows)
- Run: `cargo test -p bimowl-cli --test areas`
- Decision: D-210
- Open: a brief's `area` stays the outline as drawn, `net_area` is the word for the other; 22/02 idea: a property set of the type with IfcPropertyReferenceValue to the material of the look

### phase-22/01a-what-the-runs-met — done (c3b40a2)
- What exists: `rule stair … for home` (lint/limits.rs `inner`; `rules tr`: width and landing 1000), core rooms.rs `edges_along` (a door between rooms with corners), brief eval.rs `halves` (the `home … joins` line), `furnish --as` for the rooms of its uses, `preview -o x.png`, `forms sheets`; cli/tests/snags.rs holds each
- Next step will use: homes/area.rs (`Size.rooms`, `measure`), qto rows of spaces, draw/lib.rs labels, tell.rs, lists.rs
- Run: `cargo test -p bimowl-cli --test snags`
- Decision: a line of the model for all stairs holds inside homes too, before the one of the pack
- Open: steps inside a home stay at 160 without a lift: the article makes no exception; read in the text of 2017, later changes not seen

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
