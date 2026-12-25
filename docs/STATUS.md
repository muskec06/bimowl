# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-15/04-pdf
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-25-phase-14-phase-end.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14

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
| 15 | To show and to sell (homes, sales plans, PDF, catalogue, boards, a villa, prices and sun, a page to choose on) | in progress |
| 16 | Checks and shapes left over (size before shape, footings at two depths, holes in slopes) | planned |

## Phase 15

| Step | Status | Commit |
| --- | --- | --- |
| [01-homes](steps/phase-15/01-homes.md) | done | d633d27 |
| [02-drawn-furniture](steps/phase-15/02-drawn-furniture.md) | done | 1e44c28 |
| [03-sales-plan](steps/phase-15/03-sales-plan.md) | done | 1c414a7 |
| [04-pdf](steps/phase-15/04-pdf.md) | pending | |
| [05-catalogue](steps/phase-15/05-catalogue.md) | pending | |
| [06-boards](steps/phase-15/06-boards.md) | pending | |
| [07-villa](steps/phase-15/07-villa.md) | pending | |
| [08-prices-and-sun](steps/phase-15/08-prices-and-sun.md) | pending | |
| [09-choose-a-home](steps/phase-15/09-choose-a-home.md) | pending | |
| [10-phase-end](steps/phase-15/10-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-15/03-sales-plan — done (1c414a7)
- What exists: bimowl-draw sales.rs (`cut` -> `Cut` with clip polygons, order, entrance; `beside`, `plan_of_floor`), `colour::home_svg`, `By::Home`, CLI `draw --home`, `office "…" logo "….svg"` (`Project.office`), E0147
- Next step will use: `colour::home_svg`/`plan_svg` and `svg::svg` texts as input of a PDF writer; subset: path, rect, use, pattern, clipPath, text, image
- Run: `cargo run -q -p bimowl-cli -- draw examples/residential-6 --home L02/flat-1 -o flat.svg`
- Decision: D-158
- Open: homes of one floor get eight tints in turn; a name on two levels needs `L02/flat-1`

### phase-15/02-drawn-furniture — done (1e44c28)
- What exists: bimowl-draw symbols.rs (`symbol(shape, size, side, colours)` -> drawing and shadow), colour.rs (`define`, `lay`, `laid`, patterns), seven new shapes, `Frame.left`, `furniture::outline`/`open`, `PieceType::arm`
- Next step will use: `colour::sheet` (rooms, pieces, `define`), `bimowl_homes::homes`/`measure`
- Run: `cargo run -q -p bimowl-cli -- draw tests/fixtures/flat --level L00 --colour warm --by finish --style japandi -o flat.svg`
- Decision: D-157
- Open: the layout search (bimowl-layout sets.rs) does not choose the new shapes yet

### phase-15/01-homes — done (d633d27)
- What exists: crates/bimowl-homes (`homes`, `measure` -> `Size`, `same`, `strays`), `home` lines (`Project.homes`), `room_group`, `poly::without`, CLI homes.rs, `Subject::Home`, W0555/W0556, one IfcZone per home (`zones` in ifc-validate.py)
- Next step will use: `Home.rooms`/`open` as places in `Project::elements`; assets/rooms.txt groups
- Run: `cargo run -q -p bimowl-cli -- homes examples/residential-6`
- Decision: D-156 (areas by PAİY 4(1)ğ)
- Open: not in docs/AGENT-PROMPT.md (full; runs of the evals hang on it) nor an MCP tool; plaster is not taken off

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
