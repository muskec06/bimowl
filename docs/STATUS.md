# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-8/03b-site
**Report counter:** 2 completed steps (interim report at 4; phase report at phase end)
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
| [03a-looks](steps/phase-8/03a-looks.md) | done | PENDING03A |
| [03b-site](steps/phase-8/03b-site.md) | pending | |
| [04-shots](steps/phase-8/04-shots.md) | pending | |
| [05-blender-bridge](steps/phase-8/05-blender-bridge.md) | pending | |
| [06-material-library](steps/phase-8/06-material-library.md) | pending | |
| [07-walkthrough-video](steps/phase-8/07-walkthrough-video.md) | pending | |
| [08-phase-9-plan](steps/phase-8/08-phase-9-plan.md) | pending | |

## Handoff notes (last 3)

### phase-8/03a-looks — done (PENDING03A)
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

### phase-8/02a-frames — done (80d6aa5)
- What exists: model `Frame{width, panes, material, glass}` (`window`, `door`, `glazed`,
  `glass_area`) on both types; geom frames.rs → `Item.parts: Vec<Part{pane, material, solids}>`;
  glb `Shape.parts`, shared meshes; `write_detailed`, `--detail`; qto `GlassArea`; E0128.
- Next step will use: `Item.parts`, `Part`, `WallType`, glb `shape(item, detail)`, `glazing`.
- Run: `cargo run -q -p bimowl-cli -- draw examples/residential-6 --elevation south -o /tmp/e.svg`
- Decision: D-060.
- Open: IFC detail carries one body without a material per part; doors swing always to one side.

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
