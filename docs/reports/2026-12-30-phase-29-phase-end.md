# bimowl progress report — 2026-12-30 — phase 29 phase end
## Summary
Phase 29 is done: rooms without air are named, extract air finds its way to a shaft and over the roof with its sizes, on plans, riser diagrams, in the IFC, quantities, cost, 3D and works.
The four live runs did all that was asked, none within 25 calls: clean after 27 to 34, then more looks at lists and plans.
The worst finding was our own: `bimowl air` gave a bath without a window the window of the bedroom next to it, so its warning stayed out. Mended, with a test.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04b ducts of works | de7393a | ducts that stand, go and are new are told apart; a riser diagram for extract |
| 05 phase end | 1caeec8 | task `house-air`, four live runs, a window belongs to its own room, plan of phase 30 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 72/162 runs pass on 30 tasks; none of four of this phase stays within 25 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 668 passed | 656 (phase 28) | green |
| house-air (new): clean after | Opus 31, Sonnet 30 calls | — | 25 calls in all |
| house-pipes: clean after | Opus 27, Sonnet 34 calls | 26, 18 | 25 calls in all |

## New decisions
- D-249 when a room has air, D-250 what phase 30 is

## Risks and open questions
- One run for each figure: a direction, no average.
- Ducts lie half in the walls they follow (30/01). No fan, grille, damper, pressure or air coming in; ducts are not checked against beams.
- The macOS job of CI got no machine in three of the last pushes (GitHub's capacity); the last one that ran passed.

## Next
- Phase 30, ceilings: 01 what the runs met, 02 what hangs over a room, 03 the plan of ceilings, 04 ceilings one shows
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 30 if wanted
