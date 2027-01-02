<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Statement forms by topic

What the language card (docs/AGENT-PROMPT.md) has no room for. `bimowl forms <topic> …` prints
its sections; a test resolves each block. Everything in full: docs/LANGUAGE.md.

## services
Shafts, what rooms need from them, and main ducts, pipes and trays. No size and no
limit is bimowl's own: write `demand` and `rule` lines, and `services` says what each shaft and run carries.
Boilers, meters and the pipes found from them (heating, taps, drains): `bimowl forms heat`.
```bimowl
building "Services"
grid x A..C every 6000
grid y 1 2 3 at 0 5000 7200
type slab S20 thickness 200 material concrete
type beam B30 section 300x500 material concrete
type column C30 section 300x300 material concrete
type wall W10 thickness 100 material gypsum
type door D90 size 900x2100
type door G90 size 900x2100 infill glass
type railing R11 height 1100 infill bars material steel
type duct SUP section 400x200 medium air          # width x height, or diameter 200; [sleeve 25]
type duct EXH diameter 200 medium air
type pipe WW diameter 110 medium drain material plastic
type tray T20 section 200x60 medium power
needs wc water, drain                             # uses of spaces, then what they need from a shaft
needs office air, power
demand office air 6 per m2                        # m3/h (water, drain l/s, power W); or per person, per room, per toilet
rule duct speed max 6                             # m/s in the runs, by what their rooms take
rule room shaft max 7000 for drain                # mm in plan; without `for`: every medium
rule room height min 2500                         # clear, also under runs; [for corridor]
rule room window min 0.09 for wc                 # m2 to the open air, or a shaft `for air` or a duct; `bimowl air` lists them, `air --shaft --write` finds a place for one
rule room extract min 40 for wc                  # m3/h: finds its ducts to the shaft, sizes them (W0599)
rule wet over not office                          # no wet room over a room of these uses
finish office, corridor ceiling board drop 800    # hides what hangs over it
region riser within B/2+(-900,0) .. B/3
shaft riser within riser levels L00..RF for air, water, drain, power   # start of line; opens the slabs above, no `void`
level L00 at 0 use typ
level L01 at 3600 use typ
level RF at 7200 use roof
template typ
  slab S20 within A/1 .. C/3
  column C30 at A..C/1..3
  beam B30 along 1, 2, 3
  wall W10 along 1, 2, 3
  wall W10 from riser.sw to riser.nw as hatch-wall
  wall W10 along A, B, C
  door D90 in hatch-wall as hatch                   # each storey needs a way into the shaft
  door D90 on 2 between A and C each bay at 500      # and a way into every room (W0539)
  door D90 on B between 1 and 2
  door G90 on A between 2 and 3
  balcony S20 on A between 2 and 3 depth 1200 railing R11   # a door needs floor behind it (W0571)
  space office within A/1 .. B/2 as west
  space office within B/1 .. C/2 as east
  space corridor within A/2 .. riser.nw as hall
  space wc within B/2 .. C/3 as wc
  duct SUP from shaft riser through hall to west under beams as supply   # a branch to the middle of each room after `to`
  tray T20 from shaft riser through hall above ceiling as power          # no `to`: on to the far end
  pipe WW from shaft riser to wc under beams as waste                    # straight into a room beside the shaft
template roof
  slab S20 within A/1 .. C/3
  beam B30 along 1, 2, 3
```
`through` names rooms one after the other, the first beside the shaft, each next beside the one before; a
branch leaves square to the way. Runs that share a way lie side by side in file order. `under slab`,
`under beams` or `above ceiling`, then `gap 250` for more room above: where runs cross, or a beam
or ceiling is in the way (C0001, W0533), change the `gap` of one or the `drop`. Also without a shaft:
`duct EXH along B from 1 to 3 offset 1500 under beams`. Runs cut their own holes in walls.
`services` lists shafts with their rooms, the lowest clear height per level and the holes; `draw --level
L00 --services` draws them. Plant rooms are spaces: `space plant within …`.

## air
Air brought by a unit, and stale air taken out over the roof. No duct is written: `bimowl air` finds them, sizes and the fans.
```bimowl
building "Air"
grid x A B C at 0 6000 9000
grid y 1 2 3 at 0 5000 7000
level L00 at 0 use typ
level L01 at 3600 use typ
level L02 at 7200 use plant
level RF at 10800 use roof
type slab S23 thickness 230 material concrete
type wall M15 thickness 150 material masonry
type door D90 size 900x2100
type piece AHU shape air-unit size 1600x800 height 1500 air 600 recovers 75 percent   # m3/h and heat got back, as its maker says
people 10 m2 for office
demand office air 36 per person               # m3/h brought to each; also per m2, per room
rule room extract min 40 for wc               # m3/h out of each without a window
rule duct speed max 5                         # m/s; 3 without the line
finish corridor ceiling board drop 600        # has to hide the ducts (W0599 says how deep)
finish office, wc ceiling board drop 450
site cold -12
region riser within B/2+(1600,200) .. C/3+(-200,-200)
shaft riser within riser levels L00..RF for air      # one for all of it, or one for each
template typ
  slab S23 within A/1 .. C/3
  wall M15 loop A/1 .. C/3 as ring
  wall M15 along 2
  wall M15 along B from 1 to 2
  wall M15 from B/2+(1500,0) to B/3+(1500,0) as riser
  door D90 in riser at 500 as riser
  door D90 on 2 between A and B at 4000 as office
  door D90 on 2 between B and C at 300 into wc as wc
  space office within A/1 .. B/2 as office
  space wc within B/1 .. C/2 as wc
  space corridor within A/2 .. B/3+(1500,0) as hall
template plant
  slab S23 within A/1 .. C/3
  wall M15 loop A/1 .. C/3 as ring
  wall M15 from B/2+(1500,0) to C/2 as riser-s
  wall M15 from B/2+(1500,0) to B/3+(1500,0) as riser
  door D90 in riser at 500 as riser
  space plant outline A/1 C/1 C/2 B/2+(1500,0) B/3+(1500,0) A/3 as plant
  furnish plant: AHU on south as ahu
override L00
  door D90 on A between 2 and 3 at 500 into outside as way
template roof
  slab S23 within A/1 .. C/3
```
The unit stands on a level its shaft opens. Supply goes to every room with a demand; what comes back leaves rooms over their doors, is taken out of the hall before them and goes to the unit; without a unit supply comes from over the roof and nothing goes back.
A level with a `duct … medium air` of your own gets none found. `bimowl air` tells metres, sizes, mm under the slab, Pa and W; `heat --rooms` what the air takes of heating; `qto` metres by size; `draw --level L00 --services` and `draw --risers` show it.

## furniture
Pieces of furniture and sanitary ware, by room and relation. A piece is counted, drawn, exported and
rendered. `check` tells what stands in a wall, a door leaf or another piece, and ways that are too narrow
(W0541 to W0544); your own widths: `rule room passage min 900 for corridor`, `rule piece front min 900 for kitchen`. Where moving
one piece helps, the hint has the place to write.
```bimowl
building "Flat"
grid x A B at 0 4200
grid y 1 2 3 at 0 5200 8000
level L00 at 0 use flat
level RF at 3000 use roof
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
style japandi   # looks of floors, walls, doors, furniture; also warm-minimal, stone-bronze, light-nordic, office-calm, office-club
type piece SOFA3 shape sofa size 2400x950 look fabric   # own size; sofa, bed, … are known without a type: sizes, all styles and looks: `forms styles`
type piece TOGO shape sofa size 1740x1020 height 700 maker "Ligne Roset" code "TOGO-2" price 98000   # a product; model "togo.glb": its file
template flat
  slab S20 within A/1 .. B/3
  wall W20 along 1, 2, 3 from A to B
  wall W20 along A, B from 1 to 3
  space living within A/1 .. B/2 as living
  space bath within A/2 .. B/3 as bath
  door D90 on 1 between A and B at 400
  door D90 on 2 between A and B at 400
  # by a wall (`on`, `along`), by a piece written before it, or `centre`; never coordinates
  # a first layout by itself: bimowl furnish <model> living --for 4 --dressed --write
  furnish living: SOFA3 on west as sofa, coffee-table before sofa, armchair x2 beside coffee-table
  furnish living: panel along west, curtain along east, floor-lamp beside sofa north
  furnish bath: bath on north from west 0, toilet on east from south 300, basin on west
  # several over a whole floor: `desk x14 spread by 6, chair before desk`: islands back to back, a chair before each;
  # `table x3 spread, chair x4 around table`; visitors: `chair x2 across desk`
template roof
  slab S20 within A/1 .. B/3
```

