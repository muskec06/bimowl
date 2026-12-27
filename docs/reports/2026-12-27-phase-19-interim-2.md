# bimowl progress report — 2026-12-27 — phase-19 interim 2

## Summary
Four more steps are done: a sheet for the walls of a room, works in sections and with fitted furniture, works on the web page, and
large models on the page. The most important finding: most of the time with 20,000 elements went into looking at every storey
again, although 38 of 40 are alike. All outputs of 32 models are the same bytes as before.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04 walls of a room | 9c229af | One sheet with the four walls of a room, what stands before them and what it measures |
| 05a works in the drawings | 571d5ac | Sections and elevations with works, and kitchens and baths that come and go |
| 05b works on the page | 833a08b | Before, works and after on the web page; a lift may end lower below `works` |
| 06 large models on the page | with this report | flats-40 opens in 3 s, answers an edit in about one, and turns at about 30 pictures a second |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 470 passed | 460 | green |
| flats-40: elements / check / IFC | 20,081 / 0.89 s / 0.81 s | 2.11 s / 1.06 s | <1 s / <2 s |
| Page, flats-40: first picture | 2.7 to 3.3 s | 6.1 s | — |
| Page, flats-40: building after an edit | 0.8 to 1.4 s | 3.5 s | <1 s |
| Page, flats-40: a picture while turning, wide / phone | 31 to 38 / 24 to 32 ms | 202 / 166 ms | 33 ms |
| Agent eval: recorded runs that pass | 61 of 108, 22 tasks | — | — |

## New decisions
- D-192 to D-194: sheets of rooms, works in sections, works as one GLB
- D-195: the same is not worked out twice; the viewer leaves out what hardly shows while it moves

## Risks and open questions
- The page was measured without a graphics card and at the width of a phone, not on a real phone → owner
- On a wide screen some runs stay a little under 30 pictures a second; the warnings in the browser take about 2 s
- `check` of tower-30 is no quicker (0.58 s): its time goes elsewhere

## Next
- 07 phase end: phase report, plan of phase 20
- Needed from the user: trials in AutoCAD and Revit, the page on a real phone, docs/RELEASE.md
