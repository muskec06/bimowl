# bimowl progress report — 2026-12-22 — phase 8 interim 2

## Summary
A shot of a model is now a photorealistic picture, made on four CPU cores without a paid service:
Blender runs as a separate process, with CC0 textures and trees. An agent can check the framing
beforehand in a perspective SVG that needs no renderer.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-8/04b-shot-previews | 6606d0c | `preview --shot`: perspective SVG with the depth buffer of the axonometry. |
| phase-8/05-blender-bridge | 72ab7da | `bimowl render --shot`: pinned Blender, sun and sky of the shot, thin-pane glass. |
| phase-8/06a-material-library | 0783e51 | `look … texture brick`; eight CC0 packs with checksums; same model, same bytes. |
| phase-8/06b-trees | PENDING06B | `site trees south`: a row on the plot; render uses a CC0 tree model. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 144 passed + readme, evals, roundtrip, ifc, foreign, xlsx, ids, dxf, glb | 133 passed | green |
| tower-30: source lines / elements | 148 / 5,016 | 147 / 5,016 | <150 / ~20,000 |
| tower-30 GLB | 1.10 MB | 1.09 MB | – |
| Draft picture, 640 px, 4 CPU cores | 15–28 s outside, up to 49 s inside | – | – |
| Full picture, 1920x1080, 4 CPU cores | 159 s outside (residential-6), 528 s inside | – | – |
| Wrong pixels in a shot preview | at most 0.25 %, tested | – | – |
| Agent eval: recorded runs passing | 18/18 on 6 tasks | 18/18 | – |

## New decisions
- D-065 shot preview. D-066 Blender bridge. D-067 textures. D-068 trees.

## Risks and open questions
- Rooms are bare shells: no floor finish, ceiling, skirting or furniture, so inside pictures do
  not sell a flat yet.
- Render is not in push CI; only the manual `render` workflow and local runs exercise Blender.
- No live agent has written a look, a site, a shot or a tree yet.
- DXF files were never opened in a real CAD program, nor a Revit or Archicad IFC read.

## Next
- phase-8/07-walkthrough-video, then 08-phase-9-plan.
- Needed from the user: a GPU machine or none (cost) for videos in final quality, and whether AI
  image enhancement is wanted (paid service).
