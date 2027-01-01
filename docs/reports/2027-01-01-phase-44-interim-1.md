# bimowl progress report — 2027-01-01 — phase 44 interim

## Summary
bimowl now counts kg of CO2 the way it counts money: each value comes from the user's own book with its source, and an item
without one is named, not guessed. Beside what is built stands what some years of heating, air, fans and lamps give off, and
`compare --swap` shows what one type in place of another changes. The most important finding: an office of 855 m2 whose
insulated outer wall becomes plain masonry has the same CO2 built in (+0.1 %, by made up values) and needs 46 % more heat a year.

## Completed steps
| Step | Commit | One sentence |
| --- | --- | --- |
| 44/00 | 2d34a73 | what the two daylight runs stumbled over is told in hints and topics |
| 44/01 | 9d65118 | `bimowl carbon`: kg of CO2 by item from `carbon` in the price book, items without a value named (W0207) |
| 44/02 | 9cb154e | `carbon --years 50` adds heating, air, fans and lamps; `heat --year` tells brought air |
| 44/03 | 6923e70 | `compare --swap W30=W30T`: cost, CO2 and heating with another type, nothing written |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 874 passed / clean | 868 | green |
| tower-30, CO2 of what is built by made up values | 12,403 t for 60,668 m2 gross | not told | told |

## New decisions
- D-330: carbon is a second number of an item in the price book, with its source, in kg for the item's unit

## Risks and open questions
- The values of examples/sample.prices are made up, so every kg in this report shows the way of counting and no building
- No cooling and no hot water through a year; repairs and the end of the building are not counted

## Next
- 44/04 a limit in a brief and a sheet with bars, 44/05 a live task by two models and the end of the phase
- Needed from the user: what docs/NEEDED.md lists; values of materials with their source (EPD) would make the kg real
