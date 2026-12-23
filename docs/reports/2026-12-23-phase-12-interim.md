# bimowl progress report — 2026-12-23 — phase 12 interim

## Summary
Four of twenty steps of phase 12 are done. Rooms are now checked for a way in, furnished by relation
instead of coordinates, and checked for use; pictures have a mood. The most important finding: the new
checks found faults in our own examples and prompt card before they found any in an agent's model.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01-rooms-with-doors | be0cae9 | W0539 tells which rooms nobody can enter |
| 02a-mood-light | 8d70c8b | `mood day/dusk/overcast` on a shot: photographed skies and lamps |
| 02c-furniture | 40aa3f6 | `furnish living: sofa on south, …` in plan, IFC, takeoff, price and picture |
| 02d-use-checks | 684b5ea | W0541 to W0544: pieces in something, door leaves, ways, room before a piece |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 272 passed, all script checks ok | 261 | green |
| tower-30: source lines / elements / compile time | 149 / 5,020 / 12 ms | same | <150 / ~20,000 / <2 s |
| Agent eval: runs that pass | 38 of 48 (recorded runs, replayed) | 38 of 48 | |
| Findings of W0541 to W0544 on 5 examples and 10 fixtures | 2, both real | none | no false alarm |

## New decisions
- D-114: a room must be reachable; found on a raster, silent in doubt
- D-115: skies from Poly Haven (CC0), lamps only in the picture
- D-116: furniture is a relation in the model, a place in geometry
- D-117: checks of use are warnings of `check`; lengths name their source and a `rule` replaces them; the start of the residential evals keeps its corridor and says so (`rule room passage min 600`), so agents are not judged for it

## Risks and open questions
- Furnished models are few so far (one fixture), so false alarms of the new checks are only measured there → 02f and 02k furnish real rooms
- A door that opens over a stair well is not found by a check → noted in LANGUAGE.md; a later step if it comes up in evals
- Pictures of rooms are still plain: simple shapes, no decoration → 02f, 02g

## Next
- 02ea and 02eb coloured plans, 02f-room-sets, 02g-interior-pictures
- Needed from the user: AutoCAD 2024 and Revit trials of the exported files, when convenient
