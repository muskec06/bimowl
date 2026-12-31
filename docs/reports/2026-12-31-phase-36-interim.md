# bimowl progress report — 2026-12-31 — phase 36 interim

## Summary
Warmth is now counted beyond U-values: water that gathers inside walls, the heat of a year by months, and files for EnergyPlus and gbXML from the same rooms.
Held against EnergyPlus, our yearly heat is right without sun (within 4 % where walls are insulated) and up to 1.8 times too much where the sun is strong. docs/HEAT.md says so.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 damp in a wall | a729188 | `heat --damp`, W0616, mu of materials; the worked examples of DIN 4108-3 met |
| 02 what a year needs | ba1ddbc | `heat --year` from `site months` and `site sun`, by home; `heat <weather>.epw` prints both lines |
| 03 a file for EnergyPlus | 5edcd32 | `heat --idf`, five examples run without a severe error |
| 04 gbXML | this push | `heat --gbxml`, all examples hold against two versions of the schema |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 782 passed | 770 (phase 35) | green |

## New decisions
- D-287: damp by the two periods of DIN 4108-3; D-288: a year by months, weather lines in the model; D-289: one set of faces for both files, EnergyPlus never in CI

## Risks and open questions
- The yearly number is too high in sunny places → take in sun on walls and roofs, or point to EnergyPlus there.
- One wall in our own reference of a live task (a dormer of wood without a foil) gathered water: W0616 found it, the reference was mended.
- The texts of DIN 4108-3 and EN ISO 13790 were not read; ground, cold bridges and shade are simple.

## Next
- 05 what a certificate asks, 06 phase end with a live task on a warm and dry house
- Needed from the user: an EPW file or monthly means of Turkish places; IES or LDT files; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
