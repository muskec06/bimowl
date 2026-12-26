# bimowl progress report — 2026-12-26 — phase 16 phase end

## Summary
Phase 16 is done: agents size before they draw, footings lie at two depths, roofs and leaning walls take holes, plans show the garden.
Of four live runs two pass. The calls for a house of six homes fell (Sonnet 40, 33, now 17), but pictures showed mistakes no check had
named: columns left on the roof, no entrance, a hole for a skylight. One is a warning now, the rest is the first step of phase 17.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04-outside-on-plans | 71c5210 | garden on the ground-floor plan, `draw --site`, stairs from below in their well |
| 05-phase-end | with this report | task villa-new, four live runs, W0560, plan of phase 17 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | tower-30 in under 0.2 s; it has 6,030 elements, not 20,000 |
| source under 150 lines, typical floor in one edit | holds: tower-30 has 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 65/95 runs pass on 19 tasks |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 394 passed, all script checks ok; `binaries` passes again | 388 | green |
| Live runs: villa-new; homes-new again | Haiku 0/1, 1/1; Sonnet 1/1, 0/1 | —; 1/1, 0/1 | — |
| Calls, homes-new | Haiku 18, Sonnet 17 | 16, 33 | fewer |

## New decisions
- D-169: a plan keeps its scale and cuts the garden, the plot has a sheet of its own; D-170: what phase 17 is

## Risks and open questions
- A passing run is not yet a usable building: Haiku's passing house has no door to the street. Sonnet's run was clean when it ran and
  fails by the warning made because of it; where our own start model has
  the mistake (office-interior) it does not count

## Next
- phase 17: 01 what nobody warned of, 02 what the plot allows, 03 lists, 04 a set of drawings, 05 ground that falls, 06 left over from selling
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 17 if wanted
