# bimowl progress report — 2026-12-30 — phase 30 phase end
## Summary
Phase 30 is done: one answer to what hangs over a room, a plan of ceilings, ceilings with a lower edge along all walls or one, with light in it, in 3D, pictures, sections, IFC and back, takeoff.
The program now proposes the strip of ceiling along one wall that hides a pipe and keeps the room high.
On the new task Opus did all that was asked, in 51 calls instead of 25; Sonnet was stopped after 293 calls: it tried about 50 layouts of one shower room by hand. On `house-air` Opus passed for the first time (25 calls, clean after 18); Sonnet needed 43, with ducts written by hand that are not shown to leave over the roof.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04b light and pictures | 2556b79 | `cove`: a line of light behind the lip of a border; the villa has one |
| 04c a strip that hides | f32dccf | `border north 600 drop 300`, proposed by `check`, `show` and the hints |
| 05 phase end | 74731b1 | task `house-ceilings`, four live runs, lights in the middle of what is high, plan of phase 31 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 73/167 runs pass on 31 tasks; one of four of this phase stays within 25 calls |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 682 passed | 668 (phase 29) | green |
| house-ceilings (new): clean after | Opus 42 calls, Sonnet never | — | 25 calls in all |
| house-air: clean after | Opus 18, Sonnet 43 | 31, 30 | 25 calls in all |

## New decisions
- D-251 to D-254: a crate for what hangs over rooms, how a border is measured, a strip on one side, what phase 31 is

## Risks and open questions
- One run for each figure: a direction, no average.
- Nothing helps an agent to arrange a wet room around its shaft → 31/01.
- Ducts are not led lower in 3D and IFC, though the drop counts with that; engineering stays with an engineer (D-009).

## Next
- Phase 31, light: 01 what the runs met, 02 how much light a room has, 03 lamps in rows, 04 lamps one knows
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 31 if wanted
