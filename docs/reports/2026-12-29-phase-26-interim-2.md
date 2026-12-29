# bimowl progress report — 2026-12-29 — phase 26 interim 2

## Summary
Waste keeps clear of beams and finds its way down past a room under it, a render shows a house with its pipes, and furniture under a roof stands where one can use it.
Eight of nine steps are done; the phase end with live runs is left.
The most useful finding: Blender runs in the container after all, so pictures can be looked at before CI makes them.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 03a pipes and beams | d6f0ed7 | waste goes round a beam where it can, W0594 where it must cross one |
| 03b stacks that move aside | 3f09d2c | a stack over a room goes on in the next shaft that goes lower |
| 04 pipes in renders | 3c6b229 | `render --services`: the building seen through, pipes and radiators in the colours of the plans |
| 05 rooms under a roof | 3c6b229 | W0595 for pieces too low to use; `furnish` says why a piece was left out |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 635 passed | 631 | green |
| Agent eval: recorded runs that pass | 69/144 on 28 tasks | the same | |
| Render of the pipes of examples/villa, 1600 px, 4 cores | 74 s | none | |

## New decisions
- D-236: a stack goes on in the next shaft without a word for it; D-237: `render --services` has a script of its own; D-238: heights under a slope

## Risks and open questions
- 1800 mm to stand and 1300 to sit are our own guess → a `rule` for them if someone needs other values
- A stack that moves aside has no second vent at the bend; what a code asks there was not read (D-009)

## Next
- 06 phase end: live runs of `refit-pipes` and one other, report, plan of phase 27
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
