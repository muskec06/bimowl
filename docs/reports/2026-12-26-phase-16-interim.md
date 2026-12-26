# bimowl progress report — 2026-12-26 — phase-16 interim

## Summary
Checks and shapes left over from earlier phases are being closed: buildings are sized before they are drawn, footings may lie
at two depths, roofs take skylights and leaning walls take doors and windows. The most important finding: agents went over a
budget by drawing up to three times the floor asked for, not by wrong prices; with a line that says so all four new runs stayed within it.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 size before shape | 4305848 | A cost over the budget is explained by floor; dark rooms behind a balcony are a warning |
| 02 depths and punching | 9fb110b | `deep` for footings, a check of slopes between footings, punching of slabs over columns |
| 03a holes in roofs | b751fd2 | Skylights and openings in falling and round roofs |
| 03b openings in leaning walls | 7a9b455 | Doors, windows and openings square to straight walls that lean |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 388 passed, all script checks ok | 378 | green |
| Agent eval: runs that pass | 62 of 90 on 18 tasks | see docs/EVALS.md | — |
| Leaning walls: volume against IfcOpenShell | 28.849 m3 both | — | equal |

## New decisions
- D-165: a cost over the budget is explained by floor area
- D-166: `deep` belongs to the footing; two footings at most 30 degrees apart; punching max 0.6 N/mm2 unfactored
- D-167: a skylight is a window at a point, lying in the roof
- D-168: a hole in a leaning wall is square to it, its height up the slant

## Risks and open questions
- The workflow `binaries` has not passed on recent pushes (no macOS runner was assigned when last looked into) → nothing is released from it yet; the user decides with docs/RELEASE.md
- `homes` counts no daylight from skylights → noted, no step yet
- Round leaning walls take no doors → out of scope, E0110 says so

## Next
- 04 the garden on plans, 05 phase end and plan of the next phase
- Needed from the user: none for these steps
