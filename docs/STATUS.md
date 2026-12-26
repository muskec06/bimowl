# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-17/05c-slopes-in-pictures
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-26-phase-17-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16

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
| 17 | The plot and a set of drawings (unnoticed mistakes, what the plot allows, lists, one numbered set, ground that falls) | in progress |

## Phase 17

| Step | Status | Commit |
| --- | --- | --- |
| [01-what-nobody-warned-of](steps/phase-17/01-what-nobody-warned-of.md) | done | b4da193 |
| [02-plot-rules](steps/phase-17/02-plot-rules.md) | done | daa191a |
| [03-lists](steps/phase-17/03-lists.md) | done | 2efe2b3 |
| [04-drawing-set](steps/phase-17/04-drawing-set.md) | done | df0beaf |
| [05a-ground-that-falls](steps/phase-17/05a-ground-that-falls.md) | done | ac23dbd |
| [05b-slopes-in-drawings-and-checks](steps/phase-17/05b-slopes-in-drawings-and-checks.md) | done | @@A05B@@ |
| [05c-slopes-in-pictures](steps/phase-17/05c-slopes-in-pictures.md) | pending | |
| [06-shown-to-a-buyer](steps/phase-17/06-shown-to-a-buyer.md) | pending | |
| [07-phase-end](steps/phase-17/07-phase-end.md) | pending | |

## Handoff notes (last 3)

### phase-17/05b-slopes-in-drawings-and-checks — done (@@A05B@@)
- What exists: bimowl-geom site.rs `earth_on` (lowest, highest ground of a level), `meets`, `Piece::top`; section.rs `soil` (ground in a section), `above` (elevation cut at the ground of each face); outside.rs `open`, `trees_at`, heights at the edges of the site plan
- Checks: `paint` (doors lead out where the ground is within 1.5 m), W0565 (door or window into the ground) in fit.rs, `plot::built`, facade and `Earth` of bimowl-structure take the ground at the place
- Next step will use: `Around.z` and `lawns` in crates/bimowl-render/src/around.rs, scripts of Blender in the same crate, `Project::earth(q)`
- Run: `target/release/bimowl draw tests/fixtures/slope --all -o set.pdf`
- Decision: D-176; W0558 compares footings with each other and needs no ground
- Open: the garden on the plan of a cellar covers the uphill side too; a label of the site plan may stand on a tree

### phase-17/05a-ground-that-falls — done (ac23dbd)
- What exists: `site ground … at H falls D side` (`Ground.falls`), `Project::earth(q)`, `earth_ends()`, `lie()` (point and climb); crates/bimowl-geom/src/site.rs `Body.pieces` (`Piece`, `Lean`; empty on level ground), `Body::slices()`, `under` (storeys in the ground); GLB, previews, cameras, `stats`
- By hand: tests/fixtures/slope, 2764.8 less 384 less 91.8 m3 of ground, in tests of site.rs
- Next step will use: `p.earth(q)` in place of `site.ground.elevation` in access.rs:221, fit.rs:90, facade.rs:114, structure lib.rs:266, plot.rs:101, outside.rs:87 and section.rs:993
- Run: `target/release/bimowl preview tests/fixtures/slope --shot low -o low.svg`
- Decision: D-175; step 05 split in 05a, 05b (drawings, checks) and 05c (surroundings in rendered pictures)
- Open: until 05b drawings and checks take the ground as level at `at`, until 05c pictures by Blender put the surroundings at one height

### phase-17/04-drawing-set — done (df0beaf)
- What exists: crates/bimowl-draw/src/set.rs (`View`, `draw`, `together` one paper and scale, `Entry`, `words`, `cover`); `svg::Paper` (A3, A2, A1; `scale` if given) on every `Drawing`, `svg::stamped` with a `Stamp`; statement `title` (`Project.title`); `draw --all [--paper A1] [--cover picture]`, a cover in folder and PDF
- Mended: on the site plan dimensions stand clear of the name of a neighbour; a title block holds no absolute path
- Next step will use: `site_on` and `section_on` for the line of the ground; `on_ground` in outside.rs, `plot::built` and `ways` for which storey is above ground
- Run: `target/release/bimowl draw examples/villa --all -o villa.pdf`
- Decision: D-174
- Open: working drawings are in English also with `language tr`; DXF and DWG have no title block and no cover

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
