# bimowl progress report — 2026-12-30 — phase 32 phase end

## Summary
Phase 32 is done: the program finds the place of a shaft for drains or air itself, boxes it in by one word, judges waste pipes along their way, and keeps lamps, beams and grilles apart, with a limit on watts.
All four live runs ended clean. On `refit-pipes` Opus stays within the 25 calls for the first time (23); on `house-ceilings` it needs 81 and Sonnet 98 instead of 3,953. The search for shafts is no longer what costs; the drops of ceilings are → phase-33/01.
Phase 33 is planned: lamps from files of makers, lux from place to place (D-259).

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04 lamps left over | 2d05cbe | `rule light watts max`, rows clear of beams, grilles beside lamps, a lamp too strong is told, lamps have a price |
| 05 phase end | 3cc05e0 | four live runs, steps of phase 33 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 75/176 runs pass on 32 tasks; one of the four live runs of this phase stays within 25 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 705 passed | 700 (interim) | green |
| refit-pipes: calls | Opus 23, Sonnet 39 | 21 to 28 (Opus), 112 (Sonnet) | 25 |
| house-ceilings: calls | Opus 81, Sonnet 98 | 97, 3,953 | 25 |

## New decisions
- D-265: the grille gives way to the lamp, not the lamp to the grille; too bright is a note, too many watts a warning

## Risks and open questions
- One run for each figure: a direction, no average.
- Lamps counted 0 in the cost until 04, though the docs told how to price them; no test had looked at the sum.
- The cost of works leaves out lamps, and ceilings without a word (phase-33/01).

## Next
- Phase 33: 01 what the runs met, 02 files of lamps, 03 lux from place to place, 04 curves and colours, 05 a lamp from a folder, 06 tried against others
- Needed from the user: 3 to 5 IES or LDT files of lamps (from 33/02 on, never put into the repository); AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
