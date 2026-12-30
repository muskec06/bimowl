# bimowl progress report — 2026-12-30 — phase 30 interim

## Summary
The program now knows what hangs over each room: beams, waste pipes and ducts, and says one `drop` that hides them all.
`draw --ceilings` draws what one sees looking up, and a ceiling can have a lower border along its walls.
Light in that border, a picture of it and the end of the phase are left.
The most useful finding: the grille of extract hung on the same spot as the light of its room, which only the new sheet showed.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what the runs met | fa5c5c2 | ducts keep 120 mm off walls, fixtures in shafts without walls are found |
| 02 what hangs over a room | a60d7e1 | crate `bimowl-ceilings`, one drop for waste, ducts and what they go under |
| 03 the plan of ceilings | 59c8d77 | heights, edges, beams in sight, lights with distances, grilles |
| 04a a lower edge | 33a88ee | `border 600 drop 300`, in IFC and back, takeoff, sections, W0600 |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 679 passed | 667 | green |
| Agent eval: recorded runs that pass | 71/162 on 30 tasks | 72/162 | |
| Longest duct of residential-6 to its shaft | 0.9 m | 1.3 m | |

One run fewer passes: house-pipes/sonnet-1 has a basin and a radiator in a shaft, which the check now sees.

## New decisions
- D-251: what hangs over a room is counted in a crate of its own
- D-252: a border is measured from the faces of the walls; the height of a room is that of the field

## Risks and open questions
- Ducts are not led lower in 3D and IFC, though the drop counts with that → coordination stays with an engineer (D-009)
- No model of ours has a border yet → 04b gives the villa one

## Next
- 04b light in the edge and pictures, 05 live runs, phase end and the plan of the next phase
- Needed from the user: answers to docs/RELEASE.md; AutoCAD 2024, Revit and phone trials
