# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-8/05-blender-bridge
**Report counter:** 1 completed steps (interim report at 4; phase report at phase end)
**Last report:** docs/reports/2026-12-22-phase-8-interim.md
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
| [03b-site](steps/phase-8/03b-site.md) | done | 88c9a22 |
| [04a-shots](steps/phase-8/04a-shots.md) | done | b3f5e52 |
| [04b-shot-previews](steps/phase-8/04b-shot-previews.md) | done | PENDING04B |
| [05-blender-bridge](steps/phase-8/05-blender-bridge.md) | pending | |
| [06-material-library](steps/phase-8/06-material-library.md) | pending | |
| [07-walkthrough-video](steps/phase-8/07-walkthrough-video.md) | pending | |
| [08-phase-9-plan](steps/phase-8/08-phase-9-plan.md) | pending | |

## Handoff notes (last 3)

### phase-8/04b-shot-previews — done (PENDING04B)
- What exists: glb view.rs `seen(shapes, camera)`, `size`; svg.rs `write_shot(p, g, camera)`, `arrange`, `repair`, `paint`; `Face.inverse`; `preview --shot`; site body `around` (500 m of land, not in `preview --site`)
- Next step will use: `glb::write` (building, site and land, always detailed), `bimowl_geom::shots::camera` (eye, forward, up, focal on 36 mm, `shift` in picture widths as Blender's `shift_y`), `Camera.sun` (altitude, azimuth from plan north), `Types::finish`
- Run: `cargo run -q -p bimowl-cli -- preview examples/tower-30 --shot plaza -o /tmp/t.svg`
- Decision: D-065
- Open: no shadows, glass is opaque in the preview; tower-30 preview takes 2 s (0.7 s before 03b)

### phase-8/04a-shots — done (b3f5e52)
- What exists: core model/shot.rs `Shot{name, stand, lens}`, `Stand`, `Compass`, `Tour`; geom `shots::camera(p, g, shot) -> Option<Camera>` (`project`, `right`, `aspect`, `shift`), `blocked`, `sees_building`; geom `sun::position`; `bimowl shots`; W0511 to W0513
- Next step will use: `Camera::project` (x right, y up in picture widths, depth), svg.rs `Face.plane`, `front`, `cut`, `paint_order`, glb `shapes`, `site`
- Run: `cargo run -q -p bimowl-cli -- shots examples/house`
- Decision: D-064
- Open: `Camera.sun` azimuth is from plan north, not true north; pictures of the shots not looked at yet

### phase-8/03b-site — done (88c9a22)
- What exists: core model/site.rs `Site{place, ground, streets, neighbours}`, `Project::plot()`; parser `site`; `bimowl_geom::site::site(p, g) -> Vec<Body{name, look, solid}>`; glb `site`, `preview --site`; W0510; svg `projected`
- Next step will use: `Place{latitude, longitude, north}` for the sun, `Project::plot`, svg `scene`/`projected` (fixed axonometric view)
- Run: `cargo run -q -p bimowl-cli -- preview examples/tower-30 --site -o /tmp/t.svg`
- Decision: D-063. Preview: small faces go only if they show little of themselves (test: at most 0.1 % of pixels change)
- Open: plot and neighbours are not in the IFC, and an imported IFC loses its place

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
