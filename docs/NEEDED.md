# What only the owner can bring

Nothing here stops the work; each item makes one estimate or one output surer. Bought standards, makers' tables, lamp and
weather files stay with whoever has them: figures may be named here with their source, the files are not put into this repository (D-259).

## To try on a program or device
| What | Files | What to look for |
| --- | --- | --- |
| AutoCAD 2024 | house-L00.dwg, round-L00.dwg, villa-L01.dxf, office-L00-services.dxf, villa2-L00.dxf (clouds), villa-mutfak.dxf | opens without repair; layers, texts, hatches |
| AutoCAD 2024 | house-L00.lsp by `APPLOAD`, then `BIMOWL` | the plan is drawn |
| Revit | tower-30.ifc, and the IFC of tests/fixtures/slope and tests/fixtures/dormers, linked | levels, slabs on a slope, roofs |
| A phone | https://muskec06.github.io/bimowl/, the page of homes, flats-40 | speed, touch, texts one can read |
| DIALux | the comparison in docs/LIGHT.md | lux of the same room |
| A certifier of energy | `bimowl heat <file> --areas` | whether the table is what BEP-TR asks |

## Data and texts
| What | For |
| --- | --- |
| 3 to 5 real IES or LDT files of lamps | trials of `light` |
| A maker's table of pressure loss of pipes; of valves and fittings | docs/PIPES.md, pump and taps |
| A maker's table of warm floors (W/m2 by spacing, covering, water) | docs/HEAT.md, Warm floors |
| An EPW file, or monthly means of temperature and sun, of places in Turkey | `heat --year` |
| Climate zones of provinces (known: Antalya 1, Istanbul 3, Ankara 4, Erzurum 6) and TS 825:2024 | U-values, `rules tr` |
| A permit's table of areas and floor ratio of a building one may show, with names taken out | `areas`, `draw --areas` |
| The table of cars, annex 1 of the Otopark Yönetmeliği (it is not in the PDF of the regulation) | `rules tr`, `rule cars` |
| Coldest day by province (TS 2164), heaviest rain by province | `site cold`, `site rain` |
| EN 12831, EN 1264, EN 12828 | rooms, warm floors, vessel |
| EN 806-3 or DIN 1988-300, EN 12056-2 | sizes of water and waste |
| EN ISO 13790, DIN 4108-3 | year of heating, damp |
| DIN 18015-2, EN 12464-1, CIE 117 | sockets, light, glare |
| EN ISO 12354-1 and -2 | sound |
| TS 9111 and what the Otopark Yönetmeliği says of cars: bays for people in wheelchairs (how many, how wide, how far from the lift), doors, ramps and their landings, room to turn, the car and its turning circle to reckon with | `bimowl cars`, `bimowl access` |
| kg of CO2 of materials with their source (EPDs of makers, a national list such as ÖKOBAUDAT with its licence) | `bimowl carbon`: the sample values are made up |
| EN 1995-1-1 (timber) | rules of thumb of phase 45 |
| The licence of official Turkish price books | whether prices may be used |

## To decide
- docs/RELEASE.md: release 0.1.0 on GitHub, promises of the changelog, names on crates.io and npm, domain, trademark, signing for macOS and Windows, CLA.
- A Turkish translation of the docs: wanted or not.
- German words of assets/sheets.txt: someone who speaks German reads them.