## interiors
From empty rooms to a furnished, dressed model: a style and finishes first, then `furnish` room by room, then change its
lines (`forms furniture`).
```
bimowl furnish <model> living --for 6 --as living,dining --dressed --write
```
finds places that pass the checks, writes the lines into the template of the room, runs `check` and says what did
not fit. Without names it does every empty room that has a set. `--as`: living, dining, kitchen, bedroom, child, study,
bath, wc, office, private, meeting, waiting, reception, cafe, hall, landing, utility, store, dressing; `--with shower,washer`: pieces besides, for one room; `--for`: people, or desks; `--dressed`: panel, curtains, lamps, plants,
pictures. Written rooms are left alone: `--anew --write` puts others in their place. Several rooms, one call: `furnish <model>
master bath --dressed --write`: each takes the uses that suit it.
Order in a line: `<piece> on <side> [from <end> <mm>] [gap <mm>] [as <name>]`; `x4` only `around` a table, `beside` a piece, `across` a desk or `spread`
(two by a wall: two pieces); `beside <piece> <side of the room>` where that piece has a side to it. A second group of the same
piece in a room needs a name: `chair x4 around table-2 as seat-2`, `plant … as plant-2`. Leave the way to every door free,
on both sides, and doors their swing. `--for` is for all rooms, several for the room before each, `--as` for the rooms of a use it names (for all if it names none of theirs). A reception counter is a desk:
`type piece COUNTER shape desk size 1800x800 height 1100`; its chair stands `before` it, where one works.
```bimowl
building "Rooms"
style warm-minimal                          # looks of floors, walls, doors and furniture, once per model
grid x A B C at 0 5200 9000
grid y 1 2 at 0 4600
level L00 at 0 use flat
level RF at 3000 use roof
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type window F20 size 2000x1500 sill 900
look moss-carpet colour "6f7a5c" rough 1
finish study floor moss-carpet ceiling board drop 200 border 600 drop 380 cove  # lower lit edge; `levels L00` or a room's name: there
type piece SOFA24 shape sofa size 2400x950              # a size of your own
type piece BENCH shape desk size 1800x700 height 740
shot evening in L00/space/living look nw mood dusk      # from the opposite corner; `check` tells if a piece hides it
shot work in L00/space/study look ne
template flat
  slab S20 within A/1 .. C/2
  wall W20 along 1, 2 from A to C
  wall W20 along A, B, C from 1 to 2
  door D90 on 1 between A and B at 3200
  door D90 on B between 1 and 2 at 300
  window F20 on A between 1 and 2
  window F20 on C between 1 and 2
  space living within A/1 .. B/2 as living
  space study within B/1 .. C/2 as study
  furnish living: SOFA24 on north as sofa, rug before sofa gap 100, coffee-table before sofa, armchair x2 beside coffee-table
  furnish living: curtain along west, art over sofa, floor-lamp beside sofa east
  furnish study: BENCH on east from north 300 as bench, chair before bench, shelf on north from west 200
  furnish study: curtain along east
template roof
  slab S20 within A/1 .. C/2
```
`draw --room kitchen` draws the walls of a room from inside with sizes; `sheets rooms kitchen, bath` at the top of the model puts them in `draw --all`.
`bimowl circuits` tells which hang together and how much cable they take, `draw --level L00 --power` draws it (`--tell` in words), `--boards` the boards, `furnish hall: fuseboard on east` where the board is, `rule circuit sockets max 5 for kitchen` (also `lights`) how many, `rule circuit cable max 16000` how far from the board, `rule circuit count min 4 from 50 m2` how many circuits a home has. `draw --room bath` shows water, waste, power and light at usual places; `points bath: socket on east from south 300 height 1100, no light` at the top of the model changes them
(water, hot, waste, power, socket, switch, light, data). `type lamp SPOT lumens 600 watts 7`, `points bath: SPOT x4` or `SPOT for 200 lux`.
`draw --room kitchen --tell` says in words what is at each wall from left to right, `--level L00 --tell` what is on each side of the rooms.
`draw … -o sheet.png` is a picture: look at it, not at the SVG. `--width 3000` for more detail.
`qto --by layer` lists the finishes of each use, `draw --level L00 --colour --by finish` the plan.

## site
The plot, what stands around it, the sun and pictures.
```bimowl
building "Site"
grid x A..B every 6000
grid y 1..2 every 6000
site ground 6000 south 8000 at -150         # plot: 8000 mm beyond the axes south, 6000 elsewhere
site latitude 41.0 longitude 29.0 zone 3    # for the sun
site street south width 10000
site neighbour west gap 3000 size 12000x15000 height 9000   # gap: from the edge of the plot; size along that side by away from it
site trees south every 8000 height 7000 gap 2000
site tree at patio.nw height 6000           # one alone, [gap 1500] off a corner of paving `as …`, of `pool` or `house`
site paving north size 6000x5000 as patio   # a terrace along that side of the building; [gap 0] [at 0] (without: before the middle of that side); `as`: a region too
site paving south size 6000x3000 level -700 wall 250 guard 1000   # a terrace of its own height, e.g. where `site ground … at -150 falls 4000 south` (`at`: beside the building on its high side, see `stats`): walls hold the earth
site paving east gap 1000 size 2000x1500 wall 250 guard 1000 steps east width 1200   # steps, `drive` or `ramp` (for people), down or up to the ground, or `steps east to street`: [width] [at], risers counted for you
site hedge east plant "Laurus nobilis" 3 per m   # a `bed`: 7 per m2; `trees … plant "…"`; the list: `draw --planting`; also `fence`, `bed`; [height 1800] [thick 600] [gap 300] from the edge of the plot; paving and ways go through
site lights doors                           # also `paving [north]`, `trees`, `pool` [every 3000] [lamp POST]: lamps by what they light, for `mood dusk`; W0638 dark way in
site fence south height 1200 gate 1200      # the gate has leaves and hangs on the path through the fence; or [at 3000] from the west or south end of the plot, after `gate` or of the row, with `length`; W0636 no way in
site bed south gap 300 from house length 3000 at 6000   # shrubs, here measured from the building
site pool west gap 2500 size 2000x1800     # [at 2000] [depth 1400] [rim 500]: the edge around the water; gap from the outer axis; `size` along that side by away from it
shot street from sw sun 06-21 17:00         # [eye 1600] [lens 28] [size 1920x1080] [mood dusk | overcast]
shot room in L00/space/living look nw       # inside, sitting in the opposite corner; or `from <door>`
type slab S20 thickness 200 material concrete
type wall W20 thickness 200 material masonry
type door D90 size 900x2100
level L00 at 0 use t
level RF at 3000 use r
template t
  slab S20 within A/1 .. B/2
  wall W20 along 1, 2
  wall W20 along A, B
  door D90 on 2 between A and B
  space living within A/1 .. B/2 as living
  space terrace within patio as terrace     # in the garden: stands on the paving, outside all homes by its name
  furnish terrace: table centre as t, chair x4 around t, parasol over t   # also bench, lounger, planter
template r
  slab S20 within A/1 .. B/2
```
The way in: `site path to entry [width 1400] [ramp]` lays paving from the street to the door of that name, in line with it, with its step; W0639 a path that ends at a wall.
`preview --shot street` draws what the camera sees; `shots` says it in words (it has cameras of its own where no line names one); `preview --site`.
`draw --site` is the plot as a sheet, `stats` counts what stands on it and what it takes: coverage, floor ratio, setbacks.
In brief.req: `require coverage <= 40 %`, `require floor ratio <= 1.5`, `require setback north >= 5 m` (no side: all).

