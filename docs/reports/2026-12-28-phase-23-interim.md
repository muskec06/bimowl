# bimowl progress report — 2026-12-28 — phase 23 interim

## Summary
Elevations hide what is behind, attics are drawn and labelled properly, and most of what the live runs of phase 22 met is told by `check` or avoided by `furnish`. The most important finding: the new checks found real faults in our own models, a landing across a window in house, school and the tutorial, and a door over the stair in the language card.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 elevations that hide | 13831ae | lines behind a wall, a column or a roof are no longer drawn |
| 02a what the runs met | cf938e7 | dormer windows under the roof, pieces reached only through a slope, radiators under dormers |
| 02b plans of an attic | 4f9ea5e | layers of pitched walls, knee walls, area over 1.80 m on the plan |
| 02c doors, stairs, windows | HASH2302C | W0587, W0588, doors over the way down, lowboards before low windows, tables on rugs |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 575, green | 560 (last interim) | green |
| Agent eval, recorded runs that still pass every check | 66 of 130 on 26 tasks | 65 of 125 on 25 (last interim) | |

## New decisions
- D-219: how an elevation hides; D-220: plan of phase 23; D-221: a roof on the wrong level is told by the height of its rooms

## Risks and open questions
- Stricter checks make old recorded runs look worse → outcomes are recorded anew only when the check is right; none changed in 02c
- Walls in one plane keep the line between them in elevations; layered wall ends at corners are not mitred → left open

## Next
- 03 coats under a slope, 04 furniture from an IFC, 05 pipes for heating, 06 phase end with live runs
- Needed from the user: none for these steps; trials in AutoCAD and Revit are still open
