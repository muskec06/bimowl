# bimowl progress report — 2027-01-02 — phase 48 interim

## Summary
Four steps of phase 48 are done. What two models met with a house and its garden is now done by the language itself or
told: a path is named by the door it leads to, trees and beds keep out of the ways, every room of a home has a set of
furniture, and one call makes all pictures. The most important finding came from looking at pictures from inside: guards
of glass were solid, floors were raw concrete, and glass in a frame of steel was steel in every output but the drawings.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 48/00 What the runs met | HASH183 | All pictures in one call, a gate that hangs on the path, a straight flight in its region |
| 48/01 A path to the door | HASH184 | `site path to <door>` with its step or ramp; W0639 a path that ends at a wall |
| 48/02 Nothing in the way outside | HASH185 | Trees and beds give way by themselves; W0640 and W0641 tell the rest |
| 48/03 Halls and landings furnished | HASH186 | Five sets, a mirror, looks of floors, previews from inside as the rooms are |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 911, green | 899 | green |
| Agent eval (recorded runs) | see the README | 100 of 221 | |

## New decisions
- D-347: pictures in one call. D-348: a path is named by its door. D-349: rows of a garden give way by themselves.
- D-350: coats hang where a door leads out of a home; halls of other buildings stay empty.

## Risks and open questions
- A path is straight and leaves on the side of its door, also if the street is on another → told by nothing yet.
- Windows are not seen through in `preview` → renders show them as they are.

## Next
- 48/04: `garden-new` again by two models, phase report, the next phase.
- Needed from the user: none now; the list in docs/NEEDED.md stands (EPD values, EN 1995-1-1 among it).
