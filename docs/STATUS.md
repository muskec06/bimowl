# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-15/10-phase-end
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-25-phase-15-interim-2.md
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
| [04-pdf](steps/phase-15/04-pdf.md) | done | 783b0d7 |
| [05-catalogue](steps/phase-15/05-catalogue.md) | done | 66d893b |
| [06-boards](steps/phase-15/06-boards.md) | done | 2787b87 |
| [07-villa](steps/phase-15/07-villa.md) | done | 574894a |
| [08-prices-and-sun](steps/phase-15/08-prices-and-sun.md) | done | 22f6904 |
| [09-choose-a-home](steps/phase-15/09-choose-a-home.md) | done | 02d97ae |
| [10-phase-end](steps/phase-15/10-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-15/09-choose-a-home — done (02d97ae)
- What exists: `bimowl catalogue <model> --web [--prices <book>] [--state <file>]`; crate bimowl-page (`write(p, g, &[(Home, Size)], &Extra)`, `deflate`, page.html, page.mjs); `bimowl_homes::state` (homes.state, E0210, W0206); web/viewer.mjs `mark(list, through)` and the place in `onpick`; bimowl-draw `board::floors` (each floor drawn once), `board::title`; words of the page in assets/rooms.txt.
- Next step will use: `node scripts/viewer-check.mjs --only choose` for one part of the browser check.
- Run: `bimowl catalogue examples/bend --web -o homes.html`
- Decision: D-163
- Open: the page carries the viewer under the AGPL (notice and link in it); whether made pages get an exception is the owner's decision. The program was not tried on a real phone. A home at the back is seen through the building, the camera does not turn to it.

### phase-15/08-prices-and-sun — done (22f6904)
- What exists: `bimowl_homes::sun::hours(p, g, &[(Home, Size)])` (days `DAYS`), `Size.lights`; `bimowl_cost::sale` (`Unit`, `Rule`, `Offer`, `sale`), `Book.sales/round`; CLI `homes --sun --prices <book>`, also in `--csv` and `--json`; sums in `cost`, `schedule`, `compare` (homes.rs `offered`, `beside`); examples/homes.prices.
- Next step will use: `homes --json --sun --prices` for the data of the page; `homes::sized`, `asked`.
- Run: `bimowl homes examples/bend --sun --prices examples/homes.prices`
- Decision: D-162
- Open: sun only for living rooms; ground that rises (it is flat in the model) and trees do not shade; boards and catalogue do not show sun or price yet.

### phase-15/07-villa — done (574894a)
- What exists: `site pool|paving <side> gap … size …x… [at …] [rim …]` (core `Patch`, `Project::patch`; bodies `pool.1`, `pool.1.rim`, `paving.1` in bimowl-geom site.rs; look `pool`; E0031 beyond the plot or across the edge of a paving); examples/villa (two storeys, furnished, brief 9/9, no warnings, no clashes); gallery entry `villa` with its board (the one after the Villa Savoye is `savoye` now).
- `home` on a board shows every level of a home, each with its own rooms.
- Next step will use: `Home`, `Size.sides`, price books for prices of homes; `shots`' sun for hours of sun.
- Run: `bimowl board examples/villa -o villa.pdf`
- Decision: a railing of glass has `material glass`; masonry, not brick, for bearing walls: `structure` counts brick as a facing.
- Open: plans do not show pool and paving; the coloured plan of an upper floor shows a stair well empty (no steps from below); depth of a pool is not modelled.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
