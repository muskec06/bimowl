# bimowl progress report — 2026-12-29 — phase 29 interim

## Summary
`bimowl air` tells which rooms have neither a window nor a shaft for air, finds the ducts out of them and up the shaft, and sizes them; sheets, takeoff, cost, 3D and IFC have them.
Four of six steps are done; works, the riser diagram and the end of the phase are left.
The most useful finding: `rules tr` named the ten inner baths of our own example residential-6, which had no air at all since phase 13.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what the runs met | 17a1d05 | `rule circuit cable max` (W0597), circuits told at the end of a test |
| 02 rooms without air | 1826cd3 | crate `bimowl-air`, `rule room window` and `extract`, W0598, both rule packs |
| 03 ways of extract | f16d485 | round ducts through walls or over doors to the shaft and over the roof, W0599 |
| 04a sheets, IFC, quantities | ff9188e | found ducts are drawn, priced and handed on; the round trip finds the same ones |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 665 passed | 658 | green |
| Agent eval: recorded runs that pass | 71/157 on 29 tasks | 71/157 | |
| Ducts of `flats-40` on a storey (8 baths) | 73.7 m, over doors only 117.5 m | none | |
| Round trip of residential-6, ducts | 0.000 % in length and surface | none | 0.5 % |

## New decisions
- D-249: a room is judged for its air only where a rule or a pack asks

## Risks and open questions
- Sizes by speed alone, no pressure, fire dampers or beams → an engineer's (D-009)
- One shaft of 900 mm is too narrow for 312 baths at 3 m/s → W0599 says so, the fixture keeps no rule

## Next
- 04b ducts of works and the riser diagram, 05 live runs and phase end
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
