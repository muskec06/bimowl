# bimowl progress report — 2027-01-01 — phase 45 phase end

## Summary
Phase 45 is done: a house of timber is sized, drawn, counted and warmed like one of concrete, and the gallery has one. The most
important finding: with the checks there, both models met the same limits of CO2 and money with timber one could build, in 15 and
17 calls; before, one needed 41 and the other put 40 mm of timber under three floors without a word from bimowl.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 45/00 to 03a | 8f6324c, dc13218, 90fde48, dd7deae | see the interim report: what carries, sizes, grain on plans |
| 45/03b | 515d285 | massive timber carries beside posts too; glued timber is timber everywhere; trees before a shot (W0635) |
| 45/03c | 2ddef39 | examples/timber-house; it found a loss of 86 kN in the analytical model under roofs on a level of their own, mended |
| 45/04 | 3bd87a4 | the runs below |

## The live task `carbon-less` (30 calls allowed, limits 90 kg/m2 and 4.3 M TRY)
| Model | Calls, before → now | kg CO2 a m2, 149.5 at the start | Cost | Heating, 176,156 kWh at the start | Result |
| --- | --- | --- | --- | --- | --- |
| Opus | 41 → 15 | 88.8 | 4.30 M | 40,094 | passes |
| Sonnet | 10 → 17 | 89.1 | 4.25 M | 49,740 | passes |

One run each, made up values: a direction, no statistics.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 879 passed / clean | 878 | green |
| `carbon-less` | 2 of 2 new runs | 0 of 2 by today's checks | both |

## Decisions, risks
- D-334 (massive timber carries beside columns), D-335 (phase 46)
- Studs of light walls are in no quantity, so cost and CO2 of such walls are too low in silence: first step of phase 46
- Rules of thumb are our own derivation, no vibration, wind or fire of timber

## Next
- Phase 46, facades, stairs and gardens one can show. Chosen by the agent; the user may put another first
- Needed from the user: what docs/NEEDED.md lists, above all EN 1995-1-1 and kg of CO2 of materials with their source
