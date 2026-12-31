# bimowl progress report — 2026-12-31 — phase 37 interim

## Summary
The pipes and ducts bimowl finds now say what has to drive them: the pump of a heating, the pressure taps ask for, the fan of each shaft. Rooms say what they need cooled on a hot day, and when.
All of it is a first estimate with assumed valves, grilles and bends; none was held against a maker's table or another program yet. docs/PIPES.md and docs/HEAT.md say so.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 pressure of heating | 85c88bf | `heat --pipes` ends with m3/h and kPa of the pump and the radiator that asks most |
| 02a pressure of water | 17c54bd | what the taps ask for before the meter: friction, height, 1 bar at the tap |
| 02b pressure of air | cc4c9ec | `bimowl air` tells the fan of each shaft in Pa |
| 03a what a room needs cooled | 5fffdf7 | `site hot 36`, `heat --cool`: W, the hour and what brings most |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 791 passed | 785 (phase 36) | green |

## New decisions
- D-292: no rule for the pump; D-293: no line for what the mains give; D-294: each piece of a duct takes the pressure of its speed once more; D-295: cooling is a switch of `heat`

## Risks and open questions
- Cooling is not held against EnergyPlus → 03b does it.
- The curve for taps that run at once is one for 0.2 l/s and more → below that all of them count.
- EN ISO 13790 and tables of pipe makers were not read; figures are the usual ones, known by heart.

## Next
- 03b units that cool, 04 tanks, boiler and vessel, 05 a warm floor
- Needed from the user: a table of pressure loss of a pipe maker, if at hand; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