## areas
What a permit asks: m2 built and what counts for the floor ratio, cars on the plot, trees, earth, who owns what.
```bimowl
building "Areas"
grid x A..C every 6000
grid y 1..2 every 6000
site ground 6000 north 14000 at -150
site trees south every 5000 height 4000 gap 2000   # gap: from the edge of the plot to the stems; a second row there: another gap
site trees north every 5000 height 4000 gap 2000
site pit room 800 slope 60 degrees            # how the pit is dug: m3 of earth
rule ratio not stairs, lift, shaft by "the town"             # uses that do not count; `stairs` is the stair, call what is beside it `landing`
rule ratio not balcony max 20 percent of home by "the town"  # that much of the net area of its home, never `%`
rule ratio not all max 30 percent             # all of them together
rule cars 1 for 1 home                        # against the bays of `parking`; also 1 for 3 homes up to 80 m2, 1 for 40 m2 of shop
rule trees 1 for 100 m2                       # of plot beside the building, against `site trees`
unit shop                                     # owned like homes, which need no line
unit flat-1 on L01 with store-1               # a room elsewhere that goes with it
shares 1000 by gross                          # parts of the land; also by net, by equal
type slab S20 thickness 200 material concrete
type wall W20 thickness 200 material masonry
type door D90 size 900x2100
type door G90 size 900x2100 infill glass
type railing R11 height 1100 infill bars material steel
level L00 at 0
level L01 at 3000
level RF at 6000
override L00
  slab S20 within A/1 .. C/2
  wall W20 along 1, 2
  wall W20 along A, B, C
  door D90 on 1 between A and B
  door D90 on 1 between B and C
  space shop within A/1 .. B/2 as shop
  space store within B/1 .. C/2 as store-1
  parking along 2 from A to C aisle north offset 1000 as yard   # on the plot: the line is the back of the bays, they lie on its north side
override L01
  slab S20 within A/1 .. C/2
  wall W20 along 1, 2
  wall W20 along A, C
  door G90 on 1 between A and B
  balcony S20 on 1 between A and B width 3000 depth 1200 railing R11
  space living within A/1 .. C/2 as flat-1.living
override RF
  slab S20 within A/1 .. C/2
```
`areas` says all of it in words, `areas --units` what each owns, `draw --areas` is the sheet; `check` warns of too few cars or trees.

## cars
A level for cars: bays, the ramp down and the way in from the street. The grid first: `bimowl cars --grid 28` (`--within 50x40` metres, `--column 600`) tells the smallest that hold 28 bays with ramp and core; three cars want 7500 between two columns.
```bimowl
building "Cars"
grid x A..F every 8000                        # three bays of 2500 and a column of 500
grid y 1..3 at 0 11700 19700                  # wall, bays 5000, a lane of 6000, then the ramp
level B1 at -3000
level L00 at 0
level L01 at 4000
site ground 6000 north 6000 south 6000
site street east width 8000                   # cars come from the streets, over the plot
type column C60 section 500x500 material concrete
type beam B50 section 400x900 material concrete
type slab S32 thickness 320 material concrete
type wall W25 thickness 250 material concrete
type railing R11 height 1100 infill bars material steel
region hole within C/2+(-3000,2250) .. F/2+(-9000,5750)   # open wherever less than 2100 is left over the ramp
override B1
  slab S32 within A/1 .. F/3
  wall W25 loop A/1 .. F/3 as round
  column C60 at */*
  parking along 1 from A to F aisle north     # the line is the back of the bays; they part round columns
  ramp width 3500 from B/2+(0,4000) to F/2+(-9000,4000) ease 3000 railing R11 both as car   # from low to high; `ease`: half as steep at both ends
override L00
  slab S32 within A/1 .. F/3
  void within hole as car
  railing R11 from hole.se to hole.sw to hole.nw to hole.ne as round   # not where the cars come up
  column C60 at */*
  beam B50 along *
  remove beam C.2-3, D.2-3                    # they hang over the ramp
override L01
  slab S32 within A/1 .. F/3
  beam B50 along *
```
`bimowl cars . --lay B1 [--write]` writes the rows itself, once columns and walls are there, and the ramp with hole and gate if there is none. `cars` says which bays a car of 4800 x 1800 mm gets into, `draw --level B1 --cars` draws its way; `check` warns of bays it does not reach (W0625) or where no door opens (W0627).
Free: 4500 mm before both ends of the ramp where cars go straight on, 8000 where they turn off there, 2200 wide all the way, gates (`opening size 3000x2400 on E between 1 and 2 as gate`) in walls round the ground floor or the plot. How many are asked: `rule cars …` (`forms areas`).
Limits: `rule ramp slope max 15`, `rule ramp break max …`, `rule parking turn min 6000`. For people on wheels: `forms access`.

## lifts
A core: a lift and a stair through all floors. `bimowl core . core --persons 8 [--write]` writes all of it into an empty region, with its walls if it has none (`wall W20 loop core as core`), by the `rule` lines, or says the size it needs.
```bimowl
building "Core"
grid x A..C every 7000
grid y 1..2 every 7000
type slab S24 thickness 240 material concrete
type wall W20 thickness 200 material concrete
type door D100 size 1000x2100                # 900 in the clear
type door L100 size 1000x2150 opens slide material steel   # of the lift itself
type lift P8 size 1200x1500 door L100 persons 8 speed 1.0  # the car: along the doors x deep
type railing R11 height 1100 infill bars material steel
region core within B/1 .. C/2                # on the lines of its walls
region stairs of core west 3000
region flight of stairs south 5000 inset 150 # the hole: two flights of 1200 and a landing, 3.3 m up
region rest of core without stairs
region lift of rest south 2600               # the shaft: 400 wider and 350 deeper than its cars, at least
region hall of rest without lift
level L00 at 0 use floor
levels L01..L02 from 3300 step 3300 use floor
level RF at 9900 use roof
shaft lift within lift levels L00..L02 cars P8 doors north   # opens the slabs and sets the doors; the walls are yours
template floor
  slab S24 within A/1 .. C/2
  wall W20 loop A/1 .. C/2 as out
  wall W20 along B from 1 to 2
  wall W20 from stairs.se to stairs.ne as side
  wall W20 from lift.nw to lift.ne as front  # the doors of the lift go into this one
  door D100 in side at 5400 as sd
  door D100 on B between 1 and 2 at 5400
  space office within A/1 .. B/2 as office
  space hall within hall as hall
  space stairs within stairs as stairs
  stair width 1200 within flight from north turn right railing R11 both as st
template roof
  slab S24 within A/1 .. C/2
override L00
  door D100 on 1 between A and B as entrance
override L01..L02
  void within flight as well
override L02
  remove stair *
  railing R11 from flight.n to flight.ne as guard  # one arrives on the other half: right of the way up if it turns right
```
More: `cars 2 P8` (two side by side), `height 2200` in the type. `people` says how long they wait, `check` how wide the shaft must be (W0549). `rules tr` asks for a car of 1200 x 1500 and doors of 900 in the clear.
The walls of `loop <region>` are `.1` south (`at` counts from the west), `.2` east (from the south), `.3` north (from the east), `.4` west (from the north): `door D100 in core.2 at 300`.
One flight: `stair within flight from west straight`. The stair needs a landing free before it on every floor; beams and columns beside the hole take more `inset`.
On wheels, for a chair: `forms access`.

## stairs
Two flights with a landing in a hole, its guards, and floor before the first step.
```bimowl
building "Stairs"
grid x A B C at 0 6000 9000
grid y 1 2 at 0 7000
level L00 at 0 use floor
level L01 at 3300 use floor
level L02 at 6600 use floor
level RF at 9900 use roof
type wall W20 thickness 200 material concrete
type slab S22 thickness 240 material concrete
type door D100 size 1000x2100
type railing R11 height 1100 infill bars material steel
type stair ST material concrete thickness 150     # or: type stair OAK material oak thickness 45 steps open strings steel
region well within B/1 .. C/2 inset 150
region flight of well north 3720 west 2400        # the hole: two flights of 1200, treads of 280 and a landing of 1200
template floor
  slab S22 within A/1 .. C/2
  wall W20 loop A/1 .. C/2 as out
  space hall within A/1 .. C/2 as hall
  stair ST within flight from south turn right railing R11 both as st     # its first step at the south end, then a landing in the north
  void within flight as shaft
  railing R11 round flight as guard               # the edges of the hole: none along a wall, none where the stair arrives or goes on
override L00
  door D100 on 1 between A and B into outside
  remove void *
  remove railing guard
override L02
  remove stair *                                  # the last floor: the guard closes the side of the first step too
template roof
  slab S22 within A/1 .. C/2
```
How long the hole is: with h the height of the storey, steps = h / 175 rounded up, half of them (rounded up) less one are the treads of a flight: 280 each, and a landing of 1200.
So 3160 for 2.8 m, 3440 for 3.0, 3720 for 3.3, 4000 for 3.6, 4280 for 4.0, 4560 for 4.5 (`riser 160`: 280 more, 560 for 4.5); 200 less each way with `width 1000`, 300 more with `width 1500` (a hole 3000 wide). E0145 says it for your `width`, `tread`, `riser`. Before the first step another 1200 (1000) of floor.
Up to a flat roof: the void is on it too, and `bimowl stairs . --mend --write` (or `core`) puts a small house over it. By hand, on the walls of the core and without the guard: `level HT at 12700 stairhead` (a level for its roof, none in `levels` and `height` of a brief); in `override RF` `wall W20 loop well as house` and `door D100 in house.4 at 4600 into outside` (beside the hole), in `override HT` `slab S22 within well margin 200`.
`straight` in place of `turn right` is one flight through the region: `stair ST within flight from west straight railing R11 both as st`. `turn` is the way one turns on the landing.
`type stair` gives volume, weight and a real body (concrete: cast, on a leaning slab as thick; others: treads between two strings, `[steps open] [strings steel] [look pale]`); without one a stair is steps only.
`railing R11 round flight as guard` needs no points: walls and other guards along an edge, and the steps of stairs, stay free. `bimowl check` tells what is too steep, too narrow or open (W0566, W0571 to W0573); `bimowl stairs . --mend` (`--write`) gives a bad stair in a core of walls its two flights, hole, guards and room; with a lift: `forms lifts`; for escape: `forms fire`; half storeys: `forms split`.

