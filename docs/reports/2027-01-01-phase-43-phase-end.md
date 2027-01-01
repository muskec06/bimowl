# bimowl progress report — 2027-01-01 — phase 43 phase end

## Summary
Phase 43 is done: a room tells what part of the light outside comes to its tables, when the sun shines in, and what daylight
saves of its lamps; rules ask for it, a plan shows it in curves. The most important finding: two models designed a school by
daylight in 5 and 7 calls, and both guessed where the `gap` of a neighbour counts from, one of them wrongly.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 43/00 to 03 | 5f3c329, 545d5ae, HASH154, HASH155 | see the interim report: daylight, light thrown back, hours of sun (W0005, W0632, W0633) |
| 43/04 | HASH156 | `draw --level L00 --day` in curves, `build --glb --day` in colours, in en, tr and de |
| 43/05 | HASH157 | `light --year`: kWh of the lamps and what daylight saves |
| 43/06 | HASH158 | the runs below, topics that say what they guessed |

## The live task `daylight-new` (35 calls allowed)
| Model | Calls | Right after | Studios, half of them has | Lamps, kWh a year | Saved |
| --- | --- | --- | --- | --- | --- |
| Opus | 5 | 4 | 7.7 and 8.3 % | 3285 | 84 % |
| Sonnet | 7 | 7 | 5.8 and 6.4 % | 1139 | 81 % |

One run each: a direction, no statistics. Sonnet's neighbour stands 3 m farther than asked, as it took the gap from the axes;
no check can see that. The kWh differ because Opus hung lamps for 300 lx and Sonnet fewer.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 868 passed / clean | 857 | green |
| Mean daylight against Radiance, four rooms | 1, 2, 5 and 10 % apart | not told | told |

## Decisions, risks
- D-325 to D-329. What lamps save is a first estimate: middling days, a room on or off, no blinds
- The disk of the session was full once and stopped a landing; build folders go before each from now on

## Next
- Phase 44, carbon one can count: a book of values like that of prices, a year's share, two ways to build side by side.
  Chosen by the agent (D-329); the user may put another first
- Needed from the user: what docs/NEEDED.md lists; for phase 44 values of materials with their source (EPD) would help
