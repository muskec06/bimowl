# bimowl progress report — 2026-12-25 — phase 13 interim 3

## Summary
The tool now says how many people wait for the lifts, and the three towers were rebuilt because of it: tower-30 carried 2 % of its
people in five minutes with 4 cars and carries 11.7 % with 20. Floors can stand half a storey apart and walls can lean.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04e-people-and-stairs | 05587a9 | persons by level, lift traffic on a morning, stair rules by the number of storeys |
| 04f-towers-with-enough-lifts | 0eb2e81 | groups for low and high floors; a second stair in both smaller towers |
| 05a-split-levels | 73af298 | `level … part east`: half storeys as levels of a part, a house on a slope |
| 05b-leaning-walls | 2b4358a | `wall … lean 450 out`: straight, mitred and conical walls; the museum is written with it |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 330 passed | 322 | green |
| tower-30: source lines / elements | 149 / 5,947 | 141 / 5,218 | <150 / ~20,000 |
| Agent eval: runs passed | 43 of 62 (recorded runs, no new ones) | 43 of 62 | — |
| Share of people up in 5 minutes, worst tower | 11.7 % | 2.0 % | ~12 % |

## New decisions
- D-142 persons and lift traffic are an estimate by hand formulas; D-143 the worst served floors count; D-144 half storeys are levels of a part; D-145 a leaning wall has a foot and a head outline

## Risks and open questions
- The traffic is a round-trip estimate, no simulation; a lift planner has the last word
- podium-tower lost office area and parking places to its second core, its brief was changed with it
- Leaning walls take no windows yet

## Next
- 06 foundations with first sizes, 07 phase end and the plan of the next phase
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024 and Revit trials
