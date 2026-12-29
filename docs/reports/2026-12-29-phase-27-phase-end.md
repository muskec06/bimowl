# bimowl progress report — 2026-12-29 — phase 27 phase end

## Summary
Phase 27 is done: waste in sight is told at once, works keep the pipes that stand, radiators are sized, and pipes in a floor no longer run through each other.
All four live runs got clean sooner than those before them: Sonnet after 13 calls on `refit-pipes` (105 before), after 18 on `house-pipes` (48 before).
The worst finding: water pipes ran along the face of a wall in one line with the heating. They have lines of their own now; the villa has 3 % more pipe for it.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 05 phase end | 8746347 | four live runs, water beside the heating, small things of 28/01, plan of phase 28 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 70/152 runs pass on 28 tasks; one of four of this phase stays within 25 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 644 passed | 635 (phase 26) | green |
| refit-pipes: clean after | Opus 21, Sonnet 13 calls | 28, 105 | 25 calls in all |
| house-pipes: clean after | Opus 26, Sonnet 18 calls | 34, 48 | 25 calls in all |

## New decisions
- D-242: what phase 28 is

## Risks and open questions
- One run for each figure: a direction, no average. The Sonnet run of `refit-pipes` hung in a command of its own and was told so from outside.
- Crossings can reach the core of a slab (132 mm in one refit, 70 there) → `heat --pipes` says which screed would do

## Next
- Phase 28, electricity: 01 the rest of what the runs met, 02 circuits from a board, 03 ways of cables, 04 sheets, 05 IFC and works
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 28 if wanted
