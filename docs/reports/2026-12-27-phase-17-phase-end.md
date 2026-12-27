# bimowl progress report — 2026-12-27 — phase 17 phase end

## Summary
Phase 17 is done: a building is measured against its plot, handed over as one numbered set with lists, stands on ground that falls, and
is shown to buyers with price and sun. All four live runs passed, for the first time; but their plans show that three of the four
buildings cannot be used: stairs with a wall before the first step, a door under a landing. No check says so yet; that comes first now.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 07-phase-end | with this report | task plot-new, four live runs, plan of phase 18 (steps 01–06: the two interim reports) |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | tower-30 in under 0.2 s; it has 6,030 elements, not 20,000 → phase-18/05 |
| source under 150 lines, typical floor in one edit | holds: tower-30 has 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 67/100 runs pass on 20 tasks |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 421 passed, all script checks ok | 394 (phase 16) | green |
| Live runs passing: plot-new; homes-new | Haiku 1/1, 1/1; Sonnet 1/1, 1/1 | —; 1/1, 0/1 | — |
| … of them usable by their plans | 1 of 4 (Sonnet, homes-new) | not counted | 4 of 4 |
| Calls, homes-new | Haiku 19, Sonnet 19 | 18, 17 | fewer |

## New decisions
- D-171 to D-177: see the interim reports; D-178: what phase 18 is

## Risks and open questions
- Success rates in README count what the checks see, so they are too high until phase-18/01 → said in docs/EVALS.md
- One `binaries` run found no macOS machine at GitHub; the next push runs it again

## Next
- phase 18: 01 doors and stairs one can use, 02 sheets in Turkish, 03 what changed, 04 standing buildings, 05 20,000 elements, 06 walls that hold earth
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 18 if wanted
