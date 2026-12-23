# bimowl progress report — 2026-12-23 — phase 11 interim

## Summary
The model now knows shafts, the services a room needs, and ducts, pipes and trays. A run is named
by its shaft and the rooms it passes; the author types no coordinate and gets lengths back. The
runs are not yet in the clash check (04) nor in IFC, drawings and prices (05).

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 11/01 shafts | c399c32 | One line opens a shaft through all its floors; W0528 and W0529 judge it |
| 11/02 wet rooms and plant | c4d1c6b | `needs`, distance to a riser, wet over dry, share of plant rooms |
| 11/03a runs along axes | 7628212 | Ducts, pipes, trays with a height that follows slab, beams or ceiling |
| 11/03b routes through rooms | PENDINGHASH | From a shaft along a corridor into rooms, side by side |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 249 passed, all script checks ok | 245 (11/02) | green |
| `check` on 19,866 elements | 3.0–3.2 s | 2.6–3.0 (11/02) | – |
| Office: lines for supply, extract and tray | 6 (3 types, 3 runs) | – | < 10 |
| Agent prompt | ~2,487 tokens (estimated), nothing on runs yet | ~2,487 | 2,500 |

## New decisions
- D-100 shafts make ordinary openings; D-101 distances are the shortest in plan, edge to edge.
- D-102 a run is one element at one height, worked out from what is above it.
- D-103 runs keep file order side by side; crossings are the author's to part.

## Risks and open questions
- Nothing warns yet when a branch goes through another run or a beam → step 04.
- `build` leaves runs out of the IFC and says so → step 05.
- Shafts and the rooms a run passes are rectangles along the axes only; round towers get none.
- The agent card is full; runs need a few lines there → 06 trims it first.

## Next
- 04-ceiling-void, 05-services-out, 06-services-eval, 07-phase-12-plan.
- Needed from the user: trials in AutoCAD and Revit (files were sent), which odd shapes come before
  publishing. Neither blocks this phase.