## access
```bimowl
building "On wheels"
rule room step max 20                     # a way without steps from the street to each room [for office]
rule room turn min 1500 for one wc        # a circle to turn in, in one wc; without `one`: in each
rule door beside min 500                  # free wall beside the handle
rule ramp slope max 6 for people          # sets how steep a ramp for people is; without this line 8 %
grid x A..C every 6000
grid y 1 2 3 at 0 5400 7800
site ground 6000 south 14000 at -450      # the ground lies 450 under the floor
site street south width 8000
site paving south size 10000x2500 level 0 wall 250 guard 1000 steps south at 0 width 2000 ramp south at 4000  # before the door
type slab S26 thickness 260 material concrete
type wall W20 thickness 200 material concrete
type wall W10 thickness 100 material gypsum
type door D100 size 1000x2150             # 900 clear; the chair needs 800
type window F15 size 1500x1500 sill 900
region back within A/2 .. C/3
level L00 at 0
level RF at 3200
override L00
  slab S26 within A/1 .. C/3
  wall W20 loop A/1 .. C/3 as out
  wall W10 along 2 from A to C
  space hall within A/1 .. C/2 as hall
  rooms in back along x wall W10: wc 2400, office rest
  door D100 on 1 between A and B at 3500 as entrance
  door D100 between hall and back.wc into hall       # a door that opens outwards leaves the circle free
  door D100 between hall and back.office
  window F15 on 3 between B and C
override RF
  slab S26 within A/1 .. C/3
```
`bimowl access` says what ends the way to a room, `draw --level L00 --access` draws the ways. The ramp of a paving gets its landings (1500 after 500 mm of height) and its
length by itself: `rule ramp slope|rise max …, landing|width min … for people`. Between floors: `ramp width 1500 from … to … for people railing R11 as up`.
With a lift (`forms lifts`): car 800x1200 and door 800 clear at least, `rule lift turn min 1500` before its doors.
Bays: `parking … size 3300x5000`, `rule parking count min 2 for chairs`, `rule parking lift max 30000 for chairs`, `rule parking width min 3500 for chairs`.

## rules
```bimowl
building "By the rules"
rules tr                                # the limits of Turkish regulations; `bimowl rules tr` prints them
rule door width min 850                 # a line of your own goes before the same line of the pack
rule room area min 14 for one living by "the client, 3 May"   # `one`: each home needs one such room
grid x A..C every 6000
grid y 1..2 every 6000
level L00 at 0 use low
level L01 at 3000 use top
type wall W20 thickness 200 material concrete
type wall W10 thickness 100 material gypsum
type slab S20 thickness 200 material concrete
type railing R11 height 1100 material steel
type door D100 size 1000x2200           # 900 x 2150 in the clear: the frame takes 50 on each side
region home within A/1 .. B/2
region stairs within B/1 .. C/2 west 2700
region flight of stairs north 4300 inset 150    # the hole: 2400 wide, 9 x 290 + 1200 long at least
template low
  slab S20 within A/1 .. C/2
  wall W20 along 1, 2
  wall W20 along A, B, C
  stair within flight from south turn right riser 160 tread 290 railing R11 both as st   # no lift: steps of 160 at most; inside a home `width 1000` will do
  rooms in home along y wall W10: hall 1300, day rest
  rooms in home.day along x wall W10: bedroom 2500, living rest min 3000
  door D100 between home.hall and home.bedroom
  door D100 between home.hall and home.living
  door D100 on B between 1 and 2 at 300 as home
  door D100 on 1 between B and C at 4500 as entrance
template top
  slab S20 within A/1 .. C/2
  void within flight
```
`check` tells what misses a limit (W0547, with the article). What a storey of 3 m needs by `rules tr`: a stair region 2400 x 3810 with
1200 of floor before it, homes 5.8 m wide between walls for a living room beside a bedroom, doors of 1000. From 4 storeys on it asks for a lift, from 10 on for two.
Name the rooms of a home before a dot (`as flat-1.living`) and `bimowl homes` lists net and gross area, balconies and the mix; `home flat-1, flat-3 type A`
says that two are the same, and `check` tells if they are not (W0555). `bimowl homes --sun` tells how long the living rooms have sun.
`people 10 m2 for office` or `people 3 for flat`, then `bimowl people` shows how many wait for the lifts and how far others walk.
How a house keeps its warmth: `bimowl forms heat`.
A tower needs groups: `shaft low within low levels B1..L10 cars 3 P16 doors east stops L00..L10 walls W20`, `shaft high within high levels
B1..L20 cars 3 P16 doors east stops L00, L11..L20 walls W20` (walls and doors are made, a lobby 2500 wide before them is yours). It proves no compliance.

## heat
What the outside of a house lets through: layers, U-values and their limits.
```bimowl
building "Warm"
rules tr                                    # has the limits by zone; or your own: rule heat wall max 0.4 (also roof, floor, window, door)
site climate 4                              # the zone of the place; without it the limits by zone rest
site cold -12                               # degrees outside that heating is sized for
conducts masonry 0.33                       # W/mK of the brick you buy, a line of its own; wins over the usual value of the word
grid x A..B every 5000
grid y 1..2 every 5000
level L00 at 0
level RF at 3000
type wall EW layers plaster 20, wool 100, masonry 190, plaster 15       # from outside to inside
type slab GF layers screed 60, xps 110, concrete 150                    # from the top down
type slab RT layers membrane 5, xps 140, concrete 200
type window F18 size 1800x1500 sill 900 u 1.3                           # W/m2K as its maker says; on doors too
type door ENT size 1000x2200 u 1.3
override L00
  slab GF within A/1 .. B/2
  wall EW loop A/1 .. B/2 as out
  window F18 on 1 between A and B at 500
  door ENT on 1 between A and B at 3200
  space living within A/1 .. B/2
override RF
  slab RT within A/1 .. B/2
```
`bimowl heat <file> --rooms` tells the W each room needs on the coldest day, with `site cold -12` in the model, and the W of the air ducts bring (`demand office air 36 per person`); a unit gets heat back: `type piece AHU shape air-unit size 1800x900 height 1500 air 1200 recovers 75 percent` (`bimowl forms air`).
Radiators: `type piece R22 shape radiator size 1200x100 height 600 watts 1900`, then `furnish living: R22 under <window> as radiator`; `check` names a room with too few (W0583). Warm floors: `finish living floor oak warm 150` (mm between pipes), its loops from `furnish hall: manifold on south`. `furnish laundry: boiler on east, meter on north` lays pipes to all of them, cold and hot water to every tap; `shaft soil within … levels L00..L01 for drain` takes the waste (`furnish <model> bath --pipes`: the layout whose waste hangs least low): `bimowl heat <file> --pipes`, `draw --level L00 --services`, `draw --risers`, `preview --services`.
Pipes lie in what is over the core of a slab: 60 is enough for one kind, 80 to 100 where several cross (`layers screed 80, concrete 180`). A shaft of 500x500 against a wall of the wet rooms, `… for drain, water cased W10` (thin walls on its open sides), takes stack and water.
`bimowl heat` lists what each type lets through, its limit and what each material counts; `check` names what is too thin with the layer that would do (W0578).
`bimowl heat <file> --cool`: W each room needs cooled and at what hour, with `site hot 36` and `site latitude 41 longitude 29`. Units: `type piece AC25 shape cooler size 800x200 height 300 cools 2500`, `furnish living: AC25 on west as cooler` (W0617: too small). Boilers: `type piece K24 shape boiler watts 24000 litres 150` (W0618, W0619; `heat <file> --pipes` tells what it takes). Cold water kept: `type piece T2 shape tank size 1200x1200 height 1700 litres 2000`, `rule piece litres min 100 for tank`: for each person (W0620).
`bimowl heat <file> --year`: kWh a year; needs `site months <12 mean degrees>`, better also `site sun <12 kWh/m2>` and `site latitude …`; `g 0.55` on a window.
`bimowl heat <file> --damp`: water that gathers inside a wall or roof; `check` tells W0616. A foil on the warm side helps: `layers …, wool 100, foil 1, gypsum 13` with `conducts foil 0.3` and `vapour foil sd 100`.
A wall lined inside keeps its outer face with half of what it grows: 166 mm more are `wall EW along 1 offset 83`, `along 3 offset -83` (+ to north and east); what ends on it follows, doors and windows stay.
Known words: concrete, masonry, gypsum, plaster, render, screed, wood, board, stone, tile, wool, eps, xps, membrane, air and more; another word needs a `conducts` line.

