# bimowl progress report — 2026-12-28 — phase 22 interim 2

## Summary
Water off flat roofs, dormers, rooms under a slope and the heat each room needs are done; radiators and the phase end are left. The most important finding: CI found that bimowl.wasm and the binary wrote different bytes for a model with a dormer (a zero with and without a sign); it is fixed at the place where bytes are written.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 03b flat roofs | e233e3f | outlets, overflows and falls told on the plan; villa and residential-6 drain |
| 04a dormers | 68095ac | `dormer W15 on house to south at B` makes roof, front, cheeks, window and hole |
| 04b rooms under a slope | 914c74b | volume, area over 1.80 m, heat and daylight of rooms under a roof |
| 05a heat by room | c72f273 | `bimowl heat --rooms`: W for each room on the coldest day, two rooms of the villa checked by hand |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 560, green | 541 | green |
| Agent eval, recorded runs that still pass every check | 65 of 125 on 25 tasks | 65 of 125 | |
| Villa, W for all rooms at 0 degrees outside | 8.9 kW, 33 W/m2 | | rooms add up to the envelope |

## New decisions
- D-213: roof water of flat roofs; D-214: a dormer expands into elements there are; D-215: `high_area` is a third figure
- D-216: heat by room with bimowl's own plain figures, all told; the coldest day has no default

## Risks and open questions
- EN 12831 was not read → the answer says that an engineer sizes the heating
- wasm against the binary runs in CI and in the full check, but a debug build did not show the difference → fixtures stay in both; look at CI after each push

## Next
- 05b radiators, 06 phase end with live runs
- Needed from the user: none for the next steps; trials in AutoCAD and Revit and the questions in docs/RELEASE.md still stand
