# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-8/04-shots
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-21-phase-8-interim.md
**Completed phases:** 0, 1, 2, 3, 4, 5, 6, 7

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
| 8 | Visualization (photoreal stills and video) | in progress |
| 9 | Structure | planned |
| 10 | Bridges (Revit MCP, AutoLISP, DWG, renderer export) | planned |
| 11 | Productization | planned |

## Phase 8

| Step | Status | Commit |
| --- | --- | --- |
| [01a-railings](steps/phase-8/01a-railings.md) | done | 65b34ad |
| [01b-balconies](steps/phase-8/01b-balconies.md) | done | 225edcc |
| [01c-preview-order](steps/phase-8/01c-preview-order.md) | done | 5a06611 |
| [02a-frames](steps/phase-8/02a-frames.md) | done | 80d6aa5 |
| [02b-curtain-walls](steps/phase-8/02b-curtain-walls.md) | done | 652fedc |
| [03a-looks](steps/phase-8/03a-looks.md) | done | f9c9ff5 |
| [03b-site](steps/phase-8/03b-site.md) | done | PENDING03B |
| [04-shots](steps/phase-8/04-shots.md) | pending | |
| [05-blender-bridge](steps/phase-8/05-blender-bridge.md) | pending | |
| [06-material-library](steps/phase-8/06-material-library.md) | pending | |
| [07-walkthrough-video](steps/phase-8/07-walkthrough-video.md) | pending | |
| [08-phase-9-plan](steps/phase-8/08-phase-9-plan.md) | pending | |

## Handoff notes (last 3)

### phase-8/03b-site — done (PENDING03B)
- What exists: core model/site.rs `Site{place, ground, streets, neighbours}`, `Project::plot()`; parser `site`; `bimowl_geom::site::site(p, g) -> Vec<Body{name, look, solid}>`; glb `site`, `preview --site`; W0510; svg `projected`
- Next step will use: `Place{latitude, longitude, north}` for the sun, `Project::plot`, svg `scene`/`projected` (fixed axonometric view)
- Run: `cargo run -q -p bimowl-cli -- preview examples/tower-30 --site -o /tmp/t.svg`
- Decision: D-063. Preview: small faces go only if they show little of themselves (test: at most 0.1 % of pixels change)
- Open: plot and neighbours are not in the IFC, and an imported IFC loses its place

### phase-8/03a-looks — done (f9c9ff5)
- What exists: core `Finish` (`built_in`), `Worn`, `Types::{looks, worn, finish}`; parser `look`; resolver `check_looks`; geom `Item.{worn, sides}` (`outside`, `sides`); scripts/glb-check.js
- Next step will use: a `StmtKind` with `declare`, as `look` does; `Types::finish(word)` for ground and streets; `Ifc::new` for location and true north
- Run: `NODE_PATH=target/node/node_modules node scripts/glb-check.js examples/house`
- Decision: D-062 (looks; glTF validator in CI)
- Open: a look does not reach the IFC; steel and aluminium are metal in GLB and need an environment light in viewers

### phase-8/02b-curtain-walls — done (652fedc)
- What exists: `WallType.curtain: Option<Curtain{mullion, every, spandrel}>`; geom frames.rs
  `curtain(&Facade, &Curtain, voids)`, `crossings`; qto `MullionLength`; ifc `detailed`; glb
  `sheet` (from afar), svg.rs `cut` (faces that run into each other), `drawn`.
- Next step will use: glb `colour`, `Shape.parts` material words, glb.rs materials, type props.
- Run: `cargo run -q -p bimowl-cli -- preview examples/tower-30 -o /tmp/t.svg`
- Decision: D-061 (tower-30 now 5,016 elements: 2,744 windows became mullions).
- Open: a curtain wall is `IfcWall`, not `IfcCurtainWall`, and comes back as one glass wall;
  the glass stands on the column axis, so columns show through the facade.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
