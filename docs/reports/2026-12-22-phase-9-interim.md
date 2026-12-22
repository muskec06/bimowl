# bimowl progress report — 2026-12-22 — phase 9 interim

## Summary
The structure of a model can now be followed: what stands on what, how many kN reach each foot,
which members look far too slim or thick, and a file an engineer can start from. The main finding
came from our own example: the lower columns of tower-30 carried 32 N/mm2 from own weight alone.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-9/01-load-path | eb7f671 | `structure`: columns, walls, beam ends and slabs, one finding per missing support. |
| phase-9/02-tributary-areas | 046152b | `load` lines and own weight, summed down to every foot. |
| phase-9/03-pre-sizing | 2e44bb3 | `rule` lines with defaults, W0518 slim and W0519 thick, briefs can ask for none. |
| phase-9/04-analytical-model | PENDING904 | `build --analytical`: IFC4 structural model and CSV tables. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 164 passed + readme, evals, roundtrip, ifc, analytical, foreign, xlsx, ids, dxf, glb | 147 passed | green |
| tower-30: source lines / elements / resolve time | 149 / 5,016 / 12 ms | 148 / 5,016 / 11 ms | <150 / ~20,000 / <2 s |
| tower-30: cost after the column change | TRY 272.1 M | TRY 264.7 M | <= 320 M (brief) |
| tower-30 analytical model | 2,042 nodes, 3,948 members, 345 surfaces, 997 MN | – | take-down total |
| Agent eval: recorded runs passing | 21/21 on 7 tasks | 21/21 on 7 | – |
| Agent prompt | ~1,954 tokens (estimated) | ~1,898 | 2,500 |

## New decisions
- D-070 to D-072: load path rules, take-down to the nearest support, no GPU machine.
- D-073: pre-sizing rules as `max`/`min` lines; defaults for concrete only.
- D-074: the analytical model is checked by IfcOpenShell in CI, not by PyNite.

## Risks and open questions
- Rules of thumb and vertical loads only: no wind, no earthquake. A clean `check` is no proof.
- PyNite needs matplotlib, whose licence is not on our list. Run once by hand, it solved all three
  examples (surfaces as stiff arms) with reactions equal to the own weight. It is not in CI.
- The analytical IFC has not been opened in an engineer's program; the CSV tables are the fallback.
- No live agent has used `structure` or `rule` yet (step 05).

## Next
- phase-9/05-structure-eval, 06-phase-10-plan.
- Needed from the user: none. Still open, not blocking: paid AI image enhancement or none.
