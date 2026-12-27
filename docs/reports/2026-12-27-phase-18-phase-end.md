# bimowl progress report — 2026-12-27 — phase 18 phase end

## Summary
Phase 18 is done: doors and stairs one can use, sheets in the model's language, what changed between two issues, work on standing
buildings, 20,081 elements from 149 lines, terraces with walls that hold earth. Four live runs: three pass, one by Opus is a call over the limit.
Their plans are the best so far, three of four usable; the fourth cannot be reached from the street, and no check says so. That comes first now.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 07-phase-end | with this report | tasks standing-new and slope-new, four live runs, plan of phase 19 (steps 01–06: the two interim reports) |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | holds for the first time measured: flats-40, 20,081 elements, 1.06 s |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 66/108 runs pass on 22 tasks |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 450 passed, all script checks ok | 421 (phase 17) | green |
| Live runs passing: standing-new; slope-new | Opus 1/1, 0/1; Sonnet 1/1, 1/1 | — | — |
| … of them usable by their plans | 3 of 4 (all but Sonnet, slope-new) | 1 of 4 | 4 of 4 |
| Calls | Opus 24, 31; Sonnet 24, 25 | Opus 36, 46 (other tasks) | fewer |

## New decisions
- D-179 to D-186: see the interim reports; D-187: what phase 19 is

## Risks and open questions
- Runs count as passed that a person would send back → phase-19/01
- A first start of the four runs met no program (our mistake) and was thrown away; it is not in the table

## Next
- phase 19: 01 a way to every door, 02 doors where one means them, 03 steps of terraces, 04 walls of a room, 05 works all round, 06 large models
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 19 if wanted
