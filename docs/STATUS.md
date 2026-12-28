# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-22/03b-flat-roofs
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-28-phase-22-interim.md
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
| [03b-flat-roofs](steps/phase-22/03b-flat-roofs.md) | pending | |
| [04-dormers](steps/phase-22/04-dormers.md) | pending | |
| [05-heat-by-room](steps/phase-22/05-heat-by-room.md) | pending | |
| [06-phase-end](steps/phase-22/06-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-22/03a-gutters — done (8eb3db3)
- What exists: `type drain`, `drain R100 on house [at A, C]`, `Kind::Drain` (`model::Drain{roof,part,side,ends}`); core model/drain.rs (`eaves`, `serve`, `takes`, `RAIN`), resolve/drains.rs (`drained`, `beneath`: walls, columns and what opens under a low side), geom/drains.rs, lint/rain.rs W0579 W0580, layer P-STRM, IFC `GUTTER`/`DOWNPIPE` in a STORMWATER system
- Next step will use: `Body::Drain`, `Side`, `beneath` for outlets at an edge of a flat roof; geom `foot` for their pipes; `DrainPart` gets outlet and overflow
- Run: `cargo test -p bimowl-cli --test drains`
- Decision: D-212
- Open: gutters and downpipes are not read back from an IFC (W0602 says so); a gutter's falls are not told; a dome has none

### phase-22/02-looks-from-an-ifc — done (52cf89a)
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

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