## split
Floors half a storey apart, a house on a slope: levels of a named part, short flights in the gap between the slabs.
```bimowl
building "Half storeys"
grid x A B C D at 0 5000 7400 12400
grid y 1 2 3 at 0 2300 7000
level L00 at 0 use west
level L01 at 3000 use west
level RF at 6000 use top-west
level E00 at -1500 use east part east
level E01 at 1500 use east part east
level E02 at 4500 use top-east part east
type wall W30 thickness 300 material masonry
type slab S25 thickness 250 material concrete
type railing R9 height 900 infill glass material steel
type door D100 size 1000x2200
region flights within B/1+(0,200) .. C/2+(0,-200)
region up-west of flights south 900           # from the east up to the west
region up-east of flights north 900
template west
  slab S25 outline A/1 B/1 B/2 C/2 C/3 A/3 as floor
  wall W30 along 1 from A to B
  wall W30 along 3 from A to C
  wall W30 along A
  wall W30 along 2 from B to C
  wall W30 along B from 2 to 3
  door D100 on B between 2 and 3 as in
  stair width 900 from up-east.w to up-east.e up half railing R9 right as st     # `up half`: the next level of any part
template east
  slab S25 within C/1 .. D/3 as floor
  wall W30 along 1 from B to D
  wall W30 along 3 from C to D
  wall W30 along D
  wall W30 along C from 2 to 3
  stair width 900 from up-west.e to up-west.w up half railing R9 right as st
template top-west
  slab S25 within A/1 .. C/3 as floor          # over the flights as well
template top-east
  slab S25 within C/1 .. D/3 as floor
override L00
  door D100 on A between 2 and 3 as out
override E00                                   # the foot of the lowest flight
  slab S25 within B/1 .. C/2 as foot
  wall W30 along 2 from B to C height 1500     # holds the earth under the west
  wall W30 along B from 1 to 2 height 1200
override L01
  remove stair st                              # E02 is only a roof
```
A wall, a shaft or `up` goes to the next level of its own part; a plan shows the half storey over it in grey.

## foundations
Pads under columns, strips under walls, a raft, all on the lowest level by what stands on them.
```bimowl
building "Foundations"
grid x A..D every 6000
grid y 1..3 every 6000
level L00 at 0 use ground
level RF at 3500 use roof
type column C40 section 400x400 material concrete
type wall W25 thickness 250 material concrete
type slab S25 thickness 250 material concrete
type footing P18 size 1800x1800 thickness 500 material concrete   # a pad: size
type footing S9 width 900 thickness 400 material concrete         # a strip: width
type footing R6 thickness 600 material concrete                   # a raft: neither
load * live 2.0 dead 1.5
rule footing pressure max 200                  # kN/m2, what the soil takes: from the soil report
region core within C/2 .. D/3 inset 2000
template ground
  slab S25 within A/1 .. D/3
  column C40 at B..D/1..3
  wall W25 from B/1 to A/1 to A/3 to B/3 as gable
  wall W25 loop core as core
  footing P18 under column *                   # or: under column C60, or at C/2
  footing S9 under wall gable                  # names of walls or of wall types
  footing R6 within core margin 800 as raft    # past the walls on every side
template roof
  slab S25 within A/1 .. D/3
```
A pad lies under the slab of the level and its ground beams. What stands on a raft or over a floor of a lower level gets no pad of its own, so a level beside a cellar has the same line. `footing P18 under column D-1 deep 1500` puts the underside that far below the level and takes the column down to it (W0558 says how deep beside a cellar). `structure` prints the pressure on the soil; `draw --level L00 --foundations` the plan.

## roofs
Round roofs, dormers, and a facade in front of the floors.
```bimowl
building "Hall"
grid x A..H at 0 8000 16000 24000 31200 38400 46000 53000
grid y 1..3 every 6000
type wall W30 thickness 300 material concrete
type wall GL thickness 150 material glass
type wall SKIN thickness 120 material glass mullion 60 every 1800 spandrel 900
type wall FN thickness 300 material aluminium fins 50 every 600       # upright blades; or louvres 40 every 300
type slab S25 thickness 250 material concrete
type slab V15 thickness 150 material concrete
type column C50 section 500x500 material concrete
type door D180 size 1800x2400
type window SK9 size 900x1400
type window F10 size 1000x1000
type drain R100 diameter 100 material zinc     # a downpipe; its gutter is 150x100 unless said: gutter 125x80
level L00 at 0 use ground
level L01 at 4500 use upper
level RF at 8100 use roof
template ground
  slab S25 within A/1 .. C/3
  wall W30 along 1, 3 from A to C
  wall W30 along A, C
  door D180 on 1 between A and B as entrance
  space hall within A/1 .. C/3 as hall
  slab S25 within D/1 .. F/3
  column C50 at D..F/*
  slab S25 within G/1 .. H/3 as cottage
  wall W30 loop G/1 .. H/3 as cottage
  door D180 on G between 1 and 2
template upper
  slab V15 within A/1 .. C/3 vault 4000 along x eaves 300 as vault   # at most 0.8 of half the span high
  drain R100 on vault at A, C                    # gutters where it falls to, downpipes at these axes; no `at`: as many as it needs
  wall GL along A, C under roof as gable                             # or: circle B/2 radius 6000 dome 4000
  slab S25 within G/1 .. H/3 fall 70 east west eaves 400 as house      # its level is that of its underside at the axis of the eaves
  wall W30 along 1, 3 from G to H under roof     # on the storey under the roof too: a wall between attic rooms
  dormer W30 on house to west at 2 width 2200 height 1700 window F10   # its roof, front, cheeks and hole; F10 ends 100 under the top, whatever its sill; its window is `house.dormer-2.window`, with `as dm` `dm-2.window`; or gable 60, inset 800; `offset 1300`
  slab S25 within D/1 .. F/3 margin 520
  column C50 at D..F/*
  wall SKIN loop D/1 .. F/3 out 600 as skin      # past the slab edges, in front of the columns
  wall FN along 1 from D to F offset -1000 as sun
  space office within D/1 .. F/3 as open
template roof
  slab S25 within D/1 .. F/3 margin 520 as plate
  wall W30 loop D/1 .. F/3 height 500 as parapet
  drain R100 on plate to south overflow north    # a flat roof: outlets through that edge; or down a shaft for drain: into riser
  window SK9 at E/1+(-2500,2500)                 # a skylight: no wall; under `fall` or in a vault it lies in the slope
```

## shapes
A curved front, a round room in a hall, columns that lean.
```bimowl
building "Shapes"
grid x A..D every 7000
grid y 1..3 every 7000
level L00 at 0 use ground
level RF at 4200 use roof
type wall W25 thickness 250 material concrete
type wall W20 thickness 200 material concrete
type wall CW thickness 150 material glass mullion 60 every 1500
type slab S25 thickness 250 material concrete
type column C50 diameter 500 material concrete
type beam B50 section 400x550 material concrete
type door D90 size 900x2100
type door D200 size 2000x2400
template ground
  slab S25 outline A/1 arc 3000 D/1 D/3 A/3 as floor    # the edge after A/1 bows 3 m outwards; `arc -500` inwards
  wall CW from A/1 arc 3000 to D/1 as front      # bows to its right: from west to east that is south
  wall W25 along 3 from A to D
  wall W25 along A, D from 1 to 3
  door D200 in front facing south                # in the middle of what looks that way: n, ne, e, …; no `at`
  wall W20 circle B/2 radius 3500 as drum        # four walls, drum.1 to drum.4
  door D90 in drum facing ne                     # also windows and openings; also in a loop: `in box facing south`
  space hall outline A/1 arc 3000 D/1 D/3 A/3 as hall
  space cinema circle B/2 radius 3500 as film    # the room inside the round wall
  column C50 at C/2
  column C50 at B/1, C/1 lean 1200 south         # foot at the point, head 1200 further south
template roof
  slab S25 outline A/1 arc 3000 D/1 D/3 A/3 as plate
  beam B50 along 1                               # a beam to the foot of a column that leans goes over its head, here at B and C
  beam B50 along C from 1 to 3                   # or by the name of a column: `beam B50 from leg-1 to leg-2 to D/1 as edge`
```
`slab S25 circle C/2 radius 6000`, `dome 4000`, vaults: `forms roofs`. `beam B50 from A/1 arc 2000 to D/1 as bow` bends too, railings as walls. Walls lean: `wall W20 loop … lean 500 out`.

