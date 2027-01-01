<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Your first house

You write a building as a short text; bimowl makes the plans, the 3D model, the quantities and the IFC file
from it. This page builds a small house in seven steps. Type along in the
[editor in your browser](https://muskec06.github.io/bimowl/), nothing to install, or in a file
`house/main.bimowl` with the program (see the README).

Every model and every answer on this page is run by a test, so what you read is what you get.

## 1. A grid, two levels, four walls

Everything stands on a grid: lines with letters run up the page, lines with numbers across. `A/1` is where
two of them meet. Lengths are millimetres.

```bimowl
building "My house"

grid x A B C at 0 4500 9000
grid y 1..3 every 4000

level L00 at 0 use ground
level RF at 2900 use roof

type wall W30 thickness 300 material masonry
type slab S20 thickness 200 material concrete

template ground
  slab S20 within A/1 .. C/3
  wall W30 along 1, 3
  wall W30 along A, C

template roof
  slab S20 within A/1 .. C/3
```

A `template` says what a level is made of; `use ground` puts it on the level. `along 1, 3` gives one wall on
line 1 and one on line 3. You never type a coordinate of a wall: move the grid line and the wall goes with it.

```console
$ bimowl check house
house/main.bimowl:18:3 warning W0518 pre-sizing: RF/slab/A-1.C-3 S20 is slim: span/thickness 38.5, max 30 (clear span 7.7 m)
  hint: try thickness 260, or set your own limit: rule slab span/thickness max … for S20
ok with 1 warning: 2 levels, 4 walls, 2 slabs
```

A message says where (`file:line:column`), what, and often how to mend it. This one is right: a roof of 200 mm that
spans eight metres is slim. The walls inside, which come next, will carry it. Run `check` after every step.

## 2. Rooms

At the end of `template ground` add the walls inside and the names of the rooms:

```bimowl add="template ground"
  wall W12 along B
  wall W12 along 2 from B to C
  space living within A/1 .. B/3
  space kitchen within B/1 .. C/2
  space bath within B/2 .. C/3
```

and somewhere at the start of a line the type they use. The order of such lines does not matter.

```bimowl add
type wall W12 thickness 120 material masonry
```

```console
$ bimowl check house
house/main.bimowl:18:3 warning W0539 L00/space/A-1.B-3 cannot be entered from a stair, a ramp or outside
  hint: `door <type> in <wall> at 500` between it and the way there; the walls round a stair or lift need one too
house/main.bimowl:19:3 warning W0539 L00/space/B-1.C-2 cannot be entered from a stair, a ramp or outside
  hint: `door <type> in <wall> at 500` between it and the way there; the walls round a stair or lift need one too
house/main.bimowl:20:3 warning W0539 L00/space/B-2.C-3 cannot be entered from a stair, a ramp or outside
  hint: `door <type> in <wall> at 500` between it and the way there; the walls round a stair or lift need one too
ok with 3 warnings: 2 levels, 6 walls, 2 slabs, 3 spaces
```

The slab is content now. But nobody can get into these rooms: there
is no door.

## 3. Doors and windows

```bimowl add
type door D100 size 1000x2200
type door D80 size 800x2100
type window F12 size 1200x1400 sill 900
type window F06 size 600x600 sill 1500
```

```bimowl add="template ground"
  door D100 on 1 between A and B as entrance
  door D80 on B between 1 and 2 as to-kitchen
  door D80 on B between 2 and 3 as to-bath
  window F12 on 1 between B and C
  window F12 on 3 between A and B
  window F12 on A between 1 and 3 each bay
  window F06 on C between 2 and 3 as bath-window
```

`on 1 between A and B` finds the wall there and puts the door in the middle; `at 600` would put it 600 mm from
A. `each bay` repeats it between every two lines.

```console
$ bimowl check house
ok: 2 levels, 6 walls, 2 slabs, 3 doors, 5 windows, 3 spaces
```

## 4. Look at it

In the editor the 3D view and the tabs with plans follow as you type. With the program:

```bash
bimowl draw house --level L00 -o plan.svg
bimowl preview house -o house.svg
```

And in words, which is what an agent reads:

```console
$ bimowl qto house --by use
My house: quantities by use, 19 elements (3 lines)
bath: area 18.000 m2 (L00 18.000)
kitchen: area 18.000 m2 (L00 18.000)
living: area 36.000 m2 (L00 36.000)
```

## 5. A second floor and a stair

The roof goes up, and a level comes in between. Change the line of `RF` to these two:

```bimowl replace="level RF at 2900 use roof"
level L01 at 2900 use upper
level RF at 5800 use roof
region stairs within A/2+(150,1850) .. A/2+(3390,3850)
type railing R11 height 1100 infill bars material steel
```

The `region` is a rectangle with a name, in the corner of the living room; `A/2+(150,1850)` is a point 150 mm to the right of
`A/2` and 1850 mm further up. The stair fills it: up from the east side to a landing, and back. bimowl works out the steps; if
the region is too small, it says how large it has to be.

```bimowl add="template ground"
  stair width 1000 within stairs from east turn left railing R11 both as stair
```

Its landing would run right across the window between 2 and 3 (`check` says so: W0587). A small one over the landing instead:

```bimowl replace="  window F12 on A between 1 and 3 each bay"
  window F12 on A between 1 and 2
  window F06 on A between 2 and 3 sill 1650 as stair-window
```

```bimowl add
template upper
  slab S20 within A/1 .. C/3
  void within stairs as stair-well
  railing R11 from stairs.sw to stairs.se as stair-side
  railing R11 from stairs.ne to stairs.e as stair-end
  wall W30 along 1, 3
  wall W30 along A, C
  wall W12 along B
  wall W12 along 2 from B to C
  wall W12 along 2 from A to B offset -1200 as bed-wall
  door D80 on B between 1 and 2 at 2950 as to-bed-2
  door D80 on B between 2 and 3 as to-bed-3
  door D80 in bed-wall at 1000 as to-bed-1
  window F12 on 1 between A and C each bay
  window F12 on 3 between A and C each bay
  window F06 on A between 2 and 3 as stair-window
  space bedroom within A/1 .. B/2+(0,-1200) as bed-1
  space bedroom within B/1 .. C/2 as bed-2
  space bedroom within B/2 .. C/3 as bed-3
  space hall within A/2+(0,-1200) .. B/3 as hall
```

The `void` is the hole the stair comes up through, and the railings keep one from falling into it; the way up from the last
step stays free. Leave one of the three lines out and see what `check` says. The wall of the first bedroom
stands 1200 mm back from axis 2, so that the hall reaches the door of the second one.

```console
$ bimowl check house
ok: 3 levels, 13 walls, 3 slabs, 1 opening, 6 doors, 10 windows, 7 spaces, 1 stair, 9 railings
```

## 6. How much of everything

```console
$ bimowl qto house
My house: quantities by type, 50 elements (15 lines)
wall W12 x5: length 28.270 m, gross_side_area 81.983 m2, net_side_area 73.583 m2, volume 8.830 m3
wall W30 x8: length 68.000 m, gross_side_area 197.200 m2, net_side_area 182.160 m2, volume 54.648 m3
slab S20 x3: area 209.520 m2, perimeter 102.000 m, volume 41.904 m3
opening - x1: count 1, area 6.480 m2
door D100 x1: count 1, area 2.200 m2
door D80 x5: count 5, area 8.400 m2
window F06 x3: count 3, area 1.080 m2, glass_area 0.691 m2
window F12 x7: count 7, area 11.760 m2, glass_area 9.677 m2
space bath x1: area 18.000 m2, net_area 16.259 m2, perimeter 17.000 m, volume 52.200 m3
space bedroom x3: area 48.600 m2, net_area 43.629 m2, perimeter 48.600 m, volume 140.940 m3
space hall x1: area 23.400 m2, net_area 14.927 m2, perimeter 19.400 m, volume 67.860 m3
space kitchen x1: area 18.000 m2, net_area 16.259 m2, perimeter 17.000 m, volume 52.200 m3
space living x1: area 36.000 m2, net_area 33.033 m2, perimeter 25.000 m, volume 104.400 m3
stair - x1: count 1, length 6.480 m, risers 17
railing R11 x9: length 17.956 m
```

Ask again after any change. `--by element` lists the rooms; with a price book (docs/PRICEBOOK.md) `cost` gives money.

## 7. What it was meant to be

Write down what the client asked for, in `house/brief.req`:

```req
brief "My house"
require levels = 3                    # the roof counts
require space type bedroom area >= 45 m2
require space type living area >= 30 m2
require height <= 6 m
```

```console
$ bimowl test house
My house: 4 passed, 0 failed
```

From here on you may change what you like: `test` tells whether it is still that house.

## Where to go on

- Make it wider: change `9000` in the first grid line to `10500` and look again.
- `bimowl build house -o out` writes IFC for other BIM programs, `draw --all` every drawing and list, DXF too.
- Furniture, looks and pictures: `bimowl forms interiors`, `bimowl forms site`.
- The whole language: docs/LANGUAGE.md. Every message: docs/CODES.md.
- Bigger buildings to read: examples/residential-6, examples/courtyard, examples/round-tower;
  one with a wing at an angle: examples/school; one of massive timber: examples/timber-house.
