# bimowl progress report — 2026-12-31 — phase 36 phase end

## Summary
Phase 36 is done: warmth one can count. `heat` tells water that gathers in walls, the heat of a year, what a certificate asks, and writes files for EnergyPlus and gbXML.
Two models made a house warm and dry. All four runs reached a right house, **none within the 20 calls allowed**. The first pair met a wall that could grow to one side only by coordinates; that was mended and tried again.
Phase 37 (pressure, pumps, cooling, tanks, warm floors) is planned.

## Completed steps (since the interim report)
| Step | Commit | One sentence |
| --- | --- | --- |
| 05 what a certificate asks | HASH103 | `heat --areas`: heated area, volume, envelope by where it looks, U, g, layers, each with its source |
| 06 phase end | HASH104 | live task `house-warm`, joins of walls beside their axes, phase 37 |

## The live task
| Run | Calls (20 allowed) | Right after |
| --- | --- | --- |
| claude opus (subagent), first program | 121 | 105 |
| claude sonnet (subagent), first program | 55 | 50 |
| claude opus (subagent), mended program | 21 | 6 |
| claude sonnet (subagent), mended program | 27 | 22 |

All count as failed. One run each before and after: a sign, no proof.

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 785 passed | 770 (phase 35) | green |
| `tower-30` and token counts | not measured again; see README | | |

## New decisions
- D-290: a list for the certificate, no class; D-291: what ends at a moved wall follows it

## Risks and open questions
- Our heat of a year is up to 1.8 times that of EnergyPlus where the sun is strong; it agrees within 4 % without sun for insulated walls.
- Mould at cold corners (slab edges, inner walls) is not looked at; both models said so in their reports.
- The handbook of BEP-TR could not be opened, no certifier has tried the table; the texts of DIN 4108-3, EN ISO 13790 and TS 825 were not read.

## Next
- Phase 37: 01 pressure of heating, 02 of water and air, 03 cooling, 04 tanks and boiler, 05 a warm floor, 06 EPANET, 07 phase end
- Needed from the user: weather files or monthly means of Turkish places; IES or LDT files; trials in AutoCAD 2024, Revit and on a phone; answers to docs/RELEASE.md
