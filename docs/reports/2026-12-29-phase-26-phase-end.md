# bimowl progress report — 2026-12-29 — phase 26 phase end

## Summary
Phase 26 is done: works are priced by what is done, their pipes are seen in 3D, waste keeps clear of beams, and a render shows a house with its pipes.
The live runs are mixed. Opus was faster on `refit-pipes` (28 calls until clean, 33 before), Sonnet took 105 (48 before).
The worst finding: Sonnet tried over thirty baths so that no waste is seen in the living room. That house allows none, and no answer of ours says so.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 06 phase end | dfe16d7 | four live runs, plan of phase 27 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 69/148 runs pass on 28 tasks; none of four of this phase stays within 25 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 635 passed | 623 (phase 25) | green |
| refit-pipes: clean after | Opus 28, Sonnet 105 calls | 33, 48 | 25 calls in all |
| attic-new: clean after | Opus 39, Sonnet 40 calls | 29, 28 | 25 calls in all |

## New decisions
- D-239: what phase 27 is

## Risks and open questions
- One run for each figure: a direction, no average. `attic-new` got slower with both models; W0595 came up in neither report, so the cause is not known.
- Works still count pipes of a bath nobody touches as laid anew: about 5 of 12.7 m in one run → 27/02

## Next
- Phase 27: 01a waste in sight in one answer, 01b small things, 02 pipes that stand stay, 03 radiators, 04 crossings
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 27 if wanted
