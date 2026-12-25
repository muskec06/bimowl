# bimowl progress report — 2026-12-25 — phase 15 phase end

## Summary
Phase 15 is done: from one model come homes with their areas, sun and price, coloured plans, PDF, a sales catalogue, presentation
boards and a page for a phone. In the live runs both models designed a house of six homes ready for sale; Haiku within the 30 calls
allowed, Sonnet in 40, which counts as failed. Both looked in vain for help on homes and boards; it exists now.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 09-choose-a-home | 02d97ae | one HTML file for a phone: 3D, filters, plan, areas and sun of each home |
| 10-phase-end | with this report | a new agent task, four live runs, whole buildings on boards, a licence permission for made pages |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase |
| source under 150 lines, typical floor in one edit | holds: tower-30 has 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 59/84 runs pass on 18 tasks |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 378 passed, all script checks ok | 344 | green |
| Live runs, homes-new; residential-sales again | Haiku 1/1, 1/1; Sonnet 0/1, 1/1 | —; 1/1, 1/1 | — |
| Calls, residential-sales | Haiku 11, Sonnet 18 | 15, 21 | fewer |

## New decisions
- D-163: the page is one file, what is sold stands beside the model; D-164: made pages may be published under any terms

## Risks and open questions
- The task does not see everything: Haiku's passing house has no brick outside and wooden doors without glass to its balconies
- One run for each task and model shows what happens, not how often. Two runs of Sonnet used other commands than allowed (recorded)
- The page of homes was tested in a browser of the size of a phone, never on a real one

## Next
- phase 16: 01 size before shape, 02 footings at two depths and punching, 03 holes in roofs, 04 the garden on plans
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
