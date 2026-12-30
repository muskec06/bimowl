# bimowl progress report — 2026-12-30 — phase 31 phase end

## Summary
Phase 31 is done: the program tells how bright lamps make a room, hangs them in even rows for a brightness asked for, lists them to order, and shows them in 3D and in pictures by night, lit by their own lumens.
On the new task `house-light` Opus and Sonnet both met the whole brief, but in 101 and 61 calls instead of 25: no topic of `forms` told about lamps, and `over basin` hung a second lamp beside the one a basin has. Both are put right; whether that saves the calls is not measured.
On `house-ceilings` both ended clean for the first time, Opus after 97 calls, Sonnet after 3,953: a loop over 1,911 places for the fixtures of one shower room. That is a search the program should make → phase 32.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04a a list of lamps | 92a9fea | shapes of lamps on the plan of ceilings, `light --lamps`, kind `lamp` in the takeoff |
| 04b lamps one sees | 7bf05dc | bodies with a face that shines in 3D; a picture by night lit by the lamps of the model |
| 05 phase end | 3b2a2fa | task `house-light`, four live runs, `forms light`, no lamp of a row in the void of a stair, plan of phase 32 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 74/172 runs pass on 32 tasks; none of the four live runs of this phase stays within 25 calls |
## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 697 passed | 682 (phase 30) | green |
| house-light (new): calls, clean after | Opus 101, 93; Sonnet 61, 37 | — | 25 calls in all |
| house-ceilings: calls | Opus 97, Sonnet 3,953 (clean) | 51, 293 (stopped) | 25 calls in all |

## New decisions
- D-255 to D-257: rows are a count or a brightness, a lamp over a piece with a light of its own is that light, what phase 32 is

## Risks and open questions
- One run for each figure: a direction, no average. The loop of Sonnet is left out of its recorded run (11 MB); its count stands in the note.
- Both runs of `house-ceilings` changed the model outside the tools now and then, though the task forbids it; both said so.
- Mean lux only: glare, evenness, daylight are not looked at, and no number of what a room needs is ours (EN 12464-1 was not read; D-009).

## Next
- Phase 32, shafts one need not search: 01 what the runs met, 02 casings, 03 a place for a shaft, 04 lamps left over
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 32 if wanted
