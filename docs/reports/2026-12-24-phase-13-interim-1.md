# bimowl progress report — 2026-12-24 — phase 13 interim

## Summary
Stairs that turn on a landing are in the language and in all examples with several storeys, one example follows the Turkish planning
rules with nothing left to say against it, and the way from each room to a stair can be measured. The most important finding is about
our own routine: two pushes went to main with a red check, see risks.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01a-stairs-with-landings | e36fe18 | `stair within <region> from south turn right`, two flights and a landing |
| 01b-stairs-in-the-examples | 9aaadfa | the towers, the office and the house have such stairs |
| 02-examples-by-the-rules | 18bd8c2 | residential-6 carries `rules tr` and `check` finds nothing |
| 03-ways-out | ffec9e6 | `bimowl ways`, `rule room way max`, a warning for a stair without a door |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 315 passed | 311 | green |
| tower-30: source lines / elements / IFC | 149 / 5,136 / 0.11 s | 149 / 5,020 / 0.11 s | <150 / ~20,000 / <2 s |
| Agent eval: runs passed | 43 of 62 (recorded runs, no new ones) | 43 of 62 | — |
| Longest way, typical floor of tower-30 | 36.0 m, two stairs | — | — |

## New decisions
- D-138: stairs with a landing are placed by a region; D-139: ways are measured, the pack sets no limit

## Risks and open questions
- 9aaadfa and 18bd8c2 reached main while `check` was red: docs/EVALS.md was out of date (estimated tokens of the reference runs grew
  with the language card; no run changed its result). Repaired in 27ca68a; the push now stops unless the check ended with `check: ok`
- A length is no proof of an escape route: smoke, protected stairs and door widths are not looked at

## Next
- 04 a wing at an angle, 05 half storeys, 06 foundations
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024 and Revit trials
