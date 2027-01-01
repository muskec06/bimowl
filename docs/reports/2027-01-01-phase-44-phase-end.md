# bimowl progress report — 2027-01-01 — phase 44 phase end

## Summary
Phase 44 is done: kg of CO2 of what is built and of what a year takes, from values in the user's own book; two ways to build
side by side; a limit in a brief and a sheet with bars. The most important finding: both models that had to bring CO2 down took
timber, and bimowl let it pass unchecked. It sizes neither floors nor walls of timber and does not say so; phase 45 does.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 44/00 to 03 | 2d34a73, 9d65118, 9cb154e, 6923e70 | see the interim report: hints, the book, years, `compare --swap` |
| 44/04 | 26dafbc | `require carbon <= 400 kg/m2`, what the book has no value for is named, `draw --carbon` |
| 44/05 | eba17e6 | the runs below |

## The live task `carbon-less` (30 calls allowed)
| Model | Calls | Right after | kg CO2 a m2, 149.5 before | Cost, 2.52 M TRY before | Heating, 176,156 kWh before | Result |
| --- | --- | --- | --- | --- | --- | --- |
| Opus | 41 | 41 | 90.0 | 4.04 M | 45,490 | over the calls |
| Sonnet | 10 | 7 | 83.7 | 4.26 M | 39,140 | passes |

One run each, made up values: a direction, no statistics. Opus spent 22 calls on topics to learn which walls carry and then kept
masonry; Sonnet put 40 mm of timber under three floors. The one that failed the count has the sounder house.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 874 passed / clean | 874 | green |
| `carbon-less` | 1 of 2 | new | both |

## Decisions, risks
- D-330, D-331. Until phase 45, `structure warnings = 0` proves nothing for a house of timber
- No cooling, hot water, repairs or end of life in the sum of years

## Next
- Phase 45, timber one can build. Chosen by the agent (D-331); the user may put another first
- Needed from the user: what docs/NEEDED.md lists; new there: kg of CO2 of materials with their source, EN 1995-1-1