## wing
A part of the building at an angle: a second grid `turned` round a point of the first.
```bimowl
building "Wing"
grid x A..C every 6000
grid y 1 2 at 0 7000
grid x P..R every 6000 turned 30 at C/2        # 30 degrees to the left (counterclockwise); P runs through C/2
grid y 11 12 at -7000 0 turned 30 at C/2       # 12 through C/2, 11 south of it: other names than the first grid
level L00 at 0 use ground
level RF at 3500 use roof
type wall W25 thickness 250 material concrete
type wall W15 thickness 150 material masonry
type wall GL thickness 150 material glass mullion 60 every 1500
type slab S25 thickness 250 material concrete
type door D100 size 1000x2200
type door D200 size 2000x2200
type window F18 size 1800x1500 sill 900
template ground
  slab S25 within A/1 .. C/2 as main
  slab S25 within P/11 .. R/12 as wing         # both corners on the same grid
  slab S25 outline C/1 P/11 C/2 as joint       # the wedge between the parts
  wall W25 along 1, 2
  wall W25 along A
  wall W25 along 11, 12                        # `along` ends where its own grid ends
  wall W25 along R
  wall W15 along C from 1 to 2
  wall W15 along P from 11 to 12
  wall GL from C/1 to P/11 as front
  door D200 in front at 500 as entrance
  door D100 on C between 1 and 2 at 3000
  door D100 on P between 11 and 12 at 3000
  window F18 on 1 between A and C each bay
  window F18 on 11 between P and R each bay
  space office within A/1 .. C/2 as west
  space office within P/11 .. R/12 as east
  space hall outline C/1 P/11 C/2 as hall
template roof
  slab S25 within A/1 .. C/2 as main
  slab S25 within P/11 .. R/12 as wing
  slab S25 outline C/1 P/11 C/2 as joint
```
Columns the same way: `column C40 at A..C/1..2`, then `column C40 at P..R/11, Q..R/12`: C/2 is a corner of both, one column there.

## sheets
Drawings: their language and title block, sections, rooms from inside, a walk for a video.
```bimowl
building "Sheets"
language tr                                 # of everything written on drawings: en (usual), tr, de
label living "Oturma"                       # what drawings call a use, a finish or a material
office "North Studio"                       # whose drawings these are; [logo "north.svg"], a file beside the model
title client "A. Client" by "B. Drawer" date "2026-05-12"   # also project, issue
sheets rooms living                         # `draw --all` draws the walls of these rooms too
section S1 along A offset 2500 from 1 to 2  # a vertical cut, seen to the east; [look west] turns round
site ground 8000 at -150                    # level ground
shot garden from sw                         # a picture from outside
shot inside in L00/space/living look sw     # and one of a room
path tour through garden, inside seconds 12   # a video goes from shot to shot
grid x A..B every 5000
grid y 1..2 every 5000
level L00 at 0
level RF at 3000
type wall EW thickness 200 material masonry
type slab S20 thickness 200 material concrete
type window F18 size 1800x1500 sill 900
type door ENT size 1000x2200
override L00
  slab S20 within A/1 .. B/2
  wall EW loop A/1 .. B/2 as out
  window F18 on 1 between A and B at 500
  door ENT on 1 between A and B at 3200
  space living within A/1 .. B/2 as living
override RF
  slab S20 within A/1 .. B/2
```
`draw --all -o set.pdf` is the whole numbered set, `draw --level L00 -o l0.png` a picture to look at, `--tell` says a sheet in words,
`draw --section S1`, `--elevation south [--garden]` (with trees beside it), `--site`, `--room living` are single sheets; `--dxf` or `-o x.dxf` for CAD.

## homes
Homes to sell: rooms named by their home before a dot, types, sun, and a board that shows it all.
```bimowl
building "Two homes"
grid x A..E at 0 4200 8400 12600 16800
grid y 1..2 at 0 8000
level L00 at 0 use low
level RF at 3000 use roof
site latitude 41.03 longitude 29.02 zone 3 north 0      # for the sun; turn north, not the building
site ground 7000 at -150 look grass
type wall W30 thickness 300 material masonry
type wall W10 thickness 100 material gypsum
type slab S26 thickness 260 material concrete
type railing R11 height 1100 infill bars material steel
type door D100 size 1000x2200
type door D90 size 900x2100
type door D180 size 1800x2200 infill glass
type window F15 size 1500x1500 sill 750
region flat-1 within A/1 .. C/2
region flat-2 within C/1 .. E/2
home flat-1, flat-2 type A                    # the second is the first in a mirror; `check` tells if they differ (W0555)
shot street from sw sun 06-21 17:00
board sales A1: shot street, plan L00, home flat-1, view south, figures     # what stands on it, never where
template low
  slab S26 within A/1 .. E/2
  wall W30 along 1, 2
  wall W30 along A, C, E
  rooms in flat-1 along x wall W10: living rest, back 3000
  rooms in flat-1.back along y wall W10: bedroom rest, bath 1900, hall 1500
  rooms in flat-2 along x wall W10: back 3000, living rest
  rooms in flat-2.back along y wall W10: bedroom rest, bath 1900, hall 1500
  door D100 on 2 between B and C at 2700 as flat-1        # the entrance, into the hall
  door D100 on 2 between C and D at 500 as flat-2
  door D90 between flat-1.hall and flat-1.living
  door D90 between flat-1.hall and flat-1.bath into flat-1.bath      # its leaf opens into the bath
  door D90 between flat-1.living and flat-1.bedroom
  door D90 between flat-2.hall and flat-2.living
  door D90 between flat-2.hall and flat-2.bath into flat-2.bath   # `hinge north` (south, east, west): the side it hangs on
  door D90 between flat-2.living and flat-2.bedroom
  door D180 on 1 between A and B at 1200
  door D180 on 1 between D and E at 1200
  balcony S26 on 1 between A and B at 500 width 3200 depth 1500 railing R11
  balcony S26 on 1 between D and E at 500 width 3200 depth 1500 railing R11
  window F15 on 1 between B and C at 2100
  window F15 on 1 between C and D at 600
template roof
  slab S26 within A/1 .. E/2
```
Then `bimowl homes . --sun` (net and gross area, mix, hours of sun), `bimowl board . sales`, `bimowl catalogue .` (a brochure) and `bimowl catalogue . --web` (one
page for a phone). A room without a dot in its name belongs to no home; a home on two levels: `home loft type D joins L04..L05`. A second bedroom: `bedroom 3000, bath 2000, bedroom-2 rest`.

## works
Work on a building that stands: above the line `works` what stands, below it what is done.
```bimowl
building "Refit"

grid x A B C at 0 5000 9000
grid y 1 2 at 0 8000
level L00 at 0
level L01 at 3000

type wall   W30 thickness 300 material masonry
type wall   W10 thickness 100 material gypsum
type slab   S30 thickness 300 material concrete
type door   D90 size 900x2100
type door   D110 size 1100x2200
type window F12 size 1200x1400 sill 900

override L00..L01
  slab S30 within A/1 .. C/2 as plate

override L00
  wall W30 along 1, 2 from A to C
  wall W30 along A, C from 1 to 2
  wall W10 along B from 1 to 2 as middle
  wall W10 from A/1+(0,3000) to B/1+(0,3000) as cross
  door D110 on 2 between A and B at 1800 as entrance
  door D90 in middle at 1000 as kitchen
  door D90 in cross at 3500 as bed
  window F12 on 1 between A and B as bed
  window F12 on 1 between B and C as kitchen
  window F12 on C between 1 and 2 at 5500 as living
  space bedroom within A/1 .. B/1+(0,3000) as bed
  space hall within A/1+(0,3000) .. B/2 as hall
  space living within B/1 .. C/2 as living

works
title issue "A"
type wall   W15 layers board 12.5 x2, stud 100 wool, board 12.5 x2

override L00
  remove wall middle, cross                              # their doors go with them
  remove space hall, living, bed
  wall W15 from A/1+(0,4000) to C/1+(0,4000) as rooms
  wall W15 from B/1 to B/1+(0,4000) as beds
  door D90 in rooms at 3500 as bed
  door D90 in rooms at 6000 as child
  opening size 2400x2200 on A between 1 and 2 at 5000 as terrace   # broken through
  space bedroom within A/1 .. B/1+(0,4000) as bed
  space child within B/1 .. C/1+(0,4000) as child
  space living within A/1+(0,4000) .. C/2 as living
```
`remove` takes down, new lines are new, `replace wall x with W15` is both; doors go with their wall, furniture and radiators with their room: one of the same name keeps what is not removed. `bimowl works . --prices book` lists
both parts with quantities and cost (a new `finish … ceiling` pays for a ceiling, not for its room), `draw --level L00 --works` (or `--section S1`, `--elevation north`) shows them in colour, `--before` gives any command the state before.

