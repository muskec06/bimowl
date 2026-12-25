# bimowl progress report — 2026-12-25 — phase 13 interim 2

## Summary
A building can have a wing at an angle with axes of its own, a school shows it, and lifts are now cars with doors instead of empty holes.
The most important finding came from the user's question about lifts: two examples of public or shared use, five and three storeys high, had
none, and nothing in the tool said so. It still does not say how many a building needs; that is the next step.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04a-turned-grid | b0b9852 | `grid x P..R every 6000 turned 30 at D/3`, everything placed by axes follows |
| 04b-wing-in-drawings | 58e04f9 | dimensions and sections along the wing |
| 04c-wing-example | b4da252 | a school with a wing, `rules tr` and a limit for the way out |
| 04d-lifts | 20669c3 | `shaft lift … cars 2 P13 doors east`: cars, landing doors, checks, IFC, cost |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 322 passed | 315 | green |
| tower-30: source lines / elements | 141 / 5,218 | 149 / 5,136 | <150 / ~20,000 |
| Agent eval: runs passed | 43 of 62 (recorded runs, no new ones) | 43 of 62 | — |
| Lifts in the examples | 13 cars in 6 examples | 0 (four empty shafts) | — |

## New decisions
- D-140: a part at an angle is a second set of axes; D-141: lifts are cars of a shaft line, their doors follow

## Risks and open questions
- Room round a car (400 and 350 mm over its size) is bimowl's own value; the sheet of a maker rules. Pit and head room are not modelled
- The price of a lift in examples/sample.prices is an example like the others there, whatever its stops
- The macOS job of the workflow `binaries` found no machine at GitHub twice and was cancelled; nothing to repair in the code

## Next
- 04e persons, lift traffic, stairs by storeys; 05 half storeys; 06 foundations
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024 and Revit trials
