# bimowl progress report — 2026-12-31 — phase 33 phase end

## Summary
Phase 33 is done: files of lamps (IES, LDT) make light from place to place, with curves, colours, glare and a list to order from, and one command lights a whole building from a folder of lamps by the rules of the model.
Held against Radiance the mean of a room differs by 1.1 % at most. The live task `office-lit` found a real mistake: a glare of 25.5 was told as 25.
Phase 34 (fire) is planned, and the text of the Turkish regulation of 27.11.2026 (in force on 1.1.2028) is read, with its numbers and articles.

## Completed steps (since the second interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 07a an office from a folder | bdf1c5c | one answer to how bright a room is; all rooms lit in one go; limits of glare; a new live task |
| 07b phase end | bcd8104 | steps and numbers of phase 34 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md; none of the four live runs of this phase stays within 25 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 727 passed | 705 (phase 32) | green |
| office-lit, Opus: calls | 38 | 79 before all rooms in one go | 25 |
| office-lit, Sonnet: calls | 35 | 93 | 25 |

## New decisions
- D-266 to D-269: own reader of files of lamps, light by patches, a lamp from a folder, Radiance only beside
- D-270: `light` and its rule go by places where all lamps have files; D-271: all rooms in one go by the rules

## Risks and open questions
- No file of a real maker was tried; ours are made from a formula.
- Glare was compared with no other program.

## Next
- Phase 34: 01 what lies between, 02 minutes of a type, 03 compartments, 04 ways out, 05 rules of the regulation
- Needed from the user: 3 to 5 IES or LDT files of lamps; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
