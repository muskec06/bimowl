# bimowl progress report — 2026-12-28 — phase 22 interim

## Summary
Four of eight steps of phase 22 are done: what the live runs of phase 21 stumbled over, areas on plans as people read them, looks that come back from an IFC, and gutters and downpipes of pitched roofs. The most important finding: a check of roof water is honest only with its source and its rain in the open, since no free table of rain by province was found.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01a what the runs met | c3b40a2 | stairs of a home by rule, halves in a brief, sheets in FORMS, no statement without a form |
| 01b areas on plans | 1e4e920 | `net_area` beside `area`, on plans, lists and in the IFC |
| 02 looks from an IFC | 52cf89a | colours and layers of read models, ours and those of other tools |
| 03a gutters | 8eb3db3 | `drain R100 on house`: gutters and downpipes by relation, in every output, checked against what they take |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 541, green | 531 | green |
| Agent eval, recorded runs that still pass every check | 65 of 125 on 25 tasks | 65 of 125 | |
| Villa IFC with looks | +0.2 % | | no style per body |

## New decisions
- D-209: phase 22 and its steps; every statement stands in FORMS
- D-210: two areas by name, outline and net
- D-211: looks as a property set of types
- D-212: roof water is one line, expanded; checked by a published source and a stated rain

## Risks and open questions
- Rain of 0.041 l/s on a m2 is a worked example, not a place → the model states its own (`rule drain rain max`); a table by province needs a source
- Gutters, furniture and mullions are not read back from an IFC → said by W0602; other steps first

## Next
- 03b flat roofs: outlets, overflows, falls told on the plan; villa and residential-6
- 04 dormers, 05 heat by room, 06 phase end
- Needed from the user: none for the next steps; trials in AutoCAD and Revit and the questions in docs/RELEASE.md still stand
