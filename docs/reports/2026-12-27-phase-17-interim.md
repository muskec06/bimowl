# bimowl progress report — 2026-12-27 — phase-17 interim

## Summary
Ground may fall now, in models, drawings, checks and pictures, and what was left over from selling is done: price and sun
in the catalogue and on boards, skylights as daylight, pools with a depth. The most important finding: pictures of rooms
in CI had been failing since 05c, because two script functions had one name; fixed, and a test refuses it now.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 05a ground that falls | ac23dbd | `site ground … falls 3000 south` is one plane; streets, trees, pools and neighbours follow it |
| 05b slopes in drawings and checks | 931b154 | Sections, elevations, storeys of the plot and ways out take the ground at the place |
| 05c slopes in pictures | 5172254 | Lawn, trees and streets around stand on the slope in rendered pictures |
| 06 shown to a buyer | 27730ed | Sun and price for buyers, daylight from skylights, pools with walls, floor and water |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 421 passed, all script checks ok | 409 | green |
| Slope by hand | 2289 m3 of ground in the fixture | — | same as by hand |
| Catalogue of `bend` with prices | 8 pages, 20 homes | without prices | — |

## New decisions
- D-175: ground that falls is one plane from edge to edge of the plot
- D-176: a level is a storey when the lowest ground beside it is no more than 1 m over its floor
- D-177: sun and price only when asked for; a pool's depth is that of its water

## Risks and open questions
- Past the plot the land is level; no retaining walls → said in the docs
- The session branch does not render pictures, so 05c broke them on main unseen → the new test; look at main's CI after each step
- Trials in AutoCAD and Revit and the questions of docs/RELEASE.md wait for the user

## Next
- 07 phase end with the plan of the next phase
- Needed from the user: none for that step
