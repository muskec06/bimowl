# bimowl progress report — 2026-12-28 — phase 22 phase end

## Summary
Phase 22 is done: roofs have dormers, gutters and rooms under them, heat is counted by room and held against radiators, and looks come back from an IFC.
The live runs did not get shorter: `warm-new` took more calls than in phase 21, and the new house under a pitched roof is far over its limit. Its worst
finding is ours: elevations of pitched roofs showed the inner walls through the roof. Phase 23 begins with that.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 05b radiators | 9bfbf40 | a radiator with watts, under a window by name; W0583 when a room has too little |
| 05c walls up to a roof | 9bfbf40 | walls between attic rooms reach the roof; W0584 door higher than its wall, W0585 wall through a roof |
| 06 phase end | HASH2206 | task `attic-new`, four live runs, plan of phase 23 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 66/130 runs pass on 26 tasks; the four of this phase do not |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 561 passed | 523 (phase 21) | green |
| warm-new: clean for good after | Opus 36, Sonnet 40 calls | 28, 15 | 25 calls in all |
| attic-new: clean for good after | Opus 57, Sonnet 65 calls | new | 25 calls in all |

## New decisions
- D-217 radiators, D-218 `under roof` over a storey, D-220 what phase 23 is

## Risks and open questions
- One run for each figure: a direction, no average; models look at more pictures and mend what no check tells, which costs calls and makes better plans

## Next
- Phase 23: 01 elevations, 02 what the runs met and plans of attics, 03 coats, 04 pieces from an IFC, 05 pipes for heating
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 23 if wanted
