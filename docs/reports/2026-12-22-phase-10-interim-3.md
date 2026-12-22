# bimowl progress report — 2026-12-22 — phase 10 interim 3

## Summary
The owner asked for the missing shapes before the renderer export. Walls, railings and beams can
now follow an arc, columns can lean and slabs can fall to one, two or four sides as a roof, each
from one short line and through every output. Curved ramps are the last of these shapes.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-10/01f-curved-walls | 6b0dc12 | Walls and railings along arcs, with doors and windows. |
| phase-10/01g-curved-beams | 7379e9e | Arched beams, and radius labels in plans. |
| phase-10/01h-inclined-columns | e8ac572 | Leaning columns, V pairs, and what they push sideways. |
| phase-10/01i-pitched-roofs | PENDING01I | Single pitch, gable and hipped roofs; walls that reach up to them. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 205 passed + the script checks | 194 passed | green |
| Fixtures of shapes no prism can give | round, raking, roofs | round | – |
| Agent prompt | ~2,298 tokens (estimated) | ~2,171 | 2,500 |
| Agent eval: recorded runs passing | 27/33 on 9 tasks | the same | – |

## New decisions
- D-085, D-086: walls and beams follow a track; missing shapes come before the renderer export.
- D-087: a leaning column names its foot and how far its head is off.
- D-088: a roof is a slab with `fall`; gable walls are `under roof`.

## Risks and open questions
- No live agent has built any of the new shapes; the eval tasks do not ask for them.
- Roofs take no voids or chimneys yet, and the sideways push of a gable roof is not looked at.
- No IFC of ours was opened in Revit or Archicad yet.

## Next
- phase-10/01j-curved-ramps, then 02-renderer-export.
- Needed from the user: none.
