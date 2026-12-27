# bimowl progress report — 2026-12-27 — phase-18 interim 2

## Summary
A model can now hold a standing building and what is done to it, a tower of 20,081 elements comes from 149 lines, and ground that
falls can have level terraces with the walls that hold the earth. The most important finding: nearly all the time of a large model
went into looking through every storey for the elements of one; an index by level made the checks three to four times faster.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04a standing and new | ee4c178 | One line `works` splits a model into what stands and what is done to it; quantities and cost of both |
| 04b demolition plans | 997439a | `draw --works`: plans of what comes down and what is new, with their colours and legend |
| 05 twenty thousand | 308bf42 | Fixture flats-40; checks, drawings and quantities by level; times in the README come from a script |
| 06 walls that hold earth | with this report | `site paving … level … wall … guard`: terraces, their walls, guards, earth dug and filled |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 450 passed, all script checks ok | 437 | green |
| flats-40: source lines / elements / IFC | 149 / 20,081 / 1.06 s | — | <150 / ~20,000 / <2 s |
| flats-40: check, draw --all | 2.1 s, 6.7 s | 8.3 s, 24 s (beside other work) | — |
| Terrace volumes against a count by hand | equal in two unit tests | — | equal |

## New decisions
- D-184: `works` makes one model two states
- D-185: debug builds optimised at level 1; elements by level through an index
- D-186: a terrace belongs to the plot, not to the building's elements

## Risks and open questions
- A terrace has a wall on every side with a step: no opening for a drive or stairs down → a later step if wanted
- Terraces are in `stats` and `qto`, not in price, spreadsheet or IFC → said in docs/LANGUAGE.md
- German words of the sheets not read by a German speaker → owner

## Next
- 07 phase end: two live runs, one on a standing building; plan of phase 19
- Needed from the user: none for this step; still open are the trials in AutoCAD and Revit and docs/RELEASE.md
