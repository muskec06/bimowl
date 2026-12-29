# bimowl progress report — 2026-12-29 — phase 23 phase end

## Summary
Phase 23 is done: elevations hide what is behind, plans and coats of attics are right, furniture comes back from an IFC, and radiators get their pipes from one word.
`attic-new` got much shorter (Opus 35 calls until clean, 57 before; Sonnet 33, 65 before) and all four plans can be used, but no run stays within 25 calls.
The worst finding is ours again: a wall that follows the roof and one that does not leave their corner open. Phase 24 begins with that.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 06 phase end | HASH236 | four live runs, plan of phase 24 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 66/134 runs pass on 26 tasks; the four of this phase do not |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 592 passed | 561 (phase 22) | green |
| attic-new: clean for good after | Opus 35, Sonnet 33 calls | 57, 65 | 25 calls in all |
| warm-new: clean for good after | Opus 47, Sonnet 25 calls | 36, 40 | 25 calls in all |
| Calls in all | attic 43, 50; warm 52, 29 | 65, 70; 40, 44 | 25 |

## New decisions
- D-226 what phase 24 is

## Risks and open questions
- One run for each figure: a direction, no average; warm-new got longer for Opus, which mended furniture it saw only on the plan
- main was red in CI twice during 05: the local checks had no example with a boiler → villa is in those lists now

## Next
- Phase 24: 01 corners, 02 what the runs met and names on plans, 03 water, 04 waste, 05 the rest of services
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 24 if wanted
