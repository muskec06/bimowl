# bimowl progress report — 2026-12-28 — phase-20 interim 2

## Summary
Four more steps of phase 20 are done: sheets of kitchens and baths have the sizes and points a fitter works by, works and
changes are told in full, and an IFC of ours comes back with its terraces and its doors. The most important finding: a room that
grew by a metre was priced with a new floor all over, and a lift with one more stop was not mentioned at all.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04a sizes for fitters | 289adc2 | Room sheets say sizes a kitchen or a bath is built by |
| 04b points for fitters | 9f3b321 | `points` puts water, drains, outlets, switches and lights where the furniture asks for them, counted and in the IFC |
| 05a works to the end | 852f56a | Lifts with other stops, rooms by their floor, terraces, holes and finishes are told in `works` and `changes` |
| 05b what an IFC read in loses | with this report | Terraces have bodies, doors two leaves or sliding ones, a door in a leaning wall its swing |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 507 passed | 489 after 03 | green |
| New rooms in the works of tests/fixtures/refit | 25 m2 of floor and the child's room | all three rooms whole | what is built |
| Parts of terraces with a `Status` in the IFC | all | none | all |

## New decisions
- D-202: points for fitters follow the furniture and the doors
- D-203: rooms in works are taken by their floor; a lift with other stops is altered and has no quantity

## Risks and open questions
- The package for macOS is not built: GitHub gave no runner in four builds in a row → try again, or leave macOS out of the release
- A lift that is altered costs nothing in the budget → a line by hand in the price book, said in LANGUAGE
- Ground and paving are not in the IFC, so they do not come back

## Next
- 06 guards of flights and quick checks, 07 phase end
- Needed from the user: none for these steps; still open are the trials in AutoCAD and Revit and docs/RELEASE.md
