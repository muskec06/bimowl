# bimowl progress report — 2026-12-31 — phase 34 interim 2

## Summary
Ways out are judged and drawn, `rules tr` holds the limits of the fire regulation in force, and the same building goes on to JuPedSim and FDS.
Two agents made a block of flats safe from a written demand. Both met the brief, one within the calls allowed.
Their most important find was ours to mend: a wall that ended 350 mm under the slab counted as a border. Our own office had one too.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 04b ways out | fdf6575 | dead ends, doors that swing the way out, protected stairs, `draw --ways` |
| 05 rules of the regulation | da9444c | limits by height in metres, with articles and what the text of 2028 changes |
| 06a people one by one | 9dff778 | floors and people for JuPedSim; five floors compared |
| 06b a file for fires | 809bad9 | walls, floors and doors for FDS; lamps on another drive of Windows |
| 07a flats made safe | this push | a live task, and what two agents met |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 751 passed | 736 | green |
| Agent eval: residential-safe | 1 of 2 within 30 calls, 117,000 and 122,000 tokens | — | all |

## New decisions
- D-276 to D-279: dead ends by shutting places; the 2007 limits, not those of 2028; JuPedSim and FDS get files, neither is needed

## Risks and open questions
- No file has been run in FDS: it is not to be had in this container.
- A rated hatch at 900 mm cannot be said yet; both agents made it a door from the floor up (07b).
- Table 3.5 of the regulation on noise, as changed in 2018, has not been read (phase 35).

## Next
- 07b hatches that hold; 07c phase end; then phase 35, sound (steps are written)
- Needed from the user: IES or LDT files of lamps; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
