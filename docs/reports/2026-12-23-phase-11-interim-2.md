# bimowl progress report — 2026-12-23 — phase 11 interim 2

## Summary
Ducts, pipes and trays are now judged, cut their own holes, and go to IFC and cost and back. The
owner found three faults in a rendered villa that no check had seen; they are rules now. The most
important finding: a picture shows mistakes that clean checks and passing tests do not.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 11/04a ceiling void | fb43871 | `check` says whether runs fit; clear height per level; sections show runs |
| 11/04b wall openings | d648758 | A run cuts its hole in a wall, with a sleeve if the type has one |
| 11/05a services in IFC | 3bc401b | Segments with axis, section, quantities and systems, read back by us |
| 11/05c members that fit | PENDINGHASH | Columns on nothing, slivers beside walls, beams far wider than columns |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 257 passed, all script checks ok | 249 (11/03b) | green |
| `check` on 19,866 elements | 2.4–2.5 s | 3.0–3.2 (11/03b) | – |
| Office: takeoff through IFC and back | 0.000 % off, runs included | runs left out | < 0.5 % |
| Agent evals (replayed) | 34 of 43 runs pass | the same | – |

## New decisions
- D-104 clear height without beams; D-105 holes for runs are derived; D-106 one segment per run.
- D-107 a column under 50 mm proud of an outer wall is a mistake, more is meant.

## Risks and open questions
- Cladding cannot pass in front of columns: the office has a thermal bridge at each → plan it.
- No rule for slender walls and none for foundations; D-009 keeps us at sanity checks.
- Rendered pictures are bare without a stage; a trial at dusk worked → steps in 07-phase-12-plan.
- Nothing was opened in Revit yet.

## Next
- 05b-services-drawings, 06-services-eval, 07-phase-12-plan.
- Needed from the user: trials in AutoCAD and Revit; which odd shapes come before publishing.
