# bimowl progress report — 2027-01-01 — phase 42 interim 2

## Summary
What ended the way on wheels can now be mended in one line and drawn: ramps for people at the door and between floors,
bays for chairs with the metres to the lift, and a sheet of the ways. The most important finding: one line with a `ramp` at the
front door takes podium-tower from 0 to 76 of 76 rooms and residential-6 from 0 to 43 of 43.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 42/03a | HASH147 | `site paving … ramp south`: 8 %, a landing after 500 mm of height, a guard as handrail; `rule ramp … for people` |
| 42/03b | HASH148 | `ramp … for people` between floors with its landings in body, plan, section, guard, IFC and back |
| 42/04 | HASH149 | W0631: how many bays have room for a chair, how wide, how far from a lift; lifts too small for a chair |
| 42/05 | HASH150 | `draw --access`: ways, circles, bays and crosses on rooms not reached, in en, tr and de |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 857 passed / clean | 852 | green |
| podium-tower, residential-6: rooms and homes reached on wheels | 76 of 76, 43 of 43 | 0, 0 | all |
| podium-tower: bays for a chair, way to the lift | 4, 6.3 to 10.2 m | 0 | told |
| Agent eval: success rate | no new runs | 92 of 207 | – |

## New decisions
- D-322: a slope for people is a way of its own, beside `drive`; landings are never placed by hand
- D-323: a bay for a chair is one wide enough, no kind of its own

## Risks and open questions
- All numbers are still bimowl's own → TS 9111 on docs/NEEDED.md, now with doors, ramps and turning
- Seven examples still have a step at the door → a line each, when their goldens change anyway
- A ramp at the door that turns back on itself needs two pavings; a second, lower handrail is not drawn

## Next
- 42/06: a live task by two models (`access-new`), the report of the phase, a proposal for the next
- Needed from the user: the text on access (TS 9111), when it suits
