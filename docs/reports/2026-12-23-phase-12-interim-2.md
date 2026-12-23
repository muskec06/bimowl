# bimowl progress report — 2026-12-23 — phase 12 interim 2

## Summary
Eight of twenty-two steps of phase 12 are done (02e and 02g were split). A room can now be laid out by one command,
drawn as a coloured plan and dressed with a slatted panel, curtains, lamps, plants and art. The most
important finding: pictures never showed the floor and wall finishes of a room, only bare concrete and masonry.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 02ea-coloured-plan-drawing | 19090f2 | `draw --colour`: rooms by use or finish, shadows, names, legend, in any language |
| 02eb-coloured-plan-picture | 59227ba | `render --plan`: the same plan with real materials |
| 02f-room-sets | 2c6b514 | `bimowl furnish` writes a layout that passes the checks of use, or says what is left out |
| 02ga-room-things | cb37645 | seven new shapes, `over <piece>`, finishes as coats in GLB and pictures |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 280 passed, all script checks ok | 272 | green |
| tower-30: source lines / elements | 149 / 5,020 | same | <150 / ~20,000 |
| Draft picture of a furnished living room (4 cores) | 37 s, 41 s (2 runs, each alone) | not measured | <60 s |

## New decisions
- D-118: the coloured plan is its own drawing with palettes from a text file
- D-119: names, doors and legend of a plan picture stay marks of the drawn plan
- D-120: a room set is a command that writes lines, not a statement laid out at build
- D-121: what dresses a room is a piece like any other; finish coats are made for GLB and pictures only

## Risks and open questions
- Furniture still looks boxy (cushions, cloth) and the light is flat → 02gb
- `furnish` does not use the new shapes yet → 02h, with the styles
- Whether agents furnish rooms well is not measured → 02k

## Next
- 02gb-interior-light, 02h-styles, 02i-own-catalogue
- Needed from the user: AutoCAD 2024 and Revit trials of the exported files, when convenient
