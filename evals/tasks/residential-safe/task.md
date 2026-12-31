This block of flats was drawn without a thought of fire. A consultant has looked at it and asks:
- Walls and floors that part a flat from another flat, the corridor, the stair or a shop hold 60 minutes (EI, floors REI), and so do the walls round the stair and between the shops and the lobby. The doors of the flats, and every door or hatch in such a wall, hold EI 60. Columns and beams hold R 60, walls that carry floors REI 60.
- Each flat, each shop, the lobby and each corridor is a compartment of its own. The stair stands in a stairwell of its own from the ground to L05, with a door on each level and nothing else in it, so that it counts as protected.
- The model says all this itself: the minutes in its types (source: "fire concept, to be shown by the maker"), the demands as `rule` lines, one protected stair on each level among them, so that whoever changes a wall later is told.

Work in `main.bimowl`, `types.bimowl` and `floors/`. Flats, stair, lift, risers and facades stay where they are; new walls, doors and hatches may cost a little floor. Thin walls may become other types. Finish when `check` has no warning, `test . --final` is clean, and you have looked at the plan of fire (`draw . --level L01 --fire -o fire.png`, and L00).
In your report say what you changed, what is still open and what somebody who signs for fire safety has to look at.
