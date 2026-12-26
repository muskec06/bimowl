# bimowl progress report — 2026-12-26 — phase-17 interim

## Summary
A building now comes with what an office hands over: mistakes in plans that no check saw are warnings, the plot says what
may be built on it, doors, windows and rooms are listed, and all sheets are one numbered set with a cover, as a folder or
as one PDF. What is still missing in this phase is ground that falls.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what nobody warned of | b4da193 | Rooms without a way in, ways through bedrooms, open roofs and overlapping openings are warnings |
| 02 plot rules | daa191a | Covered area, floor ratio and distances to the edges, measured, checked by a brief and shown on the site plan |
| 03 lists | 2efe2b3 | Doors and windows by type with a picture, and the rooms, as sheets and CSV |
| 04 drawing set | df0beaf | `draw --all` is a numbered set with a cover; plans in one scale; paper up to A1; `title` fills the title block |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 409 passed, all script checks ok | 407 | green |
| tower-30 as one PDF set | 42 pages, 2.3 MB, same bytes twice | loose pages | — |
| tower-30 plans | 1:100 on A1, 1:200 on A3 | A3 only | 1:100 |

## New decisions
- D-171: rooms one walks through are judged on a map of places
- D-172: plot measures count storeys to the outside of their walls; limits stand in the brief alone
- D-173: lists take their rows from the takeoff
- D-174: numbers by kind of sheet; one scale for plans, one for sections and elevations; no date unless the model gives one

## Risks and open questions
- Towns count balconies, cellars and shafts otherwise than the plot measures → no switches, said in the docs
- Working drawings are in English also with `language tr` → noted, no step yet
- Trials in AutoCAD and Revit and the questions of docs/RELEASE.md wait for the user

## Next
- 05 ground that falls, 06 shown to a buyer, 07 phase end
- Needed from the user: none for these steps
