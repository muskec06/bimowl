<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Light: how it is reckoned and how right it is

## What there is
| You ask | Command | It rests on |
|---|---|---|
| Is there enough light in each room? | `bimowl light <model> --lux 300` | lumens, size and surfaces of the room |
| How bright is it here and there? | `bimowl light <model> --points office` | each lamp by its file, and what ceiling, walls and floor give back |
| The same as a sheet, or in 3D | `bimowl draw <model> --level L00 --lux`, `bimowl build <model> --glb light.glb --lux` | the same |
| How much daylight is there? | `bimowl light <model> --day`, `--day office`; `bimowl draw <model> --level L00 --day` in curves, `bimowl build … --glb day.glb --day` in colours | the sky one sees through the glass |
| When does the sun shine in? | `bimowl light <model> --sun`, `--sun living --on 03-21` | hours by room, paving and pool, and what is in the way |
| What do lamps take in a year, and daylight save? | `bimowl light <model> --year --hours 8-18` | watts, percent of daylight, `site sun` by months |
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

And one room against Radiance 6.0a, the program of the Lawrence Berkeley National Laboratory that follows rays
(2026-12-30, `scripts/light-check.py`): 8 x 5 m, 2.8 m high, ceiling, walls and floor giving back 70, 50 and 20 %, lamps under the ceiling.

| Lamps | Mean lux, bimowl and Radiance | Least by mean | Places apart, on the mean and at most |
|---|---|---|---|
| 6 panels that shine by the cosine | 358, 354 | 0.78, 0.78 | 1.3 %, 1.8 % |
| 6 lines that throw to both sides | 385, 382 | 0.71, 0.71 | 0.9 %, 1.4 % |
| 15 narrow spots | 204, 202 | 0.61, 0.60 | 0.9 %, 1.1 % |

That is one empty box of a room with lamps of formulas. Glare was not compared, nor a room with corners or columns, nor a
measured one, and no conformity to a standard is claimed.

### Daylight
One case is worked by hand: a hole in a thin wall, seen from the middle of the room (within 3 %). And four rooms of 6 x 5 m were held against
Radiance 6.0a (2027-01-01, `scripts/day-check.py`), mean percent of the light outside, bimowl and Radiance: once with black surfaces
(`--black`), so that only what one sees through the glass counts, once with ceiling, walls and floor that give back 70, 50 and 20 %:

| Case | Black | Light thrown back | Places apart then, on the mean and at most |
|---|---|---|---|
| A window of 2 m | 1.54, 1.51 | 1.99, 2.01 | 0.05, 0.21 |
| A window of 5 m | 3.80, 3.78 | 4.89, 4.99 | 0.10, 0.29 |
| A roof that comes out 1.5 m over it | 0.87, 0.82 | 1.28, 1.16 | 0.12, 0.20 |
| A house of 9 m, 10 m away | 1.79, 1.90 | 2.55, 2.69 | 0.15, 0.52 |

Farthest apart are the places right behind the window, where there is 4 to 15 %, and under the roof, where bimowl takes the ground for as
bright as in the open.

## What the numbers leave out
- Furniture, people and curtains; light through open doors and glass.
- Of daylight the sun, trees, and how bright the houses around are: each counts as an eighth of open ground under the sky, whatever its colour. The ground gives back 20 %.
- The table is 750 mm up, over the whole room; what lies below it counts as one surface.
- Lamps grow old and dusty: all lux are told as they are after some years, 0.8 of new ones. How fast that goes is the user's to know.
- Surfaces give back light evenly; none shines like a mirror.
- Glare is for one who sits with the back to the middle of a wall and looks level; others may see more or less.

## Holding it against a third program
1. `bimowl build tests/fixtures/lamps -o light.ifc` and open that file, or draw a room of the same inner size.
2. Load the files of `tests/fixtures/lamps/lamps/`; they come from formulas and belong to this project.
3. Hang the lamps where `bimowl light tests/fixtures/lamps --lamps` and the plan of ceilings (`bimowl draw … --ceilings`) put them.
4. Let ceiling, walls and floor give back 70, 50 and 20 % (what bimowl takes where no finish has a colour, as here), a maintenance factor of 0.8, no furniture and no daylight.
5. Compare the mean, the least by the mean and the glare of the room with `bimowl light tests/fixtures/lamps --points desks`.
