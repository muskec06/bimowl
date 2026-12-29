# bimowl progress report — 2026-12-29 — phase 27 interim

## Summary
Works now count only the pipes one really touches, `heat --rooms` says which radiators would do, and pipes in a floor pass one under the other instead of through each other.
Four of five steps are done (01 in two parts); the phase end with live runs is left.
The most useful finding: the fall of waste pipes was counted as new pipe in every works list, 2 % of all that stood.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01a, 01b waste in sight, small things | 03ed58b, 5fa0ebf | one answer names every ceiling that hides waste; gaps between rooms, pieces over holes and walls that stop short are told |
| 02 pipes that stand stay | c52a216 | ways, size and fall of pipes to what stays are kept, new ones join them |
| 03 radiators of the right size | c52a216 | which types would do, how many and under which windows |
| 04 pipes that cross | c52a216 | one goes under the other, in 3D and IFC too |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 644 passed | 635 | green |
| Agent eval: recorded runs that pass | 69/148 on 28 tasks | the same | |
| New pipe for the bathroom of `refit-pipes` opus-2 | 38.5 m | 53.5 m | |
| Level pipes through each other, villa | 0 | 42 | 0 |

## New decisions
- D-240: after `works` pipes are found from what stands; D-241: pipes pass under each other at the crossing only, its depth is no warning

## Risks and open questions
- Where a pipe comes up to a tap it can still touch another (7 pairs in the villa) → told by `heat --pipes`
- Radiators are judged by the W of their types; how warm the water is stands nowhere in the model

## Next
- 05 phase end: live runs, report, plan of phase 28
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