## light
Say what the lamps are, what a room needs, then hang them; every room has a lamp in its middle without a line.
```bimowl
building "Lamps"

grid x A B C at 0 4600 9200
grid y 1 2 at 0 5200
site latitude 41.0 longitude 29.0 zone 3                # for the sun
site sun 50 70 115 145 185 200 215 190 150 100 60 45    # kWh/m2 on level ground by months, for `light --year`
level L00 at 0
level RF at 3000

type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type window F14 size 1400x1400 sill 900
type lamp SPOT lumens 600 watts 7                       # `spot` in the ceiling, 90 wide, unless it says so
type lamp RING lumens 2000 watts 18 shape ring size 400  # under it; also panel, line, pendant
type lamp WASH lumens 800 watts 9 shape line size 600
type lamp DROP lumens 1000 watts 11 shape pendant       # or `file "lamps/drop.ies"`, that of its maker (also .ldt), beside this file
type lamp cove lumens 1200 watts 14                     # a metre of the light in a lower edge
type lamp light lumens 800 watts 9                      # every lamp that no line names
finish living floor oak walls paint ceiling board border 600 drop 200 cove

rule room light min 100 for living                      # lux on a table; W0604 tells where lamps make less
rule room light min 200 for bath
rule room light even 0.3 for living                     # its darkest place by the mean (W0607); also `glare max 20`
rule room daylight min 0.5 for living                   # percent of the light outside half of it has (W0632)
rule room sun min 1 on 03-21 for living                 # hours (W0633); `bimowl light <model> --sun`
# lamps of makers: `bimowl light <model> --choose <folder> --write` lights all rooms by these rules
rule light watts max 400                                # all lamps; `max 5 per m2 for bath` in each room (W0605)

override L00
  slab S20 within A/1 .. C/2 as plate
  wall W20 along 1, 2
  wall W20 along A, B, C
  space living within A/1 .. B/2 as living
  space bath within B/1 .. C/2 as bath
  door D90 on B between 1 and 2 at 600 as bath
  door D90 on 1 between A and B at 300 as entrance
  window F14 on 1 between A and B at 2500 as living
  furnish living: table on east from north 900 gap 900, chair x4 around table
  furnish bath: basin on east from north 900, toilet on north from west 900

override RF
  slab S20 within A/1 .. C/2

points living: SPOT x6, DROP over table                 # six in even rows round the other lamps
points bath: RING for 200 lux, WASH over basin          # as many as that takes; the light a basin has becomes a WASH
```
`SPOT` alone hangs one in the middle, `SPOT x2 on north height 2200` on a wall, `BAR of pendant` makes the light a piece has one of these, `no light of basin`
takes it away. Lines add up: one for `bath` and one for a room of it give that room both. Rows keep inside a border and off the void of a stair.
`bimowl light` tells lux and W/m2 of each room, `light --lux 300` what is missing, `light --day` how much daylight each room has (`draw --level L00 --day` in curves), `light --year` the kWh of lamps and what daylight saves, `light --points living` how bright lamps make it from place to place (`draw --level L00 --lux` in curves), `light --choose lamps/ --room office --lux 500 --even 0.6 --glare 20 --write` hangs the best of the lamps one has files for, `light --lamps` the list to order from, `draw --level L00 --ceilings` the plan with sizes.
Light in a lower edge counts by the metre: `finish … border 600 drop 200 cove` and `type lamp cove`.

## ceilings
A room without a line shows the slab above it; `check` tells of pipes and ducts one would see and the ceiling that hides them.
```bimowl
building "Ceilings"

grid x A B C at 0 5000 8000
grid y 1 2 at 0 5200
level L00 at 0
level RF at 3000

type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type window F14 size 1400x1400 sill 900
finish living ceiling board drop 60 border 600 drop 240 cove   # lower along all walls, a line of light behind its lip: 120 or more below the rest
finish hall ceiling board border north 700 drop 250            # a strip along one side; the rest lies under the slab
finish bath ceiling board drop 200                             # all of it so much below the slab
finish house.wc ceiling board drop 300                         # one room before its use; `levels L00..L02` for some storeys
rule room height min 2500 for living                           # of the larger part of its ceiling

override L00
  slab S20 within A/1 .. C/2 as plate
  wall W20 along 1, 2
  wall W20 along A, B, C
  wall W20 from B/1+(0,1800) to C/1+(0,1800) as cross
  wall W20 from B/1+(0,3400) to C/1+(0,3400) as cross-2
  space living within A/1 .. B/2 as house.living
  space hall within B/1+(0,3400) .. C/2 as house.hall
  space bath within B/1+(0,1800) .. C/1+(0,3400) as house.bath
  space wc within B/1 .. C/1+(0,1800) as house.wc
  door D90 on 2 between B and C at 1000 as entrance
  door D90 on B between 1 and 2 at 3800 as living
  door D90 in cross-2 at 1000 as bath
  door D90 on C between 1 and 2 at 400 as wc
  window F14 on 1 between A and B at 1500 as living

override RF
  slab S20 within A/1 .. C/2
```
A ceiling hides what the part of it hangs under that lies over it: waste falls 20 mm a metre and is deepest at its shaft, so a strip there is often enough.
Too little height for it: `furnish <model> <bath above> --pipes` finds other places for the fixtures, or a boxed in shaft of its own near them; `--write` puts them in.
`draw --level L00 --ceilings` is the plan (`--tell` in words), `heat --pipes` what each net needs, lamps: `forms light`.

## fire
How long types hold, which rooms burn together, and the ways out. bimowl never works out minutes: a type says what its maker had tested.
```bimowl
building "Fire"
grid x A..D every 8000
grid y 1..2 every 8000
level L00 at 0 use low
level L01 at 3200 use top
type wall W20 thickness 200 material concrete fire REI 120 by "table of the standard"
type slab S26 thickness 260 material concrete fire REI 60 by "table of the standard"
type door D100 size 1000x2200 fire EI 30 by "test of the maker"
type door E100 size 1000x2200
type door H50 size 500x900 sill 900 fire EI 60 by "test of the maker"   # a hatch in the wall of a riser
type railing R11 height 1100 material steel
people 10 m2 for office
rule wall fire min EI 60 between stairwell and others        # uses of rooms (`home, lobby and others`), `home`, `others`, `outside`
rule door fire min EI 30 between stairwell and others        # without `between`: every element of the kind
rule slab fire min REI 60 from 2 storeys                     # or `from 21500 high`; also of column, beam, window
rule compartment fire min EI 30                              # what parts one from the next
rule compartment area max 2000 for office                    # also levels max 3
rule exit stair max 60                                       # persons for each 500 mm of width; also door
rule exit count min 2 from 51 people                         # also apart min 0.5 (of the diagonal), dead max 15000 (mm of corridor)
rule exit protected min 1                                    # stairs with nothing but stairs in their compartment
rule exit swing max 50                                       # doors out: `into outside`
rule room way max 45000 for office
region stairs within C/1 .. D/2 west 2700
region flight of stairs north 4300 inset 150
template low
  slab S26 within A/1 .. D/2
  wall W20 along 1, 2, A, C, D
  space office within A/1 .. C/2 as office
  space stairwell within C/1 .. D/2 as stairs
  stair within flight from south turn right riser 160 tread 290 railing R11 both as st
  door D100 on C between 1 and 2 at 600 into stairs as d-stairs
  door E100 on 1 between C and D at 4500 into outside as out
template top
  slab S26 within A/1 .. D/2
  void within flight
```
`check` tells W0609 (minutes), W0610 (compartments), W0611 (exits), W0612 (protected stairs). `bimowl fire <model>` lists compartments and what joins their rooms,
`bimowl ways <model> --people` who leaves by which exit, `draw --level L00 --fire` and `--ways` the sheets. `rules tr` has the limits of the Turkish regulation.

