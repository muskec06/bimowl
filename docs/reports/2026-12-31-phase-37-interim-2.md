# bimowl progress report — 2026-12-31 — phase 37 interim 2

## Summary
What stands behind the pipes is told now: units that cool, kW of the boiler, the vessel, hot water, cold water kept, and floors with pipes in them.
The cooling load was held against EnergyPlus: our worst hour is 1.07 to 1.33 times its own. The figures of boiler, vessel and warm floor are formulas known by heart; no maker's table was held against them.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 03b units that cool | dca51c6 | `shape cooler … cools 2500`, W0617 where it is too small; mass of rooms by class |
| 04a boiler, vessel, hot water | 0cfd3b6 | under each boiler of `heat --pipes`; `watts` and `litres` are judged (W0618, W0619) |
| 04b cold water kept | HASH111 | `shape tank`, litres for each person by a rule (W0620); a full tank weighs on the columns |
| 05a a warm floor | HASH112 | `finish … floor oak warm 150`: W/m2, the water it takes, metres and loops |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 799 passed | 791 | green |

## New decisions
- D-296: mass of rooms by class, units judged by the W of their type; D-297: a crate for boiler and vessel; D-298: litres of a person are a rule of the model; D-299: a warm floor is a word of its finish

## Risks and open questions
- Warm floors are not in the IFC and no pipe feeds them yet → 05b.
- Coolers have no drain, outer unit or circuit → told in docs/HEAT.md.
- EN 1264, EN 12828 and EN 12831-3 were not read → a certifier or designer has to look.

## Next
- 05b loops on the plan, 06 a file for EPANET, 07 phase end
- Needed from the user: a maker's table of warm floors or pressure loss, if at hand; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
