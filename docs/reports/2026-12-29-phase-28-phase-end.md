# bimowl progress report — 2026-12-29 — phase 28 phase end
## Summary
Phase 28 is done: the sockets, switches and lights of a model hang on circuits from a board, with metres of cable, a plan and a board diagram for the electrician, circuits in the IFC and a part of `works` for them.
The four live runs did all that was asked, but none stays within 25 calls: they look at every plan and every list again after each change.
The worst finding: Sonnet wrote 31 layouts of one bath by hand to find the least waste seen in the room below; no command tells it (29/01).

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 03 ways of cables | be81cd0 | metres by circuit along walls and over doors, in `circuits`, `qto` and `cost` |
| 04 sheets for the electrician | ed2d194 | `draw --power` and `draw --boards`, in the set where a board is written |
| 05 circuits in IFC and works | 4ba3434 | IfcDistributionCircuit for each circuit; `works` says what is new and what is gone |
| 06 phase end | 8bae22c | task `house-power`, four live runs, plan of phase 29 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 71/157 runs pass on 29 tasks; none of four of this phase stays within 25 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 656 passed | 644 (phase 27) | green |
| house-power (new): clean after | Opus 32, Sonnet 30 calls | — | 25 calls in all |
| refit-pipes: clean after | Opus 18, Sonnet 112 calls | 21, 13 | 25 calls in all |

## New decisions
- D-245 ways of cables, D-246 sheets only where a board is written, D-247 what stands for an electrician, D-248 what phase 29 is

## Risks and open questions
- One run for each figure: a direction, no average. Sonnet's 13 and 112 calls on one task show how far they spread.
- A commit of 28/03 failed the GLB check (cables have no body); found before it reached main, mended in the next commit.

## Next
- Phase 29, air: 01 what the runs met, 02 air of rooms, 03 ways of extract, 04 sheets, IFC and works
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 29 if wanted