## sound
How loud neighbours and steps are. bimowl never works out dB of a type: it says what its maker had tested. Rw of a part in a laboratory is not what one hears from room to room.
```bimowl
building "Quiet flats"
grid x A..D at 0 5000 8000 13000
grid y 1..3 at 0 4000 8000
level L00 at 0 use low
level L01 at 3100 use low
level RF at 6200 use roof
type wall W20 thickness 200 material concrete sound Rw 58 C -2 Ctr -6 by "test 12/2024"
type wall W10 thickness 100 material masonry sound Rw 47 C -1 bears no
type wall EW layers render 15, insulation 120, masonry 200 sound Rw 53 C -2 Ctr -7
type slab S30 layers screed 60, insulation 30, concrete 200 sound Rw 62 C -2 Lnw 71 dLw 25
type door D110 size 1100x2200 sound Rw 42 C -2
type door D90 size 900x2100
type railing R11 height 1100 material steel
finish bedroom floor carpet dLw 24
rule wall sound min Rw 55 with C between home and others
rule room sound min DnT 52 with C door 38 between home and others
rule room steps max 54 of home, others over home
rule quiet bedroom, living from lift, riser, wet
region flight within B/1+(300,3600) .. C/3+(-300,-200)
template low
  slab S30 within A/1 .. D/3
  wall EW along 1, 3, A, D
  wall W20 along B, C
  wall W10 along 2 from A to B
  wall W10 along 2 from C to D
  space living within A/1 .. B/2 as flat-1.living
  space bedroom within A/2 .. B/3 as flat-1.bedroom
  space living within C/1 .. D/2 as flat-2.living
  space bedroom within C/2 .. D/3 as flat-2.bedroom
  space corridor within B/1 .. C/3 as hall
  door D90 on 2 between A and B at 2000 into flat-1.bedroom as d-1
  door D90 on 2 between C and D at 2000 into flat-2.bedroom as d-2
  door D110 on B between 1 and 2 at 600 into flat-1.living as e-1
  door D110 on C between 1 and 2 at 600 into flat-2.living as e-2
override L00
  stair within flight from south turn right riser 172 tread 290 railing R11 both as st
  door D110 on 1 between B and C at 1000 into outside as out
override L01
  void within flight
  railing R11 from flight.sw to flight.s as guard
template roof
  slab S30 within A/1 .. D/3
```
`check` tells W0613 (a type), W0614 (loud by quiet, from the plan alone), W0615 (room to room, steps). `bimowl sound <model>` lists the worst pairs, what lets most through and how much goes round;
`draw --level L00 --sound` the plan. What helps: a better door or a lobby before it; walls up to the slab; for steps a floating screed (`dLw` of the slab); for ways round heavy side walls. `rules tr` has the Turkish limits, a model line wins.

## structure
What carries a building, and how large it wants to be. Rules of thumb, no proof: an engineer sizes it.
```bimowl
building "Carried"
grid x A..C every 6000
grid y 1..3 every 5000
level L00 at 0 use hall
level RF at 3400 use roof
type wall W20 thickness 200 material concrete       # carries, timber too; masonry on a level without columns
type wall P10 thickness 100 material gypsum         # does not; `bears` makes studs carry, `bears no` keeps others from it
type column C30 section 300x300 material concrete
type beam B50 section 300x500 material concrete     # width x depth, the slab is in the depth
type slab S20 thickness 200 material concrete
rule slab span/thickness max 28                     # yours instead of 30; also beam span/depth, column stress
load * live 2.0 dead 1.5                            # kN/m2 on rooms; or: load office live 3.0
template hall
  column C30 at B/1..3
  wall W20 from B/1 to A/1 to A/3 to B/3 as west
  column C30 at C/1..3
  wall P10 along 2 from A to B
  space hall within A/1 .. C/3
template roof
  beam B50 along B from 1 to 3
  beam B50 along 1..3 from A to C
  slab S20 within A/1 .. C/3
```
`bimowl structure <file>` tells what stands on what, and the member of each type that works hardest beside its rule; `--loads` what comes to each footing; `bimowl structure . --mend --write` gives all that is slim its size at once, after the `load` lines are in. `check` warns: a column, wall or beam end on nothing (W0504, W0515, W0517), a slab with a free edge (W0516), a member too slender (W0518) or thick for nothing (W0519), a slab that nothing carries (W0634).
Columns stand over each other, or on a beam or wall. Beams and slabs of a level lie on the columns and walls of the level below. Timber: floors span 28 times their thickness, beams 13 times their depth, walls and columns are 25 times as high as thick (masonry 27); studs as timber, for their load only if they say `timber`. A wall is as high as its storey, floor included.

## layers
What walls and floors are made of: one material with a thickness, or layers; walls from outside to inside, slabs from the top down.
```bimowl
building "Made of"
look boards colour "9a7350" rough 0.8 texture wood joints upright 120   # boards; joints lying 200; joints 1200x600: panels
look zinc colour "5c6468" rough 0.4 metal 0.7 joints upright 500         # seams of a metal roof
grid x A B at 0 5000
grid y 1 2 at 0 4000
level L00 at 0
level L01 at 3100
level RF at 6200
type wall OUT layers larch 25, air 30, stud 180 timber wool, board 15 x2 bears outside boards   # studs of timber (or steel), wool between them
type wall OUM layers render 15, wool 120, masonry 190, plaster 15                # the thickest that can is the core and carries
type wall P12 layers board 12.5 x2, stud 75 steel wool, board 12.5 x2            # x2: two sheets
type wall P08 thickness 100 material timber bears no                             # massive, yet a partition
type slab GND layers oak 15, screed 50, xps 120, concrete 200
type slab FLT layers oak 15, screed 50, board 20, clt 180                        # a floor of massive timber, seen from below
type slab ROT layers gravel 50, membrane 3, wool 220, membrane 1, clt 180 look zinc   # the lower membrane keeps damp out
type door D size 900x2100
type door G size 3200x2300 opens slide infill glass panes 2x1 look zinc        # sashes on two tracks: every other one slides, half of it opens
override L00
  slab GND within A/1 .. B/2
  wall OUM loop A/1 .. B/2 as out
  door D on 2 between A and B at 2000 into outside
  door G on 1 between A and B at 900
override L01
  slab FLT within A/1 .. B/2
  wall OUT loop A/1 .. B/2 as out
  wall P12 from A/1+(2500,0) to A/2+(2500,0) as mid
override RF
  slab ROT within A/1 .. B/2
```
`look`, `outside` and `inside` of a type name a look; `joints` shows on elevations and in `render`, on walls and sloping roofs, and is counted by nothing.
Words that stand: concrete, masonry, brick, steel, timber (also clt, glulam, lvl, larch, spruce, pine, fir), stud; others are free, known are wool, eps, xps, board, plaster, render, screed, tile, stone, membrane, air.
Studs of timber take 15 % of their layer, of steel half a percent; the rest is the fill. Without `timber` or `steel` nobody knows what they are of, and they are in no quantity. `bimowl qto <file> --by layer` lists all; a book prices them with `map … layer on wall material timber measure volume`.
Sizes: `forms structure`; warmth and damp: `forms heat`; quiet: `forms sound`.

## carbon
Kilograms of CO2 of what is built and of what a year takes, by the values in a book of prices of your own.
```bimowl
building "Counted"
site months -0.5 1 5.5 11 16 20 23.5 23.5 18.5 13 7 2       # for what a year takes
grid x A B at 0 6000
grid y 1 2 at 0 5000
level L00 at 0
level RF at 3000
type wall W layers wool 120, masonry 190, plaster 15
type slab S thickness 180 material concrete
type door D size 900x2100
override L00
  slab S within A/1 .. B/2
  wall W loop A/1 .. B/2 as out
  door D on 1 between A and B at 2000 into outside
  space living within A/1 .. B/2
override RF
  slab S within A/1 .. B/2
```
In the book `my.prices` (`bimowl forms` knows models only, docs/PRICEBOOK.md all of it):
```
currency TRY
item MAS "Masonry"  unit m3 price 3000 carbon 180 from "EPD of its maker"   # kg for one unit
item WOOL "Wool"    unit m3 price 1800 carbon 70
energy heat carbon 0.2                         # kg for a kWh; also: energy power carbon 0.4
map MAS  wall material masonry measure volume             # the core of a wall or slab, by its kind
map WOOL layer on wall material wool measure volume       # layers beside the core: on wall, on slab
```
`bimowl carbon <file> --prices my.prices --years 50` sums by item and names what no item takes. `bimowl compare <file> --swap W30=W30T --prices my.prices`: one type for another, with cost, CO2 and heating. In a brief: `prices "my.prices"`, then `require carbon <= 400 kg/m2`. `draw <file> --carbon --prices my.prices`: a sheet.
