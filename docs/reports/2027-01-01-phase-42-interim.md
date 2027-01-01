# bimowl progress report — 2027-01-01 — phase 42 interim

## Summary
`check` now knows which rooms one reaches from the street on wheels, where there is room to turn and whether one
gets beside the handle of a door; each only where a `rule` asks. The most important finding: of ten examples nine cannot be
entered on wheels, nearly always for one step of 150 mm at the door.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 42/00 | d6a64e3 | A row of bays no car gets into names the foot of the ramp; a topic for lifts |
| 42/01 | 8d7d767 | `bimowl access`, W0628: plot, doors, ramps and lifts on one raster; all bars of the best way at once |
| 42/02a | 7ad26b8 | W0629: the largest free circle in a room or before a lift, what lacks, which piece stands in it |
| 42/02b | 7a992e9 | W0630: free width beside the handle, and whether the other hinge leaves room |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 852 passed / clean | 842 | green |
| Rooms and homes reached on wheels, examples with the ground at the floor (podium-tower, residential-6, tower-30, round-tower) | 76 of 76, 43 of 43, 170 of 170, 56 of 56 | – | told right |
| Agent eval: success rate | no new runs | 92 of 207 | – |

## New decisions
- D-320: a raster of the plot and all floors, the way with the fewest bars; only a model with the rule is warned
- D-321: the circle is found to half a millimetre, what stands in it by trying without it

## Risks and open questions
- All numbers (chair 700 x 1200, doors 800 clear, slope 8 %) are bimowl's own → TS 9111 is on docs/NEEDED.md; `rule … by "…"` takes its numbers then
- The examples themselves have steps at their doors → ramps for people are step 03; then an example or two get one
- Shut doors, holes in floors and the room under a basin are simplified → said in docs/LANGUAGE.md

## Next
- 42/03 slopes for people, 42/04 bays and lift cars, 42/05 the sheet, 42/06 a live task
- Needed from the user: the text on access (TS 9111), when it suits
