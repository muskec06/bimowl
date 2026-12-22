# bimowl progress report — 2026-12-22 — phase 10 interim 5

## Summary
The bridge to Revit is there, a review of all phases removed slow and wrong parts, and live agents
built the new shapes. Three famous buildings showed that materials were the largest gap, so walls,
floors and rooms now say what they are made of, down to quantities, prices, weights and IFC.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-10/05-revit-bridge | ac4c89a | What Revit's importer needs, checked by rules. |
| phase-10/05b-review-fixes | 8a8dc09 | Review of all phases: large models checked up to ten times faster. |
| phase-10/05c-live-runs-on-shapes | 8ba44f3 | Agents on curved, leaning and pitched shapes; three famous buildings. |
| phase-10/05da-wall-layers | PENDINGD | Layers of walls and slabs, finishes of rooms, with prices. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 225 passed + the script checks | 212 passed | green |
| 19,866 elements: clash / structure / check | 0.4 / 1.4 / 2.6 s | 4.2 / 4.1 / 3.4 s | – |
| Agent eval: recorded live and reference runs passing | 31/40 on 10 tasks | 27/33 on 9 | – |
| Hardest two tasks: sonnet / haiku | 4 of 5 / 0 of 5 | – | – |

## New decisions
- D-093: rules for Revit instead of a trial in it. D-094: building services are phase 11.
- D-095: layers and facades come first. D-096: a layered wall is one element with one body.

## Risks and open questions
- Not opened in the real program yet: DWG and AutoLISP in AutoCAD, our IFC in Revit or Archicad.
- Haiku does not manage the hardest tasks within the limits; they go to Sonnet or above.
- Room areas are measured to centre lines, so floor and ceiling finishes are a little too large.

## Next
- phase-10/05db (ceilings and layers one can see), 05e (facades), 06 (phase-11 plan, phase report).
- Needed from the user: none now; AutoCAD and Revit trials at the end of the phase.
