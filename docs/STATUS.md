# Status

Each session runs the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session routine".

**Next step:** phase-8/06b-trees
**Report counter:** 3 completed steps (interim report at 4; phase report at phase end)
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
| [04b-shot-previews](steps/phase-8/04b-shot-previews.md) | done | 6606d0c |
| [05-blender-bridge](steps/phase-8/05-blender-bridge.md) | done | 72ab7da |
| [06a-material-library](steps/phase-8/06a-material-library.md) | done | PENDING06A |
| [06b-trees](steps/phase-8/06b-trees.md) | pending | |
| [07-walkthrough-video](steps/phase-8/07-walkthrough-video.md) | pending | |
| [08-phase-9-plan](steps/phase-8/08-phase-9-plan.md) | pending | |

## Handoff notes (last 3)

### phase-8/06a-material-library — done (PENDING06A)
- What exists: assets/looks.txt; `bimowl_render::assets` (`all`, `Asset::file`, `fetch`), `Scratch`, `blender(program, script, input)`, `untitled` (PNG without dates); render.py `surface`, `picture`; core `Finish.texture`, `TEXTURES`; `bimowl assets [fetch]`
- Next step will use: `Asset` list and `fetch.py` for the tree's files, `geom::site::site` bodies, `SiteStmt`, `job` patterns
- Run: `cargo run -q --release -p bimowl-cli -- assets fetch`, then `render examples/residential-6 --shot street --draft`
- Decision: D-067
- Open: full 1920x1080 on 4 CPU cores: 138 s outside, 528 s inside (128 samples); draft 15 s and up to 49 s; Plaster001's real size is an estimate; no interior finishes, rooms look like a bare shell

### phase-8/05-blender-bridge — done (72ab7da)
- What exists: crate `bimowl-render` (`render(p, g, shot, Quality, blender, out)`, `job`, `find`, src/render.py inside Blender); `bimowl render --shot <name> [--draft]`; scripts/setup-blender.sh (4.5.9, 38 s); workflow `render` (manual)
- Next step will use: `job` JSON (samples, noise, exposure, white), `glass` list, GLB material names = look names; render.py `pane` as the pattern for replacing a material
- Run: `bash scripts/setup-blender.sh && cargo run -q --release -p bimowl-cli -- render examples/house --shot garden --draft`
- Decision: D-066
- Open: on 4 CPU cores a draft (640 px) takes 8-12 s outside and 21-33 s inside; full 1920x1080 took 265 s (residential-6 street) and 873 s (tower-30 office); surfaces are plain colours

### phase-8/04b-shot-previews — done (6606d0c)
- What exists: glb view.rs `seen(shapes, camera)`, `size`; svg.rs `write_shot(p, g, camera)`, `arrange`, `repair`, `paint`; `Face.inverse`; `preview --shot`; site body `around` (500 m of land, not in `preview --site`)
- Next step will use: `glb::write` (building, site and land, always detailed), `bimowl_geom::shots::camera` (eye, forward, up, focal on 36 mm, `shift` in picture widths as Blender's `shift_y`), `Camera.sun` (altitude, azimuth from plan north), `Types::finish`
- Run: `cargo run -q -p bimowl-cli -- preview examples/tower-30 --shot plaza -o /tmp/t.svg`
- Decision: D-065
- Open: no shadows, glass is opaque in the preview; tower-30 preview takes 2 s (0.7 s before 03b)

## Tried and rejected
- IFClite as the IFC reader (phase-6/02): 35 major versions, Unicode-3.0 in its tree; own reader kept (D-047).
- SVG preview with culling per element (not per face): tower 722 KB, over 500 KB; per-face
  culling with a 10-pixel threshold and relative paths gives 449 KB (D-025).
