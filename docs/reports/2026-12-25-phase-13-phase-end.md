# bimowl progress report — 2026-12-25 — phase 13 phase end

## Summary
Phase 13 is done: stairs with landings, regulations that the examples keep, ways out, wings at an angle, lifts for the people who work
there, half storeys, leaning walls and foundations. A model with these parts goes through drawings, quantities and IFC like any other.
The most important finding: Sonnet drew a bent building from its brief at the first attempt (6 calls); Haiku met the checks of both new
tasks too, but needed more calls than allowed. The next phase starts there.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 06-foundations | 8c277ad | pads, strips and rafts by what stands on them; pressure on the soil against the rule of the model |
| 07-phase-end | 4aaba29 | two new agent tasks with live runs, this report, the plan of phase 14 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (0.30 s at the end of phase 12); tower-30 has 5,948 elements |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI, footings included |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 47 of 68 recorded runs, reference runs included |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 332 passed, all script checks ok | 330 | green |
| Live runs passed (Haiku / Sonnet) | 13 of 26 / 18 of 26 | 13 of 24 / 16 of 24 | — |
| Raft of tower-30 | 4,657 m3, 491 kN/m2 | none | rule 500 (an example value) |

## New decisions
- D-146: footings belong to the level that stands on them, the soil limit has no default; D-147: order of phase 14

## Risks and open questions
- One run each per task and model: the new tasks show what happens, not how often
- The pressure is an even one: no moments, water, settlement or punching; an engineer sizes the foundation

## Next
- phase 14: 01 fewer round trips, 02 foundations in the examples, 03 rough loads of the services, 04 schedule
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024 and Revit trials; other order of phase 14 if wanted
