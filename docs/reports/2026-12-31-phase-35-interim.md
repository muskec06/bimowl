# bimowl progress report — 2026-12-31 — phase 35 interim

## Summary
A plan now tells where it is loud. Types say the dB of a test, rules ask for them, and `bimowl sound` tells how much quieter it is from room to room, with what goes round, and how loud steps from above are.
Both methods get the worked examples of the texts they are from within 0.7 dB. No measured building was compared.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 decibels of a type | 10049d5 | `sound Rw 52 C -2`, rules by what lies between, W0613, `AcousticRating` in the IFC both ways |
| 02a from room to room | a4cf196 | DnT,w through walls, doors and floors together, the worst first |
| 02b ways round | f1348c7 | floors and side walls of masonry and concrete carry sound round; light ones are named, the value is then "at most" |
| 03 steps and floors | this push | L'nT,w by `Lnw`, `dLw`, walls below and air of the room |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 766 passed | 752 (phase 34) | green |

## New decisions
- D-281: dB are typed, never worked out from thickness; D-282: ways round for heavy parts only; D-283: `dLw` with the slab or the covering, the better counts

## Risks and open questions
- One number stands for all tones: a pair near its limit can go either way. Light frames are not reckoned, and most inner walls of flats are light.
- `examples/residential-6`: the corridor wall ends 350 mm under the slab, so 20 pairs flat/corridor are open. Not mended yet.
- The limits of the Turkish regulation for steps (table 3.5 as changed in 2018) have not been read.

## Next
- 04 noisy beside quiet, 05 rules and a list, 06 phase end
- Needed from the user: table 3.5 of 2018, if at hand; IES or LDT files of lamps; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
