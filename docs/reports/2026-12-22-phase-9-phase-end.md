# bimowl progress report — 2026-12-22 — phase 9 phase end

## Summary
Phase 9 is done: load path, take-down, pre-sizing warnings and an analytical model, all from the
same text model. Agents can repair a broken frame with it, but not yet economically: the frames
came out right, while only one of four live runs met the task's rules.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| phase-9/05-structure-eval | 0192eff | Eval task office-frame, four live runs; fixes to `edit`, `test`, hints and closed pipes. |
| phase-9/06-phase-10-plan | PENDING906 | Phase 10 (bridges) in six steps; this report. |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 167 passed + readme, evals, roundtrip, ifc, analytical, foreign, xlsx, ids, dxf, glb | 164 passed | green |
| tower-30: source lines / elements / resolve time | 149 / 5,016 / 12 ms | 149 / 5,016 / – | <150 / ~20,000 / <2 s |
| office-frame, live | Haiku 1/2, Sonnet 0/2; 14 to 21 calls, 77,884 to 85,304 tokens | – | 15 calls |
| Agent eval: recorded runs passing | 23/26 on 8 tasks | 21/21 on 7 | – |
| Agent prompt | ~2,018 tokens (estimated) | ~1,954 | 2,500 |

## Phase 9 against PROJECT.md §5 and §7
- §5: continuity, pre-sizing warnings and the analytical export exist; checked by IfcOpenShell in CI.
- §7: source length and round trip hold. tower-30 has 5,016 elements, not 20,000. Revit is untested.
- §7 "a bounded number of tool calls": not met on office-frame under its limit.

## New decisions
- D-075: failed live runs stay and count; limits are not moved after the first run.
- D-076: phase 10 starts with one final verdict, then bridges by what CI can test.

## Risks and open questions
- Two runs per model say little about a success rate.
- One Sonnet run edited its file outside the given tool; its record cannot be replayed.
- Vertical loads and rules of thumb only; no engineer's program has opened the analytical IFC.
- Revit, AutoCAD, Twinmotion, D5 and Lumion cannot be run here: bridges will be marked untested.

## Next
- phase-10/01-one-verdict, 02-renderer-export, 03-dwg-converter.
- Needed from the user: nothing now. Optional: a look at our IFC in Revit and DXF in AutoCAD.
