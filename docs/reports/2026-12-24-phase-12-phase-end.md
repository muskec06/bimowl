# bimowl progress report — 2026-12-24 — phase 12 phase end

## Summary
Phase 12 is done: rooms with furniture and coloured plans, evening pictures, bimowl in the browser, a gallery of eleven buildings and the
documents on one public address, packages for three systems, limits of Turkish regulations with their articles. The most important
finding came last: in all seven examples with stairs these miss the limits (five far too steep, two with steps too long), because the
language knows only one straight flight.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 06-release | 58121d7 | version 0.1.0, packages, change log, licences of others; nothing published |
| 07-packs | a86ae04 | `rules tr`, W0547, docs/RULES.md with what is judged and what is not |
| 08-phase-end | 48766ea | this report, the plan of phase 13 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | holds: 21,514 elements in 0.30 s (a plain frame); tower-30 has 5,020, 0.11 s |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | holds: docs/EVALS.md; 43 of 62 recorded runs pass, reference runs included |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 311 passed, all script checks ok | 306 | green |
| Rules of a country | 1 pack | 0 | — |

## New decisions
- D-135: packages from CI, no release without the owner; D-136: limits as a pack with articles; D-137: phase 13

## Risks and open questions
- Windows failed one test in its first run (a closed pipe); repaired in 977ac23, second run not finished when this was written
- The regulations change; docs/RULES.md carries the date of reading

## Next
- phase 13: 01 stairs with landings, 02 an example by the rules, 03 ways to an exit, 04 a wing at an angle
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024 and Revit trials; other order of phase 13 if wanted
