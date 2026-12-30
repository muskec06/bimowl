<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Light: how it is reckoned and how right it is

## What there is
| You ask | Command | It rests on |
|---|---|---|
| Is there enough light in each room? | `bimowl light <model> --lux 300` | lumens, size and surfaces of the room |
| How bright is it here and there? | `bimowl light <model> --points office` | each lamp by its file, and what ceiling, walls and floor give back |
| The same as a sheet, or in 3D | `bimowl draw <model> --level L00 --lux`, `bimowl build <model> --glb light.glb --lux` | the same |
| Which lamp should I take? | `bimowl light <model> --choose lamps --room office --lux 500 --even 0.6 --glare 20` | the same, for each file in a folder |

Makers of lamps offer a file for each (IES or LDT); put it beside the model and write `type lamp SPOT file "lamps/spot.ies"`.
Without a file a lamp shines by the cosine, and the output says so.

## What it was tried against
Cases whose answer a formula gives. Each is a test in `crates/bimowl-lux/src/` that fails when the number is farther off than told here.

| Case | Farthest off |
|---|---|
| One small lamp, on the table below it and 1.5 m beside | nothing but rounding |
| An even bright rectangle of 1.2 x 0.6 m, below its corner and below its middle | 0.5 % |
| A bright ceiling between black walls, below its middle, three rooms | 2 % |
| The same, half a metre from two walls | 3 % |
| A closed box that gives back 20, 50 or 80 %: all light that falls in it | 2 % |
| Glare of one lamp, by the formula of the CIE by hand | nothing but rounding |

It was **not** yet held against another program or a measured room, and no conformity to a standard is claimed.

## What the numbers leave out
- Furniture, people and curtains; daylight; light through open doors and glass.
- The table is 750 mm up, over the whole room; what lies below it counts as one surface.
- Lamps grow old and dusty: all lux are told as they are after some years, 0.8 of new ones. How fast that goes is the user's to know.
- Surfaces give back light evenly; none shines like a mirror.
- Glare is for one who sits with the back to the middle of a wall and looks level; others may see more or less.

## Holding it against another program
1. `bimowl build tests/fixtures/lamps -o light.ifc` and open that file, or draw a room of the same inner size.
2. Load the files of `tests/fixtures/lamps/lamps/`; they come from formulas and belong to this project.
3. Hang the lamps where `bimowl light tests/fixtures/lamps --lamps` and the plan of ceilings (`bimowl draw … --ceilings`) put them.
4. Let ceiling, walls and floor give back 70, 50 and 20 % (what bimowl takes where no finish has a colour, as here), a maintenance factor of 0.8, no furniture and no daylight.
5. Compare the mean, the least by the mean and the glare of the room with `bimowl light tests/fixtures/lamps --points desks`.
