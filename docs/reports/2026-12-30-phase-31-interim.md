# bimowl progress report — 2026-12-30 — phase 31 interim

## Summary
The program now says how bright the lamps of a room make it, knows what a lamp gives and takes, and hangs lamps in even rows.
One line is enough: `points office: PANEL for 500 lux` finds the count and the places, `rule room light min` asks for a brightness.
A list of lamps, their shapes in 3D and pictures by night are left.
The most useful finding: our own guess of one light a room (1500 lm) makes the living room of the villa 30 lx bright, far too dark for anything but a corridor.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what the runs met | 506f8e2 | `furnish --pipes` looks for bathrooms whose waste reaches a shaft |
| 02a how bright | 55357a8 | crate `bimowl-light`: mean lux on the table by light from surface to surface |
| 02b lamps that say it | HASH58 | `type lamp` with lumens and watts, in the takeoff, in IFC and back; W0604 |
| 03 lamps in rows | HASH59 | `SPOT x6`, `SPOT for 300 lux`, round the other lamps, with sizes on the plan |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | TESTS passed | 688 | green |
| Agent eval: recorded runs that pass | 73/167 on 31 tasks | 71/162 | |

## New decisions
- D-255: lamps in rows are a count or a brightness, never places

## Risks and open questions
- What a room needs is not said: EN 12464-1 was not read, so no pack has a number → the user or the owner of the text gives it
- The sum takes matt surfaces and light spread evenly; glare, daylight and single places are left to a specialist (D-009)

## Next
- 04 shapes and a list of lamps with pictures by night, 05 live runs, phase end and the plan of the next phase
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
