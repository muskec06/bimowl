# bimowl progress report — 2026-12-28 — phase 20 phase end

## Summary
Phase 20 is done: agents say things once and see what they have drawn, plans with gardens can be read, kitchens and baths have sheets a
fitter can work by, works on standing buildings are told in full, flights have guards, `check` of a tower takes half the time. In four new
live runs every plan is usable; models are right after a third of the calls less than in phase 19, but the calls spent on looking keep three of the four over their limit.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 06a quick checks | 33aba5f | tower-30 0.77 → 0.42 s, the page answers an edit in 1.3–1.5 s; goals 0.3 and 1 s missed |
| 06b guards of flights | 50f7d08 | `stair … railing R11`: guards that climb, in every output; W0577 names open flights; all examples lacked them |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | holds: flats-40, 20,243 elements, 1.19 s |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 61/118 runs pass on 24 tasks |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 508 passed, all script checks ok | 470 (phase 19) | green |
| Calls, fitter-new | Opus 51, Sonnet 34 | 66, 41 | 25 |
| … after which the model was clean for good | 38, 26 | 61, 38 | fewer |
| storey-new (first time) | Opus 39 (clean after 27), Sonnet 22 (after 15), passes | — | 25 |

## New decisions
- D-204, D-205; D-196 to D-203 in the interim reports; D-206: what phase 21 is

## Risks and open questions
- Agents look at everything twice, and one wrong word is answered five times → phase-21/01
- Nothing says whether a house is insulated, which every permit in Turkey asks for → phase-21/04

## Next
- phase 21: 01 one answer, 02 plans left over, 03 edges and points, 04 a house one can heat, 05 ground in the IFC
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 21 if wanted
