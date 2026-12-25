# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-15/01-homes
**Report counter:** 0 completed steps (interim report at 4; phase report at phase end)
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
| [01-homes](steps/phase-15/01-homes.md) | pending | |
| [02-drawn-furniture](steps/phase-15/02-drawn-furniture.md) | pending | |
| [03-sales-plan](steps/phase-15/03-sales-plan.md) | pending | |
| [04-pdf](steps/phase-15/04-pdf.md) | pending | |
| [05-catalogue](steps/phase-15/05-catalogue.md) | pending | |
| [06-boards](steps/phase-15/06-boards.md) | pending | |
| [07-villa](steps/phase-15/07-villa.md) | pending | |
| [08-prices-and-sun](steps/phase-15/08-prices-and-sun.md) | pending | |
| [09-choose-a-home](steps/phase-15/09-choose-a-home.md) | pending | |
| [10-phase-end](steps/phase-15/10-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-14/07-phase-end — done (2f197a7)
- What exists: agent task hall-new with a reference and two live runs, second runs of wing-new, report, docs/steps/phase-15/
- Next step will use: `Home`-like grouping by the dot in bimowl-lint limits.rs, `qto --by use`
- Run: `python3 scripts/eval.py hall-new`
- Decision: D-154, D-155 (order of phases 15 and 16)
- Open: docs/RELEASE.md (owner); AutoCAD and Revit trials (owner)

### phase-14/06-loose-ends — done (70649b7)
- What exists: W0553 (`access::through`), W0554 (`over_steps`, `rule stair headroom min`), `people::Press` (persons a metre of stair), every open line of phase 13 answered in docs/history/phase-13.md
- Next step will use: scripts/eval-live.py, docs/reports/TEMPLATE.md
- Run: `cargo run -q -p bimowl-cli -- people examples/tower-30`
- Decision: D-153
- Open: footings at two depths, punching, the floor on a raft (phase-16/02)

### phase-14/05-cladding-and-domes — done (fd93fc5)
- What exists: `Pitch.curve` (`Curve::Vault|Dome`) as strips of planes in bimowl-geom roof.rs, `Clause::Out`, `loop A/1 .. D/3 out 600`, `Curtain.blades` (`fins`, `louvres`), `frames::screen`, `Types::screen`; tests/fixtures/hall in all script checks
- Next step will use: `Climb`, `access::Raster`, `people::Traffic`
- Run: `cargo run -q -p bimowl-cli -- preview tests/fixtures/hall -o /tmp/hall.svg`
- Decision: D-152 (flat faces of 10 degrees, upright thickness; a screen is its blades)
- Open: no voids in round roofs; brackets of a facade are not modelled; faces of a dome are not read back from IFC

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
