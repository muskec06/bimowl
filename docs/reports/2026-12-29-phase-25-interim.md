# bimowl progress report — 2026-12-29 — phase 25 interim

## Summary
What cost the last live runs their calls is told or works, found pipes have riser diagrams, and waste goes in one stack from the lowest level of its shaft to over the roof.
Four of seven steps are done; pipes in pictures, finishes from an IFC and the phase end are left.
The most useful finding: the new check for doors under flights found a real fault in our own reference run, and W0593 found that the first shafts we wrote for a tower would have ended over its garage.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01a what the runs met | 5202355 | unknown options and names are answered with what there is |
| 01b doors and furniture | 5202355 | doors under flights, radiators under dormers, one table in a home |
| 02 riser diagrams | eca299d | heating, water and waste from source to last tap, levels alike drawn once |
| 03 stacks and vents | HASH253 | stacks sized by their units, vents, waste with its fall in IFC, W0593 |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 618 passed | 608 (phase 24) | green |
| Agent eval: recorded runs that pass | 68/139 on 27 tasks | the same | |
| Pipes for waste of the villa | 42 m, 14 m of them stacks | 28 m | |

## New decisions
- D-232: how stacks are sized and where they go

## Risks and open questions
- Sizes of stacks are as handbooks quote EN 12056-2, the standard was not read → a first guess, no sign-off (D-009)
- Offsets of a stack are not possible: a shaft goes straight → W0593 says where one is needed
- No live run in this period: whether agents use the diagrams is seen at the phase end

## Next
- 04 pipes in pictures, 05 finishes from an IFC, 06 phase end with live runs
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
