# bimowl progress report — 2026-12-27 — phase 19 phase end

## Summary
Phase 19 is done: a way to every door, doors where one means them, steps and drives of terraces with their price, the walls of a room as
sheets, works in all drawings and on the page, 20,081 elements on the page. Four live runs: for the first time every plan is usable as it is. Two pass; the two that fail do so for their number of calls alone. Fewer rounds come first in phase 20.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 07-phase-end | with this report | task fitter-new, four live runs, plan of phase 20 (steps 01–06: the two interim reports) |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | holds: flats-40, 20,081 elements |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI, terraces too |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 64/113 runs pass on 23 tasks |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 470 passed, all script checks ok | 450 (phase 18) | green |
| Live runs passing: slope-new; fitter-new | Opus 1/1, 0/1; Sonnet 1/1, 0/1 | slope-new, by today's checks: 0/1, 0/1 | — |
| … of them usable by their plans | 4 of 4 | 3 of 4 | 4 of 4 |
| Calls | Opus 27, 66; Sonnet 21, 41 | slope-new: 31, 25 | fewer |

## New decisions
- D-188 to D-195: see the interim reports; D-196: what phase 20 is

## Risks and open questions
- Agents cannot look at a drawing: Opus read 15 SVG files as text → phase-20/02. Both models wrote `washing-machine`; a table with two chairs took Opus five rounds → phase-20/01
- Plans with a garden: texts and sizes lie on axis bubbles and terrace walls → phase-20/03
- `slope-new` wanted its guard on the terrace listed first; that was a fault of the task and is mended

## Next
- phase 20: 01 say it once, 02 see what one has drawn, 03 plans with gardens, 04 sheets for fitters, 05 works to the end, 06 guards and quick checks
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 20 if wanted
