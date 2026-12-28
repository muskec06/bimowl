# bimowl progress report — 2026-12-28 — phase-20 interim

## Summary
Four steps of phase 20 are done: what a person would say is understood the first time, a sheet can be looked at as a picture or
read in words, and plans with gardens are legible. The most important finding: once every plan was searched for texts on each
other, labels of rooms at an angle turned out to lie in the room next door or outside the building, which our test had allowed.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 say it once | 58fab61 | Other words for pieces, rooms and materials are read as ours, and hints give a place that passes |
| 02a see what one has drawn | ec2f325 | `draw -o x.png` and MCP `picture`, with our own renderer and letters, no dependency |
| 02b a sheet in words | 2d4c3b9 | `draw --tell` says a room or a floor in at most 15 lines, from the measures of the drawing |
| 03 plans with gardens | with this report | Sizes go round terraces, each terrace is on the plan of its storey, the garden of a DXF ends at the border |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 489 passed | 485 after 02b | green |
| Texts on texts, plans of the examples and test houses but `flats-40` | 0 | 5, found in 03 | 0 |
| Drawings of examples and five test houses changed by 03 | 31 of 295, none in scale | — | explained |
| Outputs on Linux and Windows | 454 lines the same, 212 pictures among them | — | equal |

## New decisions
- D-197: other words are one table; names stay as written
- D-198: pictures of sheets by our own crate
- D-199: a sheet in words comes from the drawing's own measures
- D-200: a terrace is on one plan; the scale of the building goes before the garden

## Risks and open questions
- macOS outputs are not compared: GitHub gave no runner → try again at the next build
- Heights of 40 storeys lie on each other in an elevation at 1:1000 on A3 → a larger sheet for now
- Small rooms at an angle still have labels over their walls → turned labels, if a step needs them

## Next
- 04 sheets for fitters, 05 works to the end, 06 guards and quick checks, 07 phase end
- Needed from the user: none for these steps; still open are the trials in AutoCAD and Revit and docs/RELEASE.md
