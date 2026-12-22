# bimowl progress report — 2026-12-22 — phase 8 interim

## Summary
A model now says what its surfaces look like, what plot it stands on and from where it is
photographed. The glTF validator found on its first run that every GLB written so far broke the
format (`byteStride` missing); that is fixed and every example is checked in CI.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-8/02b-curtain-walls | 652fedc | Curtain wall as a wall type; tower-30 has them instead of 2,744 windows. |
| phase-8/03a-looks | f9c9ff5 | `look` lines for types and wall sides; PBR materials; GLB validated in CI. |
| phase-8/03b-site | 88c9a22 | Plot, streets, neighbours and location; IFC has latitude, longitude, true north. |
| phase-8/04a-shots | PENDING04A | Cameras by side, room or grid point, with our own sun position. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 133 passed + readme, evals, roundtrip, ifc, foreign, xlsx, ids, dxf, glb | 120 passed | green |
| tower-30: source lines / elements / build time | 147 / 5,016 / 0.16 s | 136 / 7,760 / 0.4 s | <150 / ~20,000 / <2 s |
| tower-30 GLB | 1.09 MB, with curtain walls and site | 0.73 MB | – |
| Preview: pixels changed by leaving out small faces | at most 0.06 % | 0.26 % | under 0.1 % |
| Agent eval: recorded runs passing | 18/18 on 6 tasks | 18/18 | – |

## New decisions
- D-061 curtain walls. D-062 looks, glTF validator. D-063 site. D-064 shots and sun.

## Risks and open questions
- tower-30 is at 147 of 150 source lines; 17 of them came with looks, site and pictures.
- Looks, plot and neighbours are not in the IFC; an imported IFC loses its location.
- A curtain wall is written as `IfcWall`, not `IfcCurtainWall`.
- No live agent has written a look, a site or a shot yet; the evals only show nothing else broke.
- DXF files were never opened in a real CAD program, nor a Revit or Archicad IFC read.

## Next
- phase-8/04b-shot-previews, 05-blender-bridge, 06-material-library, 07-walkthrough-video.
- Needed from the user before step 05: a GPU machine or none (cost), and whether AI image
  enhancement is wanted (paid service).
