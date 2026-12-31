# bimowl progress report — 2026-12-31 — phase 34 interim

## Summary
A building can now be planned for fire: which room lies on each side of every wall, floor and door is known, types say how long they hold, rules ask for it by what lies between, and rooms that would burn together are found, with the reason.
The office of the examples is one compartment because its stair is open; the 40 storeys of flats part into 41 once their walls, floors and doors say minutes.
People are led to the nearest exit of their level, and exits are held against number, width and distance.

## Completed steps (this period)
| Step | Commit | One sentence |
| --- | --- | --- |
| 01 what lies between | 8142cbf | both sides of every wall, floor, door and window, in m2 |
| 02 minutes of a type | 2f8c00f | `fire REI 90 by "…"`, rules between homes, uses and outside, `FireRating` in the IFC both ways |
| 03a compartments | c992e83 | rooms that burn together and why, largest size and levels by rule |
| 03b a sheet of fire | 8f18aac | walls and doors in the colour of their minutes, weak ones in red |
| 04a people and exits | 71f9d4e | persons by exit, width, number, distance, and one exit lost |

## Metrics
| Metric | Value | Previous | Target |
| --- | --- | --- | --- |
| Tests / status | 736 passed | 727 (phase 33) | green |
| flats-40: W0609 for 662 weak elements | 4 lines | — | one line for each type |

## New decisions
- D-272: one crate finds what lies between, for fire, sound and energy
- D-273: minutes are typed in from a test, never derived; D-274: compartments are found, not named
- D-275: width is asked of all exits of a level together; a lost exit is told, not judged

## Risks and open questions
- Shafts that are no room count as closed; seals round pipes and ducts are not looked at.
- Whether a stair is protected is not asked yet (04b); no limit of a regulation is in a pack yet (05).

## Next
- 04b dead ends, protected stairs and the sheet of ways out; 05 rules of the regulation; 06 a file for others
- Needed from the user: IES or LDT files of lamps; AutoCAD 2024, Revit and phone trials; answers to docs/RELEASE.md
