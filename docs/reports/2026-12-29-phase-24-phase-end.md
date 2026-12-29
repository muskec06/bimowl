# bimowl progress report — 2026-12-29 — phase 24 phase end

## Summary
Phase 24 is done: walls close their corners under a roof, names on plans stand free, and cold, hot and waste water find their pipes from a meter, a boiler and a shaft.
`attic-new` got shorter again (Opus 29 calls until clean, 35 before; Sonnet 28, 33 before). A new task, pipes for a finished house, passes with Sonnet at once. The worst finding: a command passes over an option it does not know. Phase 25 begins with that.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04 waste pipes | 4202ac8 | to the next shaft under the slab, with a fall that fits |
| 05a services in works | 17a4d1d | what goes, stays and is new is counted, priced and in the IFC |
| 05b services from an IFC | b7dc15c | sockets, lights and products come back |
| 06 phase end | HASH246 | four live runs, plan of phase 25 |

## Acceptance (docs/PROJECT.md §7)
| Criterion | State |
| --- | --- |
| tower of about 20,000 elements to IFC in under 2 s | not measured again this phase (1.6 s in phase 21) |
| source under 150 lines, typical floor in one edit | holds: 149 lines |
| IFC opens in Revit and in one open viewer | **half**: IfcOpenShell in CI and our own reader; Revit never tried (owner) |
| quantities agree with the IFC within 0.5 % | holds, checked in CI |
| a brief passes in a bounded number of calls, tokens from a script | docs/EVALS.md: 68/139 runs pass on 27 tasks; one of four of this phase passes |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 608 passed | 592 (phase 23) | green |
| attic-new: clean after | Opus 29, Sonnet 28 calls | 35, 33 | 25 calls in all |
| house-pipes: clean after | Opus 28, Sonnet 17 calls | new | 25 calls in all |
| Calls in all | attic 42, 38; pipes 34, 22 | attic 43, 50 | 25 |

## New decisions
- D-230 points of an IFC are worked out from their boxes; D-231 what phase 25 is

## Risks and open questions
- One run for each figure: a direction, no average. Sizes of water and waste pipes rest on usual tables, the standards themselves were not read.

## Next
- Phase 25: 01a, 01b what the runs met, 02 riser diagrams, 03 stacks and vents, 04 pipes in pictures, 05 finishes from an IFC
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials; another order of phase 25 if wanted
