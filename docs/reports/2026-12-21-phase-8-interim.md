# bimowl progress report — 2026-12-21 — phase 8 interim

## Summary
Buildings start to look like buildings: railings, balconies in one line, framed windows and glass
doors, and a preview that finally hides what is hidden. The most important finding: the preview had
been wrong since phase 1 (partitions showed through roofs); a depth buffer and a test now guard it.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-8/01a-railings | 65b34ad | Railings as an element with posts, rail and infill, in every output. |
| phase-8/01b-balconies | 225edcc | `balcony … depth 1500 railing R11`: slab and railings, measured from the wall face. |
| phase-8/01c-preview-order | 5a06611 | The SVG preview takes its order from a depth buffer. |
| phase-8/02a-frames | 80d6aa5 | Frames, sashes and door leaves in GLB, preview, drawings and (on request) IFC. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 120 passed + readme, evals, roundtrip, ifc, foreign, xlsx, ids, dxf | 113 passed | green |
| tower-30: source lines / elements / build time | 136 / 7,760 / 0.4 s | 136 / 7,760 / – | <150 / ~20,000 / <2 s |
| tower-30 GLB | 0.73 MB, with frames | 10.9 MB, without | – |
| Agent eval: recorded runs passing | 18/18 on 6 tasks | 18/18 | – |

## New decisions
- D-057 railings. D-058 balconies are slabs and railings. D-059 preview order. D-060 frames as parts.

## Risks and open questions
- Preview: where walls run through columns, strips a few pixels wide are wrong (under 2 %).
- residential-6 is now at 6.97 of 7.00 million TRY; the next addition needs a saving elsewhere.
- No live agent has written a balcony or a frame yet; the evals only show nothing else broke.
- DXF files were never opened in a real CAD program, nor a Revit or Archicad IFC read.

## Next
- phase-8/02b-curtain-walls, 03-looks-and-site, 04-shots, 05-blender-bridge.
- Needed from the user, not before step 05: a GPU machine or none (cost), and whether AI image
  enhancement is wanted (paid service).
