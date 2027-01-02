# bimowl language v0

A `.bimowl` file describes a building semantically: everything is placed on a grid, by level,
never by raw coordinates. One statement per line; `#` starts a comment. Lengths are millimetres;
`7.5m`, `25cm`, `300mm` are accepted. Blocks (`template`, `override`) are the indented lines
under them (spaces only). Full example: tests/golden/lang/tower-30.bimowl.

## Project statements (start of line)
```
building "Tower 30"                 # project name (also seeds IFC GlobalIds)
language tr                         # of everything written on drawings: en (usual), tr, de
label living "Lounge"               # what drawings call a use, a finish or a material; working drawings only with `language tr` or `de`
office "North Studio" logo "north.svg"    # whose drawings these are; the mark (for sales plans) is optional and lies beside the model
title client "A. Client" by "B. Drawer" date "2026-05-12"   # title block of drawings: project, client, by, date, issue, those you have; `by` is the office if not said
points bath: socket on east from south 300 height 1100, no socket of basin   # water, waste, power and light beside the usual places (see Points)
sheets rooms kitchen, L00/bath      # `draw --all` draws the walls of these rooms too, by name or by use (`draw --room`)
import "types.bimowl"               # another file, relative to this one
grid x A..H every 8100              # x axes are lines x = const, first at 0
grid x A B C at 0 7500 16500        # or explicit positions; `every 7500 from 3000` shifts
grid y 1..6 every 7200              # y axes are lines y = const
grid x P..R every 6000 turned 30 at H/6              # a wing at an angle: axes of its own, 30 degrees to the left,
grid y 11..13 every 6000 from -12000 turned 30 at H/6   # counted from the point H/6 (from the first grid, declared above)
level L00 at 0 use ground           # elevation = top of the structural floor
levels L01..L29 from 5400 step 3400 use typical   # names count up, zero padding kept
level E01 at 1500 use living part east   # floors of the part east, half a storey from the rest (see below)
look brick-red colour "9a4b3c" rough 0.9          # [metal 0] [opacity 1]; 0 to 1; [texture brick] [joints upright 120 | lying 200 | 1200x600]
style japandi                                     # looks of rooms and furniture; see Styles
type wall   W30 thickness 300 material concrete   # [look <l>] [outside <l>] [inside <l>]
type wall   CW thickness 150 material glass mullion 50 every 1500 spandrel 700   # curtain wall
type slab   S25 thickness 250 material concrete
type wall   EXT layers render 20, wool 80, masonry 200, plaster 15   # from outside to inside
type wall   P15 layers board 12.5 x2, stud 100 steel wool, board 12.5 x2   # sheets; studs of steel or timber with a fill
type wall   T12 layers board 15, stud 160 wool, board 15 bears   # carries floors; or `bears no`: a partition of masonry or timber
type slab   FL layers tile 10, screed 50, concrete 220   # from the top down
finish bath, wc floor tile walls tile ceiling board drop 400   # what rooms of a use wear
type column C60 section 600x600 material concrete # or: diameter 500
type beam   B50 section 500x700 material concrete # width x depth
type door   D90 size 900x2100                     # [infill glass] [frame 50] [panes 2x1] [material wood]
type window F15 size 1500x1800 sill 900           # sill: default height above the level; [opens tilt-turn]: turn, tilt, tilt-turn, slide, fixed
type window F24 size 2400x1500 sill 900 frame 70 panes 3x2 material wood   # panes across x up
type window RB height 1100 every 1500 sill 900      # ribbon: as wide as its stretch of wall
type door   H50 size 500x900 sill 900             # a hatch to a riser: over 300 mm from the floor it is no way for people
type door   L90 size 1000x2150 opens slide           # two leaves that slide apart; `turn` (default) swings
type door   SL36 size 3600x2400 opens slide infill glass panes 3x1   # sashes of glass on two tracks: every other one slides before its neighbour
type lift   P13 size 1600x1400 door L90 persons 13 speed 1.6   # car: along the doors x deep; [height 2200]; speed in m/s
type footing P18 size 1800x1800 thickness 500   # a pad; a strip has `width 900`, a raft neither; [material] [density]
type drain R100 diameter 100 gutter 150x100 material zinc   # downpipe, and gutter width x depth (150x100 unless said)
type railing R11 height 1100 infill bars material steel   # [post 40] [every 1200]; bars, glass, open
type stair   OAK material oak strings steel steps open    # [thickness 45] of a tread; steps closed; strings of the same material
type stair   CS  material concrete thickness 150          # cast: steps on a leaning slab as thick; [density] [look] for both
site latitude 41.01 longitude 28.98 zone 3 north 15   # hours ahead of UTC; true north, degrees clockwise from +y
site climate 3                                    # zone of the climate, for `rule heat … in climate 3`; see Heat
site ground 8000 south 12000 at -150              # plot: mm beyond the outer axes; [falls 3000 south] [look grass]
site street south width 12000                     # along that side of the plot; [look asphalt]
site neighbour west gap 3000 size 15000x20000 height 18000   # gap: from the edge of the plot; [at 2000] [look massing]
shot street from sw sun 06-21 17:00               # from outside; [distance 40000] [eye 1700] [lens 28] [mood dusk]
shot living in L03/space/flat-1.living look s     # from a corner or side of a room, sitting; [eye 1200] [lens 24]
shot hello in L03/space/flat-1.living from hall-living # from a door of the room (its name on the level)
shot hall at C/2 level L00 look ne size 1200x1600 # from a grid point; [size 1920x1080] is pixels
path tour through street, hall, living seconds 20
section S1 along B from 1 to 6                    # vertical cut for drawings, seen towards east
section S2 along 3 offset 600 from A to H look south   # moved 600 mm towards +y
```

Pictures paint the concrete over a room that wears something on its walls white; nothing counts that coat. `ceiling concrete` keeps it raw.

A wing at an angle: two `grid` lines with the same angle and point. Its axes are used like the others: `column C40 at P..R/*`,
`wall W20 along 11 from P to R`, `region flat within P/11 .. R/12`, doors, stairs and rooms; `*` next to one of its axes means the
axes that cross it, `*` alone those of the first grid. Offsets and `north`, `west` … of regions, rooms, furniture and stairs count
along the wing. Axes of different angles do not cross (E0146); what lies between is an outline: `slab S20 outline D/1 P/11 D/3 as
joint`, `wall W20 from D/1 to P/11 as joint`. Columns turn with their axes. `lean` and elevations keep to
the plan; `section s along Q from 11 to 13 look east` cuts along the wing.
`stairhead` at the end of the last `level` is for the roof of a small house over the stair to a flat roof: one draws on it as on any other, and
the number of levels, the height and the floor areas leave it out (E0152 when a level is above it or a room on it).
`part <name>` at the end of `level` and `levels` is for floors half a storey apart: walls, columns, shafts and `up` of a
part go to the next level of that part (above its last one to the next of the main part), ranges such as `E00..E02` keep to
one part, `stair … up half` climbs to the next level of any part, and the plan of a level shows the half storey
over it in grey. Each part has its own slabs, walls and roof level; a short flight stands in the gap between the
slabs, no `void`. `tests/fixtures/split` is a house of that kind.

A `section` cuts along one grid axis (optionally moved by `offset`, in mm towards +x or +y)
between two axes of the other set. `look` is north, south, east or west, across the cut;
the default is east for an x axis and north for a y axis. `bimowl draw --section S1` draws
it. Errors: E0117 unknown axis, E0118 ends not across the cut axis, E0119 look direction
along the cut, E0120 duplicate section name.

Axis names are words or numbers (`A`, `B.1`, `1`, `2.5`). A range `A..F` means every
axis from A to F in position order (also ones added later, like `B.1`); `*` means all axes
of that direction (for `along *`: every axis).

## Parameters
```
let bay = 7500                      # start of line, any file, any order
let floor = 3400
let core = 2 * (bay - 500)          # + - * / and parentheses, other parameters
grid x A..H every bay
levels L01..L29 from 5400 step floor use typical
type column C60 section (bay / 12) x (bay / 12) material concrete
template typical
  column C60 at A/1+(core/2, 0)     # an expression is free inside +(dx,dy)
  wall W10 along 2 height (floor - 700)
```
A parameter name or an expression in parentheses stands wherever a number goes. A name is
letters, digits and `_` (not `x`); put spaces around `-`, since `floor-700` is one word.
Every command that loads a model takes `--set bay=8100` (repeatable, or `a=1,b=2`), which
replaces the value for that run only; parameters made from it follow. Errors: E0023 defined
twice, E0024 unknown name, E0025 depends on itself, E0026 division by zero, E0027 `--set` of a
name the model lacks, E0028 name not allowed; W0002 a parameter nothing uses.

## Grid references
`A/1` is the intersection of x axis A and y axis 1. `C/3+(400,-400)` is that point moved by
dx=400, dy=-400 (for partitions, cores, shafts). In `at` lists x and y may be ranges or `*`:
`*/*` (every intersection), `B..G/2..5`, `A/1 B/2` (several, spaces or commas). The offset
form works wherever a grid reference is written (`within`, `outline`, `loop`, `from`, `to`).

## Regions
```
region core within C/3 .. D/4 inset 400          # a rectangle, here 400 mm inside the bay
region lift of core west 3400                    # a strip along one side; a corner: east 500 south 500
region well of core without lift north 2000      # what is left of core, then a strip of it
region flight of well south 800 inset 600x0      # inset in x and in y
```
A `region` (start of line, any order) names a rectangle and makes no element. Parts come in
this order: `within`/`of`, `without <regions>`, one strip (`west|east|south|north <mm>`),
`inset`. `within core`, `loop core` and `outline core` take the whole region, and the element
is called after it unless `as` says otherwise. Its points stand wherever a grid reference does:
corners `core.sw .se .ne .nw`, side middles `core.s .e .n .w`, centre `core.c`, also with an
offset. Errors: E0121 unknown region or point, E0122 empty region, E0123 a strip wider than its
region or a `without` that leaves no rectangle, E0124 depends on itself.

## Shafts
```
shaft riser within bay levels B1..RF for air, water      # start of line; a region name or A/1 .. B/2
shaft stair within flight levels B1..RF                  # stair well: without `for`
shaft lift within lift levels B1..L12 cars 2 P13 doors east   # lifts: how many, which type, the side of the doors
```
A shaft stands on the first level and opens every slab above it up to the last one
(`L03/opening/riser`), so write no `void` there. Its walls stay yours: `wall W10 loop bay as r`.
Plans show it with a cross and its name. `for` takes any words; air, water, power, drain, gas and
fire are the usual ones. `check` warns of what stands in it or opens the floor twice (W0528), and
with `for` of storeys without a door or opening into it (W0529; not one up to 500 mm wide, the casing of a stack). E0132: one level only, or named
twice.

`shaft soil within … levels L00..L01 for drain cased IW [access 600x600 [on east]]` boxes it in, at the end of its line: a wall of that type
beside each side that stands open, on every level, outside the shaft and joined to its neighbours (`soil.south`, `.east`, `.north`, `.west`). A side
is closed where a wall up to the slab runs past all of it, 150 or less away. `access` puts an opening into one of them on every level, 900 over
the floor (`soil.panel`): on that side, or else on the longest that is open; E0132 where it is wider than the side. `check` ends with a note of those
up to 500 wide that stand open in a room people live or work in; W0529 says it of a wider one.

### Lifts
`cars [2] P13 doors east` puts the cars side by side in the shaft, 200 from its door side and from each other, and a door of the
type into the wall before each car on every level of the shaft: write the walls, no doors. One car is called after the shaft
(`lift`, its doors `L03/door/lift`), several `lift.1`, `lift.2`. Without `cars` the shaft is only a hole. The pit and the head
room are not modelled. W0549: the shaft is too small for its cars (each needs 400 more than its width and 350 more than its
depth, bimowl's own values, take the maker's; D-141), or a level with rooms has no door to one. Plans show the car crossed on
`A-LIFT`, IFC gets an IfcTransportElement, `qto` counts them. `stops L00, L15..L29` after the side of the doors gives a door on those
levels only; the shaft passes the others. That makes groups for the lower and the upper floors of a tower. At the end of any
shaft line `walls W20` puts a wall along each side on every level of it (`lift.1` south, `.2` east, `.3` north, `.4` west), so nothing is left to write.
Limits are yours or a pack's:
```
rule lift width min 1200 [for P13]        # the narrow side of the car, mm; also door (clear), area in m2
rule lift area min 1.8 for half by "…"    # half of the building's lifts, one at least, must keep it; `for one`: one of them
rule lift landing min 1200                # free floor before its doors, to the next wall or column, where it is least
rule lift count min 2 from 10 storeys     # `from`: storeys with rooms, from the ground floor up; the line with most wins
rule lift interval max 40                 # seconds between two cars of a shaft on a busy morning, see People
rule lift peak min 12                     # % of the people over the ground floor the lifts take up in 5 minutes
```

## Loads of services
```
demand office air 36 per person       # or per m2, per room, per toilet (any shape of furniture in the room)
demand wc water 0.1 per toilet        # several lines for one use and medium add up
demand office socket 0.3 per m2       # not a medium: counted, rounded up in each room
rule duct speed max 6 [for SUP]       # m/s; also rule pipe speed max 1.5
```
Air and gas are in m3/h, water, drain, heating and cooling in l/s, power in W; a demand for one of these is a `needs` too. No
value is bimowl's own (D-150). `bimowl services` adds them up for each shaft by level, taking the shaft nearest to each room, and says
how fast it goes in the fullest run of each type. A run carries what the rooms it comes into take, all of it in its first metre;
two runs of a medium in one room each carry it all (supply and extract). W0552: faster than the rule, with the section that would do. Everything
runs at once: no diversity, no pressure loss, no heating load. `per person` takes `people` lines (E0104 without one).

## People
```
people 10 m2 for office, meeting      # floor for each person; none is bimowl's own (D-142)
people 30 for classroom               # or so many in each room
```
`bimowl people <model> [--json]` counts them by level and says who rides and who walks: for each shaft its cars, stops, one round on
a morning when all start on the ground floor, the time between two cars and the persons up in five minutes; the share of the
people all lifts take up when the shafts that stop at a floor share its people as well as they can (so the worst served floors count); for each stair its storeys, height and steps; and the floor with the
most people for the width of the stairs that lead down from it (persons a metre, one floor at a time, no limit). The ground floor is the lowest level from 0 up, or up to 1200 under it.
The round is the usual early estimate: `2 H / v + (S + 1) (doors + v / a) + 2 P t`, with P = 80 % of the persons of the car, S the stops
likely for P passengers who go to any floor alike, H the mean of the highest floor called, doors 6 s, a = 1 m/s2, t = 1.2 s a person.
These four values are bimowl's assumptions and printed with the answer. No verdict, no simulation: a designer of lifts has the last word.

## Heat
```
conducts masonry 0.33                 # W/mK of the brick you buy; wins over the values below
type window F18 size 1800x1500 sill 900 u 1.1      # W/m2K, as its maker says; also on wall, slab and door
```
`bimowl heat <model> [--json]` tells what the envelope of the heated rooms lets through: outer walls (those in the ground apart),
roofs, floors on the ground and over open air, windows, glass walls and doors, each type with its U-value, area and loss in W/K,
the largest first, and the mean of all. U is 1 over what the layers and both surfaces resist (0.13 and 0.04 for a wall, 0.10 and 0.04
for a roof, 0.17 for a floor on the ground, which counts nothing of the ground itself). Walls are measured without their openings, roofs and
floors as large as the rooms under and over them. Not heated: garage, parking, carport, balcony, terrace, loggia, veranda, porch, attic, shaft, riser, pool.
Usual conductivities by material word: concrete 2.3, masonry and brick 0.81 (solid; hollow brick 0.33, aerated concrete 0.20
and the like need a `conducts` line), gypsum 0.25, plaster 0.51, render 1.0, screed 1.4, wood 0.13, board 0.18, stone 2.8, tile 1.3, clay 1.0,
glass 1.0, steel 50, aluminium 160, wool and eps 0.040, xps 0.035, membrane 0.23,
carpet 0.06, grass, soil, gravel and sand 2.0; air and studs resist 0.18 m2K/W, or what fills the studs.
`bimowl heat <model> --year [--json]` tells the kWh that heating takes in a year, by month, by what they go through and by home (docs/HEAT.md). It needs
`site months -0.5 1 5.5 11 16 20 23.5 23.5 18.5 13 7 2` (mean degrees outside, from January); `site sun 50 70 115 145 185 200 215 190 150 100 60 45` (kWh/m2 on level
ground) and `site latitude …` bring the sun in, `g 0.55` on a type of window, door or glass wall says how much of it passes. `bimowl heat <weather>.epw` prints the lines.
`bimowl heat <model> --areas` lists what a certificate of energy asks of a building: heated area, volume, the envelope by where it looks (`--csv <file>`: each entry).
`bimowl heat <model> --idf <file>` writes the rooms with all that lies between them for EnergyPlus, `--gbxml <file>` for programs that read gbXML (docs/HEAT.md).
`bimowl heat <model> --damp [--json]` tells whether water gathers inside outer walls, roofs and floors over open air in 90 cold days, where,
how much, and whether 90 warm days dry it (docs/HEAT.md); `check` warns with W0616. How well each layer holds back vapour goes by its word; a line says it better:
`vapour brick 8` (mu, times as much as air) or `vapour foil sd 100` (metres of air). Usual mu: concrete 80 to 130, masonry, brick and clay 10 to 16, gypsum 4 to 10,
plaster, render and screed 10 to 20, wood 20 to 50, board 30 to 50, stone 200, wool 1, eps 60, xps 150, membrane 100 000; a foil or tile needs its line.
A word of your own needs a line. Without `u` a window or a glass door counts 1.8, a glass wall 1.9, another door 3.0, and the answer says so.
```
site climate 3                        # the zone of the place, as the rules of the country number them
rule heat wall max 0.4                # W/m2K; also roof, floor, window, door; [for EW] [in climate 2 to 3]
```
`rules tr` has the U-values TS 825:2024 recommends for zones 1 to 6; without `site climate` they rest. `check` names what misses its limit with
the layer that would do (W0578); what only a usual value is known of is not judged. A strip between two rooms that belongs to neither counts as air outside for the room over or under it: `check` names that room and the gap (W0578), as no layer is the answer. The IFC has `ThermalTransmittance` of
the walls, slabs, windows and doors of the envelope, the lists of windows and doors the `u` of their types.
A floor over open air is held against the limit of roofs, or a `rule heat floor` that names its type. A first estimate for early design:
no thermal bridges, no yearly demand, no certificate.
```
site cold -12                         # degrees outside on the day heating is sized for there: look it up (Türkiye: TS 2164)
site hot 36                           # degrees outside at three on the day cooling is sized for; with `site latitude`: `heat --cool` (docs/HEAT.md), W0617
type piece AC25 shape cooler size 800x200 height 300 cools 2500   # hangs high: furnish living: AC25 on west
rule room temperature min 22 for bedroom   # degrees; without a line 20, and 24 in a bath, shower or ensuite
rule room air min 1 for kitchen            # volumes of air an hour; without a line 0.5
```
`bimowl heat <model> --rooms [--json]` tells what each room needs on that day, in W: through its own share of the envelope to outside
and to the ground, to rooms nobody heats, and for the air it changes (0.34 Wh/m3K, its volume to the axes); then W per m2, what loses most, the
sum of each home and of all. The W/K of the rooms add up to those of `bimowl heat`. The ground counts as 10 degrees, a room nobody heats as halfway between
20 and outside, a balcony, terrace, loggia, veranda, porch or carport as outside. These are bimowl's own simple figures, not EN 12831: heated rooms lose nothing to each other,
and nothing is added for a house that has cooled down. An engineer sizes the heating.
```
rule room window min 0.09 for bath, wc     # m2 of window or door to the open air, or a shaft for air or a duct instead
rule room extract min 40 for bath, kitchen # m3 an hour out of those without enough window
```
`bimowl air <model> [--json]` tells what the fan of each shaft has to give (docs/PIPES.md) and for each room of these uses whether it has a window (skylights count, a door to the hall does not), the nearest `shaft … for air`
that opens its level and how far it is (`rule room shaft max 6000 for air`: one farther away is none), or a duct of the medium air that comes into it, and adds up the extract. W0598 names rooms with none of them. Without such a rule nothing is said:
`rules tr` and `rules de` have one each (docs/RULES.md). With `rule room extract` ducts are found too: from the middle of the ceiling of each such room to its shaft, joined where that is shorter, over doors or through walls that
are not of concrete, and up the shaft with what each level brings, to 500 mm over the roof. The grille is 400 mm beside the middle, where the light hangs. Round sizes (100 to 1250) by speed alone: `rule duct speed max` without `for`, else 3 m/s.
`air` tells metres, sizes and what they need under the slab (the size and 50 mm); W0599 names a room without a way, a shaft too narrow for its duct and a ceiling that hangs too high.
Ducts of supply are found in the same way, to each room with a `demand … air` that a shaft and no wet room brings it to (docs/HEAT.md): from the nearest `air-unit` on a level the shaft opens, through the shaft to the other levels;
without a unit from over the roof. On a level where the model has a duct for air itself none are found: who writes one there writes them all. Where supply crosses extract it hangs under it, and what goes back under both; in one shaft they stand side by side.
With a unit what is brought to a level goes back to it, less what wet rooms of that level take out over the roof: it leaves rooms over or under their doors (an opening or grille there is yours to add) and is taken out of the middle of the hall before them, or of the room itself if it has none.
Ducts beside one another keep 50 mm where there is room.
`bimowl air <model> --shaft [--write]` looks for a place for one shaft for all rooms without air, by their walls and behind them, from the lowest of them out over the roof, as wide as its duct and
100 mm need (300 at least), clear of doors, windows, stairs and what stands there. The best three are told: rooms left without air count first, then rooms too low for the ducts, shafts that stand free or in rooms that
need none, and whether another shaft is beside it. `--write` puts the first in, `cased`. More shafts: ask again.
A duct can move and a waste pipe with its fall cannot: where they meet, or a beam is in the way, the duct goes under it, with 25 mm between, and `air`, `check` and `heat --pipes` say one `drop` that hides all. `show <model> 'L00/space/*'` tells for each room what
is over it, how far each thing comes down from the slab, that `drop` and the height that is left. In 3D and IFC ducts are not moved: they lie right under the slab.
Nothing of it is written in the model, but what is found is handed on as pipes are: `draw --services` (layers M-HVAC-EXHS, M-HVAC-SPLY and M-HVAC-RETN, a square where the air leaves or enters a room), `qto` and `cost`
(`L02/duct/riser-1.extract-100`, type `extract-100`, steel), `build --services`, `show <model> 'L02/duct/*'` and the IFC (IfcDuctSegment in a system EXHAUST or VENTILATION for each shaft); an IFC of ours read back leaves them
to be found again. In a model with `works` what stands is told from what comes down and what is new, as for pipes. Beams, pressure, fire dampers, noise and what drives the air are not looked at.
```
type piece R22 shape radiator size 1200x100 height 600 watts 1900   # W as its maker says for the water you have
furnish living: R22 under south-1 as radiator, R22 on east as radiator-2
```
A `radiator` hangs 120 above the floor; one higher than the sill of its window has no place (W0540). Without `watts` it counts 27 kW for each m3 of its box, as
panel radiators give with water of 75 degrees: 1.9 kW for 1200x600x100; with 55 degrees about half. `heat --rooms` has a column with what the radiators of each room give, `check` names
a room that has some and too few (W0583), a room with none is not judged. `finish living floor oak-boards warm 150`: pipes in the floor, 150 apart, count with them (docs/HEAT.md, Warm floors); `furnish hall: manifold on south` lays their loops, W0621 names a floor without one. Under the table `heat --rooms` says for rooms with too few, with more than half too much, or none, which types of the model would do, how many and under which windows, or how long a new one has to be; where all give more than twice what is needed `check` ends with a note. The IFC has them as `IfcSpaceHeater`, with `OutputCapacity` if the type gives `watts`.
```
furnish laundry: boiler on east                                    # hangs on the wall; a heat pump is a tall one that stands:
type piece HP shape boiler size 600x650 height 1900
```
One `boiler` is enough for pipes: flow and return go to every radiator of the home it stands in (`home … joins` for several levels), or, from a
room of no home, to all that have none of their own. Nobody writes their way: it lies on the floor, along walls and through doors, through a wall only where
the way round is long, and goes up over the boiler, or in a `shaft … for heating` that opens these levels. A pipe is the smallest whose water, cooling by 10
degrees, runs 0.5 m/s at most: 16x2 for 2.4 kW, 20x2 for 4.2, 25x2.5 for 6.6, 32x3, 40x3.5, 50x4, 63x4.5. `bimowl heat <model> --pipes [--json]` tells
metres by size and level (flow and return together), the riser, the farthest radiator, m3/h and kPa of the pump, what the taps ask for before the meter, and boiler, tank and vessel and the cold water kept in a `tank` (docs/PIPES.md, also for `--epanet`; `rule piece litres min 100 for tank`: W0620; `type piece K24 shape boiler watts 24000 litres 150` is judged: W0618, W0619); `draw --level L00 --services` shows them, flow in red, return
dashed. W0589: no way to a radiator. W0590: a floor
without a layer on top that takes them, or those from a water meter (`layers screed 60, …`). `qto` and `cost` have them as pipes of type `heating-16x2`, and the IFC as segments in one
heating system for each boiler, with the radiators; our own import finds them again from the boiler. A first estimate: no pump, no balancing, no floor
heating. Of several boilers in a home each feeds what is nearest to it, hot water too. With `works` the takeoff has what is new and what comes down of them.
```
furnish laundry: boiler on east from north 300, meter on north     # cold water from the meter, hot from the boiler
```
Water goes the same kind of way to every point for `water` and `hot` (see Points), and up the wall to it. Cold comes from the `meter` of the home, or the one
in a room of no home; in a building of flats from a written `pipe` of a medium `water` that ends in the home, else from the next `shaft … for water` that
opens the level. Without any of these no pipes for water are laid. Hot comes from the `boiler`, which gets cold for it, or a written pipe of a medium `hot`.
Sizes by the taps behind a pipe (basin and sink 0.07 l/s, toilet 0.13, others 0.15) and how many of them run at once in homes, at 2 m/s at most: 16x2 for a
bathroom's end, 20x2 up to 0.6 l/s of taps, 25x2.5 up to 1.36, 32x3 up to 4.9. The figures are handbook values and the curve is that of DIN 1988-300 as
handbooks quote it; the standard itself was not read. W0591: no way to a tap. Plan (cold green, hot orange), `heat --pipes`, takeoff (`cold-16x2`, `hot-16x2`)
and IFC have them like those for heating. No pressure, no circulation, no sign-off.
```
shaft soil within bath.nw+(150,-450) .. bath.nw+(450,-150) levels L00..L01 for drain     # the casing of a stack
```
Waste goes from every point for it (see Points) to the next `shaft … for drain` (or `waste`) that opens the level: under the slab, the shortest way square to
the axes, through walls and never through a column. Without such a shaft no pipes for waste are laid. Sizes by the units behind a pipe (toilet 2.0, basin 0.5,
shower 0.6, others 0.8; handbook values from EN 12056-2, the standard was not read): 50 up to 1.5, 75 up to 1.9, 110 from one toilet up to 25, then 160.
It falls 20 mm on a metre. In each such shaft one stack goes from its lowest level (`levels B01..`: down to where it may leave the house) to 500 mm over the
roof, its own vent, in one size: 75 up to 9 units and no toilet, 110 up to 64, 160 up to 361, 200 up to 1024 (what 1.5, 4, 9.5 and 16 l/s are for homes, as handbooks have it from
the same standard). Over the shaft it goes on through the rooms there. W0593: a stack ends over a room. W0592: somewhere pipe and fall need more than there is between the slab and the ceiling below that place (deepest at the shaft, so a strip there may be enough): the `drop` of their
`finish … ceiling`, 400 mm where none is written; under the lowest level nothing is asked. In plan (brown), `heat --pipes`, takeoff (`waste-110x2.7`) and IFC, there with their fall; the holes of a shaft say which one they are of, so that an import finds the same pipes again. Where a room below has no ceiling, `check` ends with a note that names it with the `drop` that would do, or with the metres seen where `rule room height` leaves no ceiling; less than 300 mm is no matter. `heat --pipes` says the ceiling that hides the pipes and one that hangs lower than they need, and for each level how much they need under its slab: the least `drop`. Waste goes round a beam under the slab where that is not much longer; one it has to go through is told (W0594). A stack that would end over a room goes on in the next `shaft … for drain` that opens the same level and goes lower (homes over a garage or a shop): under the slab there, sized by all that comes down; without one W0593 tells. The drain in the ground is not looked at.

Where pipes of heating, cold and hot water cross in a floor one goes under the other, down 20 mm before it and up behind it, in 3D and IFC too: hot under cold, cold under heating, and in works what is new under what stands. `heat --pipes` says for each level how often, how deep that reaches and what there is over the core of the slab, and in which room one still touches another as it comes up to a tap. Each kind of pipe has its own line beside a wall, and only its ends are at the face of the wall.

To see all found pipes: `preview <model> --services [--level L00 | --shot street] -o pipes.png` draws the building faint and over it heating (red, back blue), cold water
(green), hot (orange) and waste (brown), radiators in light red; `build <model> --glb pipes.glb --services` the same in 3D, the pipes in a node `pipes` of their own; `Pipes` on the page.

## Homes
```
space living within A/1 .. B/2 as flat-1.living     # rooms with one name before the dot are one home
home flat-1, flat-3 type A                          # the same rooms, turned or mirrored
home loft type D joins L04..L05                     # one home on two levels
home * type B                                       # all others
```
A home needs no line of its own: rooms with one name before the last dot on one level are one, if a living room (`living`, `lounge`, `day`) is
among them or a line names them. A space `flat` that has no rooms yet is one too, and so is a whole house whose rooms have no dots. The last line that
names a home gives its type. `2+1` is counted, never typed: bedrooms and studies, then living rooms.
`bimowl homes <model> [--json] [--csv out.csv]` prints for each type how many there are and on which levels, net and gross area, balconies and the sides they
look to (glass and outer doors by true north, `up` for skylights, those with a tenth of it or more), then the mix, net to gross and the share of the floor. How areas are measured: docs/RULES.md.
`bimowl areas <model> [--json] [--csv out.csv]` adds up what is built, level by level: homes, rooms, stairs, lifts, shafts, balconies, and what nobody has named (docs/RULES.md, What is built).
```
unit shop-1, office-2                               # owned by themselves, like the homes, which need no line
unit flat-1 on L01 with store-1, garage-1           # rooms elsewhere that go with it: one unit, each room once
shares 1000 by gross                                # parts of the land; also by net, by equal
```
`bimowl areas <model> --units [--json] [--csv units.csv]` lists each unit: net, gross, balconies, what goes with it, its part of what is common, all of it, its share of the land.
E0111 no such room, E0102 a room that goes with two units or a line with more than one unit before `with`.
`homes --sun` adds the hours of sun in the living rooms on 21 December, 21 March and 21 June, from `site latitude … longitude … north …`. A room has
sun while the middle of one metre of its glass has it, at the inner face of the wall, 1.2 m over the floor (0.3 m over a higher sill); looked at every five
minutes. At a skylight it is looked at from the middle of the pane. In the way are the building itself and the `site neighbour` lines; the sky is clear, the horizon open; trees, railings and screens are left out.
A high summer sun that only falls on the floor just behind the glass does not count, so a south window in a thick wall can have nine hours in December and none in June.
Geometry only: no glare, no energy, no proof for an authority. `homes --prices <book>` lists a price for each home (docs/PRICEBOOK.md, What a home is offered for).
`draw <model> --home flat-1` (`L02/flat-1` where several levels have one) is the sales plan: the home cut out of its floor, columns, concrete and (in a building without
them) brick from 190 mm black, other walls grey, shafts white and crossed, its rooms numbered from the entrance with an arrow at that door, net and gross
area, and where it lies on the floor. A home on two levels gives two sheets. Floors show their finish if they have one, or `--by use`. `draw --level L02 --colour warm --by home` tints the homes
of a whole floor. The entrance is the door from outside the home whose name has `entr` or `main` in it, else one from a hall of the building, else the widest.
`bimowl catalogue <model> [--cover street.jpg] [-o flats.pdf | folder]` puts them together: a cover (your picture, or the building drawn), a page for each type with all homes
of it and the mirrored ones, a table of all homes with areas, balconies, sides and page. An example with six types: examples/bend.
`--prices <book>` adds what each home is offered for by the `price home` lines, `--sun` the hours of sun in the living rooms on 21 December and 21 March; the
page of a type says from and to. Neither is there unless asked for. `board` takes both too: under a home and among the figures.
`bimowl catalogue <model> --web [--prices <book>] [--state <file>] [-o page.html]` makes the same as one page for a phone (docs/WEB.md, A page to choose a home on).
`homes.state` beside the model says what is sold, a home (or `flat-1`, `L02/*`) a line, as `L01/flat-1 sold`; the last line that fits counts, all others are free.
E0210 a line that cannot be read, W0206 a line for a home that is not there. The model itself never says it: a sale is no part of the building.
E0147 a mark that is no SVG file. `-o name.pdf` (or `--pdf`) writes any drawing as PDF at true scale, several sheets as pages of one file.
E0111 no room of that name, E0102 a home in two lines, W0555 two homes of one type that differ (sizes by more than 0.05 m2 and half a per cent, or distances
between their rooms by 60 mm), W0556 a room to live or sleep in that belongs to no home. The warnings come only in a model with `home` lines.

### Boards

```
board sales modern A1 title "Living at the bend": shot street, plan L00, home flat-4, view south, figures
board floor: plan L01, section S1, view east, figures
```

A board is one sheet that shows the project. The line names what stands on it, never where: the first `shot` is the large picture, the rest stands in rows
below it, as large as the paper allows and at a scale one finds on a ruler. `calm` (default) is paper with wide margins, `modern` a dark band and a picture to
the edges; `A3` (default) or `A1`. `shot` a shot of the model, `plan` a coloured floor, `home` the plans of one home, one for each of its levels, with its rooms, `section`, `view north|south|east|west`
one side straight on in its colours, `figures` storeys, floor and facade area, homes, and how many requirements of `brief.req` are met.
`bimowl board <model> [<name>] [--pictures <folder>] [-o sales.pdf | sales.svg | folder]` writes them. Rendered pictures are taken from the folder by the name of the
shot (`street.jpg`, `bend-street.png`); without one the shot is drawn. E0148 something the model does not have.

## What lies between
`bimowl qto <model> --by between [--json]` adds up walls, slabs, doors and windows by what is on their two sides: uses of rooms, `home` where two homes or a home and a room of all meet, `outside`, `earth`, or `no room`
(a shaft, a place no `space` names). `corridor | home: wall W21 7053.5 m2 (78), door D100 686.4 m2 (312)`; floors read `living over shop`. `bimowl show <model> 'L00/wall/*'` tells the rooms on the sides of each. Areas of walls are net; floors count to their own edges.

## Fire
```
type wall W20 thickness 200 material masonry fire REI 90 by "report 2024-118"   # as a test of its maker says; also slab, column, beam, door, window
rule door fire min EI 60 between home, lobby and others             # one of these on the one side; also after `and`
rule wall fire min EI 60 between home and others                    # another home, a stair, a shop: any room not of the same home
rule door fire min EI 30 between home and corridor by "BYY 47"      # uses of rooms; also `outside`
rule slab fire min REI 60 between home and home
rule column fire min R 90 [for C40] [from 5 storeys]                # or `from 21500 high`: mm from the ground to the eaves; without `between` every element of the kind
```
Letters are those of EN 13501-2 (R carries, E closed to flames, I cool behind), minutes 15 to 360. bimowl never works out minutes from layers: what no type says is not known. W0609 names each type that says less than asked where it stands, or nothing:
once for each rule and type, with how many. Between `plant` and `others` lies any room of another use. IFC has it as `FireRating` of walls, slabs, columns, beams, doors and windows and brings it back; lists of doors and windows and `qto` show it.

A compartment is found, not drawn (D-274): rooms are one where they lie open to each other, a wall ends more than 60 mm under the slab with no beam on it, a floor has a hole between them (as round a stair), or the wall, floor, door or window between them says less than asked.
```
rule compartment fire min EI 60                 # what its borders hold; EI 30 without it. Doors 30 less where 90 or more are asked
rule compartment area max 2000 for office       # m2, of those with such a room; W0610 says which is larger and what joins its rooms
rule compartment levels max 3 [from 8 storeys] # or `from 21500 high`
```
`bimowl fire <model>` lists them, the largest first, with their uses, levels and what in them is open or too weak; `--minutes 60` asks for other minutes. `bimowl draw <model> --level L00 --fire` draws them: walls and doors in the colour of their minutes with their class, red where less than asked (a weak door in a wall that holds, or what W0609 finds), under each room its compartment; also as DXF (layers `A-FIRE-0030` to `-0120`, `A-FIRE-WEAK`). Shafts that are no `space` are taken as closed; smoke, sprinklers and seals round pipes are not looked at.

Ways out for the people of the `people` lines:
```
rule exit stair max 60 [for office]        # persons for each 500 mm of width of the stairs of a level; the strictest of the uses on it
rule exit door max 100                     # the same of the doors to the outside, where a level has some
rule exit count min 2 from 50 people       # exits of a level; one line for each number of people
rule exit apart min 0.5                    # two of them, by the diagonal of its corridors (without any, of its rooms)
rule exit dead max 15000                   # mm of a corridor from which there is but one way
rule exit swing max 50                     # persons a door to the outside may open against; `into outside` on its line turns it
rule exit protected min 1 [from 5 storeys] # stairs of a level in a compartment of their own (see Fire); W0612
```
`bimowl ways <model> --people` tells for each level how many take which exit and what that carries, and how many the busiest other one takes when it is lost; W0611 where a level lacks width, exits or distance. People stand evenly in their rooms and walk to the nearest exit; each level counts for itself, as codes have it.
`bimowl draw <model> --level L01 --ways` draws the way from the farthest place of each room with its length, and at each exit its width, its people and how many another takes when it is lost (layers `A-EGRS-WAYS`, `A-EGRS-EXIT`).
`bimowl ways <model> --jupedsim <folder>` hands the same floors and people to JuPedSim, which walks each person by itself, `bimowl fire <model> --fds <file>` the shell to FDS, which reckons smoke (docs/FIRE.md).
`rules tr` takes the limits of the Turkish regulation (docs/RULES.md, Fire). Whether a building meets a law is for those who sign for it (D-009).

## Sound
```
type wall W20 thickness 200 material masonry sound Rw 54 C -1 Ctr -5 by "report 311"   # dB, as a laboratory test of its maker says; also door, window
type slab S20 thickness 200 material concrete sound Rw 55 C -1 Lnw 78 dLw 22           # Lnw: steps on the bare floor, heard below, less is better; dLw: what a floating screed in it takes away
finish bedroom floor carpet dLw 24                           # what a covering takes away of steps; of the two only the better counts
rule wall sound min Rw 52 with C between home and others     # Rw + C (talk, music); `with Ctr` (traffic, bass) or neither. `for`, `between`, `from` as for fire
rule door sound min Rw 34 between home and corridor
```
Nothing is worked out from thickness or weight: a type without `sound` says nothing. `check` tells W0613 where a type keeps out less than asked or does not say it, once for each rule and
type, with the two rooms of the first. **These are dB of the part alone.** In a building sound also goes round it, through floors, side walls and gaps, so what one measures from room to room
(`DnT,w`, `R'w`, the values of most regulations) is lower: a wall that meets its number here has not met such a rule. A door in a wall is judged by itself, not the wall with the door in it.
```
rule quiet bedroom, class from lift, riser, wet, plant   # what may not lie beside, over or under what; more lines add up. `rule quiet none`: not asked
```
Before anyone types a dB `check` looks at the plan (W0614). Without the rule it asks for rooms to sleep in: no lift shaft, no riser (a shaft for water, drain or air), no plant, gym, music, workshop, restaurant,
canteen, bar, club, cinema or pool beside, over or under them, and no wet room (bath, wc, shower, laundry, kitchen) of another home beside or over them. In a house of one home its risers are its own and not asked. A wall or floor whose type says `sound` is left to its dB; a lift and a riser are
told all the same, for they shake the wall. Class rooms, meeting rooms and homes over shops are asked only by a rule.
```
rule room sound min DnT 52 with C door 38 between home and others   # from room to room, in the building; `door`: where one is between them. `with Ctr` or neither, `between`, `from` as above
rule room steps max 54 of home, others over home                    # L'nT,w in the room below, less is better
```
These two are held against what `bimowl sound` reckons (W0615), the strictest line that fits a pair: a value too low is told, also one that is "at most"; that nothing is told is no proof. Rooms of a rule that stand open to
each other are told too, but not those of one home. `rules tr` has the limits of the Turkish regulation ([Rules](RULES.md#sound)); it says nothing until a type says a dB.

`bimowl sound <model>` tells how much quieter it is from room to room through wall, door and floor together, and how loud steps from above are ([Sound](SOUND.md)); `--csv <file>` has each part between two rooms in a row.
`bimowl draw <model> --level L00 --sound` draws walls and doors in the colour of their dB, red where a rule asks more, and under each room `D 50, L 54`: the least DnT,w to a neighbour and the loudest steps from above. `dLw` of a `finish` stays in the text and is not in the IFC.
IFC has the values as `AcousticRating` of walls, slabs, doors and windows (`Rw 54 C -1 Ctr -5`); `Rw 54 (-1;-5) dB` of other programs is read, a number without `Rw` is not. `qto` and the lists of doors and windows show them.

## Services
```
needs bath, wc water, drain               # uses, then what they need from a shaft
needs kitchen water, drain, gas
rule room shaft max 6000 [for drain]      # mm; a line for one medium goes before one for all
rule room height min 2500 [for corridor]  # mm clear; a line for one use goes before one for all
rule wet over not bedroom, living         # wet: a use that needs water or drain
```
`check` warns once per cause: W0530 a room with no shaft for a medium on its level, or one farther
than the rule; W0531 a wet room over a room of a named use, on the level below. The distance is the
shortest in plan between the edges of room and shaft, so no pipe can be shorter. bimowl has no
limits of its own (D-094): without the rules it only asks for a shaft. `bimowl services` lists the
shafts per medium with their rooms, and wet rooms with nothing wet under them. Nothing is sized.
Plant rooms are spaces: `space plant within …`, with their share in the brief (docs/BRIEF.md).
E0102 said twice, W0005 a use no space has.

### Ducts, pipes and trays
```
type duct SUP section 500x300 medium air          # width x height; or diameter 200; sleeve 25
type pipe WW diameter 110 medium drain material plastic
type tray T30 section 300x60 medium power
```
In a template or override, on the level whose rooms they serve:

| Line | Name |
| --- | --- |
| `duct SUP along B from 1 to 3 offset 1500 under beams [gap 50]` | `B.1-3` |
| `tray T30 along B, C above ceiling as tray` | `tray.1`, `tray.2` |
| `pipe WW from A/1 to B/1 to B/3 under slab as waste` (one run with its bends) | needs `as` |
| `duct SUP from shaft riser through corridor to office-1, office-2 under beams as sup` | needs `as` |

`from shaft` places a run by the rooms it passes, without a coordinate. It leaves the shaft, follows
the middle line (the longer way) of each room of `through` in turn, and a branch square to it ends in
the middle of each room of `to`. Without `to` it goes on to the far end; without `through` it goes
straight into rooms beside the shaft. The first room touches the shaft, each next one the one before
(a wall between is fine); rooms of `through` are rectangles. Runs in one place lie side by side,
50 mm apart, in file order: the first on the left as one walks away from the shaft (only runs that leave it by the same side
count there). A branch that would meet a column stands beside it. Where branches
cross another run, give one of the two a larger `gap`. E0133: no such shaft on the level, the shaft
is not `for` the medium of the type, rooms that are no neighbours.

`under slab` hangs the top of the run under the lowest slab over its way, `under beams` under the
lowest beam or slab over it, `above ceiling` lays its foot on the highest `finish … ceiling` of the
rooms it passes; `gap` (50 mm if not given) lies between. One run has one height. W0532: nothing
there to keep close to. `qto` gives length along the centre line and `surface` (outside, without
ends) by type. Bends are straight pieces that meet; nothing is sized.

Whether they fit, `check` says: C0001 a run through a beam, slab, column, stair or another run; W0533
one that comes through the ceiling of its room; W0534 a room lower than `rule room height min`,
measured from its floor to the ceiling, the slab above or a run that hangs lower (beams are not
counted; without the rule nothing is said); W0535 a run through a bearing wall without an `opening`
that takes it. A run that crosses a wall cuts its own hole, with no line for it: as large as the run
and the `sleeve` of its type on each side (mm, 0 if not given); holes that meet are one. Takeoff,
preview, sections and IFC have the hole. None is cut where a run ends in a wall or lies along it
(C0001), in glass walls or in walls `under roof`. `services` lists the lowest clear height per level
and what makes it, and the holes per wall type, bearing walls first; sections show the runs they cut, each with its type.
`draw --level L00 --colour warm` (or `fresh`, `grey`) gives a plan for a brochure: rooms coloured by use, or
by their `finish … floor` with `--by finish`; furniture, shadows, names and areas where nothing stands, a
legend. Names come from assets/rooms.txt in the `language` of the model; `label` replaces one; a use that is
not listed is written as it stands. `render --plan L00` puts the level itself, cut and in daylight, under the
same names, doors and legend; every piece has its drawing from above, floors of boards, tiles, stone, carpet or deck
their pattern in true size, laid along the longest side of the room; floors show their finish, or the colour of the use with `--by use`. Errors: E0033 unknown language, E0102 said twice, W0005 a use no space has.

`draw --level L00 --services` puts the runs of a level over its plan in grey, each once with type, size
and the height of its underside over the level (`SUP 400x150 +2930`); `draw --all` adds one per level with
runs. In GLB, `preview` and `render` a round run is round and mitred, and a run without a `look` has the
colour of its medium (air, water, drain, heating, gas, power, data; `look air colour "…"` changes it,
`look steel` on the type shows the metal).
IFC has them as duct, pipe and cable carrier segments with an axis, a body, their section and length,
in one distribution system per medium and shaft.

`draw --level L00 --tell` and `--room kitchen --tell` (`--site`: the plot, `--all`: every sheet) say the sheet in at most 15 lines instead: each room with its size
and place, and on each side its neighbours, doors and windows; a room by its walls, with what is at each from left
to right in mm. Floors of many rooms are told by homes and uses. `draw … -o plan.png` (or `--png`) gives a sheet as a picture, 1568 points on its longer side unless `--width` says
otherwise: for an agent to look at, where an SVG file is only text to it. Photographs in a sheet are a grey field in it.
`draw --all` writes the set of drawings, `draw --all --pdf` as one file: a cover with a picture (the building
drawn, or `--cover picture.jpg`) and the list, 001 the plot, 101 … plans, 201 … services, 301 … foundations,
401 … sections, 501 … elevations, 601 … lists. Plans share one scale, sections and elevations one that is no
larger. Sheets are A3; `--paper A1` (or `A2`) allows larger ones where A3 is too small for 1:100. What `title`
does not say is not on the sheet, and no date is made up. With `language tr` or `de` titles, notes, lists, title
block and cover are in that language, with a decimal comma (words: assets/sheets.txt and rooms.txt; a name neither
has stays as you wrote it, or give it a `label`); file names and CSV stay English. `--dxf` and `--dwg` have border and
title block round the building in model space (layer A-ANNO-TTLB) and a cover without the picture. Errors: E0102 a second `title` line.

`draw --all --since <old>` (or one sheet) puts a red cloud round what a sheet shows otherwise than the sheet of
the model `<old>` did, in SVG, PDF, DXF and DWG (layer A-ANNO-REVS). The cover says for each drawing how many places
changed, `none`, or that it is new or gone; `title issue "B"` in both models makes the title block say
`B (since A)`. What counts is what one sees, not how it is written: dimensions, axes and moved texts alone make no
cloud, and a change that no sheet shows (a load, a price) has none: `bimowl changes` tells it.

## Massing and stages
```
massing retail within A/1 .. F/4 level L00       # start of line; or a region name
massing office within tower levels L01..L07      # one space per level: L01/space/office
```
Massing gives gross areas per use before anything is drawn (`bimowl qto --by use`), shows as
boxes in `preview`, and counts in the brief. It holds on a level until that level has spaces of
its own (`space` or `rooms`), so the lines can stay in the model as the first intent. `as <name>`
tells two of one use apart. While massing holds anywhere, `check` prints the stage and the open
levels (empty, massing, frame, typical floor) and what comes next.

## Options
```
option wide-bay                                 # start of line; the lines below are indented
  let bay = 9000                                # another value for a `let` of the model
option low-floors
  levels L01..L29 from 5400 step 3200 use typical   # replaces the line that starts with L01
  level RF at 98200 use roof
```
An option changes nothing until it is asked for: `--option wide-bay` applies it for one run on
every command that loads a model, and `bimowl compare` puts the model and its options side by
side (areas, facade, concrete, cost, brief, clashes). It holds only `let`, `level` and `levels`;
a level the model does not have is added; `--set` wins over an option. `check` resolves every
option and reports what is wrong in it. Errors: E0029 no such option, E0102 defined twice,
E0027 a `let` the model lacks; W0003 an option that changes nothing.

## Works on a building that stands
```
override L00                                    # above the line: the building as it stands
  wall W10 along B from 1 to 2 as middle
  door D90 in middle at 1000 as kitchen
works                                           # below it: what is done
override L00
  remove wall middle                            # its door goes with it
  wall W15 from B/1+(1000,0) to B/2+(1000,0) as beds
  opening size 2400x2200 on A between 1 and 2 at 5000 as terrace   # broken through a wall that stands
```
The line `works` stands alone in the main file; what is above it (imports too) stands, what follows is written as
always: new elements, `remove`, `replace`, types, levels (a `level` that starts with the same name takes the place
of the old one, a `shaft` that of the one with its name: a storey less, a lift that ends lower). Doors, windows and voids that stand stay where they were, and go with their wall or slab; `replace window * with F15`
puts the new one over the middle of the old one. Every command works on the state after; `--before`
gives the state before. `draw --level L00 --works` is the plan of the works: grey stands, yellow with a dashed edge comes
down, red is new; `--section S1 --works` and `--elevation north --works` show the same upright: a new window is a yellow piece of its wall with red lines
in it, levels that go have a dashed line. A level that goes has its plan (one whose name another level takes on: `RF-before`). Furniture is left out but for
what is fitted (kitchens, wardrobes) or has water. `--level L00 --works --services` adds the pipes that were found: grey stays, dashed goes, red is new with its size; where only a part of the way is the same, that part stays. A pipe to a piece that stays where it is keeps its way, its size and its fall, and new ones join it; one too thin for what joins it is replaced (`heat --pipes` says how many metres). New waste that would come in lower than what stands has a pipe of its own to the shaft. `draw --all` has one of each level, section and side with works (701 …), beside the drawings of the state after. `build --glb works.glb --works` is the same in 3D (with `--services` the building is faint, and in it the pipes that stay, go and are new), and the web page shows before, works and after, each with its pipes. `show . 'L00/pipe/*'` says of a pipe that was found what it carries, from where, and through which rooms. `bimowl works` lists what comes down and what is new, with quantities and cost of each; `cost` and `schedule` price only that.
A room that stands and gets another ceiling, paint or skirting pays for that alone (`L00 finish hall: ceiling board`); another floor makes it a new room.
Furniture and radiators go with a room that is removed; `check` names them.

An element stands if one of its kind and type is at the same place, whatever its name or level. A wall or slab of the
same type in the same plane stands as far as both states have it: a new opening is a piece broken out, a door
removed a piece filled in. Another type, height of a column or place is taking down and building anew.
A lift stands where its car stands: with other stops, or a shaft with other levels, it is under `altered`, and its new doors and holes are new (no quantity of its own: put such work into the price book by hand).
A room that grows or shrinks is new or gone as far as its floor is: floor, paint and ceiling count for that share. In IFC `Status` is EXISTING or NEW (`build --before`:
EXISTING or DEMOLISH), of terraces too. Not looked at: whether what stands can bear it, props, order of the work. Errors: E0149 `works` in an imported file or
`--before` without it, E0102 a second one; what is wrong only in the state before begins with `before the works:`.

`bimowl changes <old> <new>` says what is different between two states of one model, such as two issues:
levels, axes, what is defined anew, elements that are new, gone, moved, of another size, type or name, then
quantities and, with a price book, cost by item. An element is the same by its id; one that stands where one
that is gone stood, of the same kind and type, is `renamed`; a room without a name that grows is the same room. Holes for runs in a wall and finishes are told too. Heights count from the level. The old state comes from git:
`git worktree add ../issue-1 <tag>`. The same change on many levels is one row, 20 rows a part (`--all`, `--json`: all).

## Rooms
```
region flat within A/1 .. B/2 south 5100
template typical
  rooms in flat along y wall W10: day rest, service 1700             # south to north
  rooms in flat.day along x wall W10 height 2600: bedroom 2500, living rest min 3000
  rooms in flat.service along x wall W10: hall 3500, bath rest       # splits `service` again
  door D80 between flat.hall and flat.bath into flat.bath            # on the wall they share; its leaf opens into the bath
  opening between hall and living size 1800x2200                     # `flat.` may be left out
```
`rooms in <region> along x|y [wall <type> [height <mm>]]: <usage> <mm>|rest [min <mm>]
[max <mm>] [as <name>], …` (in a block) lays rooms side by side, west to east or south to
north, with partitions between them. Sizes are clear widths: half of each wall standing on the
region's edges is taken off first. Rooms with `rest` share what is left; without one the sizes
must fill the region. Spaces are called `<region>.<usage>` (`.1`, `.2` if a usage repeats, or
the `as` name), partitions `<region>.<room>-<room>`. A use with a number is that use: `bedroom-2 3000` is a second bedroom. A room may be split again; its parts keep
the first region's name and replace it. `remove wall flat` removes all partitions of `flat`.
Homes laid out alike take one line: `rooms in flat-1, flat-2 along …` splits each of the regions, and `door D90
between hall and bath into bath of flat-1, flat-2` (or an `opening`) stands in each, called `flat-1.hall-bath`, ….
A room the region does not have, as a `corridor` beside it, is the one of that name on the level.
A space may lie inside a larger one of another usage (rooms of a flat): areas in briefs and
budgets then count it once. Two areas: `area` is the outline as drawn, mostly to the middle of the walls; `net_area` lies between the walls
and leaves out columns and holes in the floor, as in `bimowl homes`. Plans, lists and `--tell` say the net one, the IFC has both, a brief
asks for either: `require space type living net_area >= 25 m2`. Errors: E0125 rooms too long or short for the region, E0126 a room
under its `min` or over its `max`, E0111 no such room or no wall between two rooms.

A room under a pitched roof (on its level, or on the next with no floor under it, as over a knee wall) goes up to that roof and into
its dormers: its `volume` is so counted, `heat` counts the gables, cheeks and fronts round it, a dormer's window is daylight of the room.
`high_area` is what of its net area is at least 1.80 m high (or `rule room headroom min 2000 [for living]`): in quantities, briefs, `homes`, the IFC
and, with a dashed line from where on, on the plan; `rule room area min` looks at it. Round roofs do not count for this yet.
Knee walls lower than the cut of the plan (1.20 m) are drawn as cut, like the low ends of gables.

## Furniture
```
furnish living: sofa on south, coffee-table before sofa, armchair x2 beside coffee-table, rug centre
furnish bed-1, bed-2: bed on west, nightstand x2 beside bed, wardrobe along east
furnish bath: bath on north, toilet on east from south 300, basin on west
```
`furnish <room>[, <room>]: <piece> [x<n>] <place> [gap <mm>] [as <name>], …` (in a block) puts pieces
into rooms: into the space of that name, the only one that ends in it (`living` finds
`flat-1.living`), or the only one of that use (`lobby` finds `A-1.B-3` with `space lobby …`; doors `into lobby` too). No coordinates: a piece goes by a wall of the room or by a piece written before it.

| Place | Where it stands |
| --- | --- |
| `on south [from west 300]` | its back to the longest wall there, in the middle or that far from an end |
| `along east` | the same, as long as the wall (wardrobe, kitchen) |
| `centre [look south]` | in the middle of the room |
| `before sofa` | in front of it; a seat turns round to face it (`chair before desk`) |
| `beside bed [north]` | next to it, `x2` one on each side; seats beside a table turn to it |
| `x6 around table` | the long sides first, then the ends |
| `chair x2 across desk` | on the other side, facing who sits at it: visitors |
| `desk x14 spread by 6 [look north]` | evenly over the floor, in islands of at most six back to back; `table x3 spread`: one by one. What stands along a wall, written before, keeps its floor; for rooms with four corners |
| `over table` | above its middle: `pendant over table` |
| `under east-2` | at the wall under the window of that name on its level: `radiator under east-2` |

What goes by several written at once goes by each of them: after `desk x14 spread by 6` a `chair before desk` stands before
every desk, after `table x3 spread` there are twelve with `chair x4 around table`; `table.2` is one of them.
`gap` is the distance to the wall or piece; the usual one is taken without it (400 before a sofa, 50 at
a table). Pieces are called `<room>.<piece>` (`.1`, `.2` with `x2`, or the `as` name). Known pieces:
sofa, armchair, coffee-table, table, chair, bed, nightstand, wardrobe, shelf, lowboard, kitchen, desk,
toilet, basin, bath, shower, rug, round-table, floor-lamp, pendant, plant, art, mirror, panel, curtain, corner-sofa, corner-kitchen, office-chair, open-wardrobe, washer, balcony-set, planter, lounger, parasol, bench, radiator, manifold, boiler, tank, cooler, air-unit, and `box` for whatever has no shape here. `type piece SOFA3 shape sofa size 2400x950 height 780 look linen`
is one of your own: `size` is width x depth; `type piece sofa size 2600x950` changes the known one.
An `air-unit` brings air from outside: `air 1200` are the m3/h it moves, `recovers 75 percent` the heat it gets back (docs/HEAT.md, W0624).
A `space terrace` (or `garden`, `patio`, `court`) in the plot beside all floors stands on the paving or the ground there, and what `furnish` puts in it: `dining-table centre as t, chair x6 around t, parasol over t`.
A `panel` (upright slats with a line of light above) and a `curtain` line a wall up to the ceiling at
most; what stands `on` or `along` that wall stands before them. A curtain hangs open beside each
window of its wall, or closed where there is none. `art` and a `mirror` hang with their middle at 1500, a mirror of 1400 and more stands low, a `pendant`
1600 above the floor on a cord. `floor-lamp`, `pendant` and the line of a panel shine in pictures
with `mood dusk` or `overcast`. A `round-table` under 600 high is a coffee table.
A `corner-sofa` and a `corner-kitchen` turn a corner: the short arm stands at the end that `from <side>` names
(`corner-kitchen on north from east 0`), and what is `before` them stands before the long arm.
They are in plans (layers A-FURN, P-FIXT), GLB, pictures, IFC and the takeoff (count), and bear and
weigh nothing. From an IFC of ours they come back where they stood, with maker, code and price of their type; furniture of other tools is a `box` with its name and size. Errors: E0111 no such room, E0142 no such piece before it
in the room or no such window, or one removed that others go by; W0540 no place (no wall to that side, too many chairs):
such a piece is counted, but not drawn or exported.

`check` looks whether the rooms can be used:

| Code | When | Default, and where it is from |
| --- | --- | --- |
| W0541 | a piece stands in a wall, a column, a stair, a shaft or another piece, or reaches out of its room; the message has the millimetres to move | pieces may touch; rugs, art, panels, curtains and pendants take no floor, but a panel or art may not cover a door or window |
| W0542 | a door leaf opens against a piece, a column, a stair, a shaft with no walls of its own or the leaf of another door, or one stands right before the door, as a stair does that is lower than one's head | the leaf as the plan draws it; 300 deep on both sides, 800 wide or the door less 100, beside a column 600 (bimowl's own guess) |
| W0543 | the way through a room, between its doors and to its pieces and windows, is too narrow | corridors 900 (NKBA kitchen guidelines: walkway 36 in), else 600 (bimowl's own guess) |
| W0544 | too little free before a piece, or behind a chair that stands at a table or desk | kitchen 900 (the same 36 in); toilet, basin, bath, shower 530 (IRC R307.1: 21 in before a toilet or lavatory); wardrobe 500 (own guess); chair 240 (NKBA: 32 in from the table edge) |
| W0595 | a piece under a slope where one cannot stand up (beside a bed, before a wardrobe, basin, toilet, kitchen or washer, in a shower) or sit (chair, sofa) | 1800 to stand, 1300 to sit (bimowl's own guess) |

`rule room passage min 1200 [for corridor]` and `rule piece front min 1070 [for kitchen]` (a shape or a
type) replace these. They are habits of planning, not your code: look up what holds where you build.
Rooms without furniture are looked at only for the way between their doors. Not looked at: doors that hit
each other or a wall, a door over a stair well, how comfortable a room is.
Where moving a piece clears the room, the hint has its new place: ``the room is fine with `table on west from south 700 gap 900` ``.

Other words for pieces, rooms and materials are understood too (assets/words.txt): `washing-machine` is a `washer`, `couch` a `sofa`,
`bathroom` a `bath`, `brickwork` is `masonry`; a type, room or look of your own by that name goes before.

A first layout comes from a command, which writes the lines above:
```
bimowl furnish house                                  # what it would write for every bare room
bimowl furnish house living --for 6 --write           # seats for six, written into the model
bimowl furnish house living --as living,dining --for 4 --write
bimowl furnish house open --for 14 cafe --for 8       # one `--for` is for all rooms of the call, of several each for the room before it
bimowl furnish house living kitchen wc bed-1 bed-2 --for 3 --as living,dining,bedroom,child --write   # a home for three: a double bed in the largest bedroom, children in the others, one toilet, one table
bimowl furnish house living --for 4 --anew --write    # in place of the lines that furnish it; radiators, meters and the like stay
bimowl furnish house bath --with shower,washer --write     # pieces the set lacks, for one room; a shower in place of the bath
bimowl furnish house bath --pipes                     # of all layouts the one whose waste hangs least low under the slab
bimowl furnish house bath --pipes --write             # that one, with a shaft if it needs one, in place of what stands there
```
Several rooms in one call: each takes the uses of `--as` that suit it, the others keep their own. Rooms go by name or usage; `--level L01` picks one level. A room made by a template gets its lines there,
so all its levels have the same furniture, and a level where that does not do is named.

| Set (`--as`; else by the usage) | What is in it | `--for`, and what counts without it (bimowl's own guess) |
| --- | --- | --- |
| living, waiting | sofa, rug, coffee table, armchairs or a second sofa; living: a lowboard across | seats: 1 per 5 m2, 2 to 5 (at most 8) |
| dining, meeting | a table, chairs round it; meeting: a lowboard | seats: 1 per 2.5 m2, up to 6 and 12 (at most 16) |
| kitchen | a run along a wall without a door, a table with chairs | seats: 1 per 3 m2, up to 6; none under 6 m2 |
| bedroom (bed), child, study | bed, nightstands, wardrobe; BED-90, desk, wardrobe; desk, shelves | people: 1 under 9 m2, else 2; others 1 |
| bath, wc | bath or shower, toilet, basin (HAND, 450 wide, where no other fits); toilets, a basin for two | toilets: 1 per 5 m2, 1 to 4; in a home 1 |
| office | from six on in islands of up to eight (`spread`); fewer, or where these have no place, by the windows, by the other walls, then in double rows | desks: 1 per 6 m2, up to 40 |
| private, or an office named private, director, manager, boss, partner, chief, ceo | a desk (DESK-18) from which one sees who comes in, a chair, two for visitors, shelves | |
| cafe (canteen, restaurant, bistro, break-room) | a kitchen along a wall, tables for four (TABLE-4, or TABLE-4L with all at its long sides) spread over the rest | seats: 1 per 3 m2, 4 to 60 |
| reception (lobby on the ground floor) | a counter that looks at the entrance, seats to wait | seats, as living |
| hall (entrance, foyer, or a hall of a home with a door out of it) | coats (COATS, an open wardrobe 900 wide), shoes (SHOES, 350 deep), a mirror, from 7 m2 a bench | |
| landing (other halls of a home) | a console (CONSOLE, 350 deep), a mirror | |
| utility, laundry | a washer, a dryer beside it, a cupboard (CUPBOARD) | |
| store, storage, pantry | shelves | shelves: 1 per 2 m2, 1 to 4 |
| dressing, closet | rails (open wardrobes) along the walls, a tall mirror (GLASS) | rails: 1 per 3 m2, 1 to 3 |

A place is taken only if W0541 to W0544 have nothing against it, no tall piece stands before a window and
190 mm are free on both sides of a toilet. A set gets smaller, or leaves pieces out, before it is squeezed
in, and the command says so (`no room: 3 of 24 desks left out`; `wardrobe left out: it fits without desk`, or that the slope or the walls have no place for it). Sets that share a thing, such as
the seats of `reception,waiting`, have it once. The same room always gets the same layout.
Rooms that have furniture are left alone, and what stands in the next room beyond an open side is not seen.

`--pipes` goes on where no layout of a bath or wc lets ceilings hide its waste in the rooms below (`rule room height`): it tries
a shaft of 300 x 300 `for drain` every 150 mm along the walls of the room, on both sides of them, on all levels with rooms over and under it, clear of doors, windows,
stairs, beams and what stands there. The best three are told as lines, `cased` with the thinnest wall there is, with a layout for each, the drop and what the shaft takes
of which room; those that stand free in a room come last. None is told that brings a warning the model did not have. For air: `bimowl air --shaft`.

`--dressed` adds what makes a room look lived in, if the checks have nothing against it: a panel behind
the sofa, curtains, a lamp, a plant, a picture, a pendant over a dining table.

## Points
```
points kitchen, L01/bath: socket x2 on west from north 450 height 300      # on a wall; heights over the floor
points bath: water of basin height 600, no socket of basin                 # change one of a piece, take one away
points living: light over table, light centre, no switch                   # at the ceiling; one of the room itself
```
What the plumber and the electrician bring to a room, on the sheets of its walls (`draw --room`) as signs with their heights and a legend,
in `--tell`, and counted by `qto --by point`. Pieces and rooms have the usual ones without a line: a basin cold and hot water (`hot`) at 550, a drain
(`waste`) at 500, a light at 1900 and a socket at 1100 beside it; a toilet water at 200 and a drain at 180; bath, shower and washer theirs; a kitchen water and a drain
at the sink, a fixed connection (`power`) for the hob and sockets at 1100 over the worktop, not in front of a window; a desk and a lowboard sockets and `data`, a nightstand
and a floor lamp a socket; a pendant a light. A room without a pendant has a light in its middle, each room a `switch` at the handle of a door and a socket under it (not in a bath
or toilet). None is put into a door, a window or a wall of glass, nor a socket within 600 of a bath or shower. A `light` or `switch` of a line takes the place of the room's own.
Sorts: water, hot, waste, power, socket, switch, light, data (or what one calls them: `drain`, `outlet`, `heater`). `on <side>` is the longest wall to that side as for furniture, `from <side> <mm>` counts from its end to the middle of the point,
`x2` puts them side by side, `as <name>` names it. These are usual places, no design of circuits or pipes (D-009). With a `points` line in the model all points are in the IFC as
small boxes (IfcOutlet, IfcSwitchingDevice, IfcLightFixture, IfcPipeFitting, IfcJunctionBox); without one and without a `fuseboard` there are none, and an import of ours finds the lines again from them. Errors: E0111 no such room, E0142 no such piece in it;
W0575 no place (no wall there, a door or window), W0576 a socket or switch within 600 mm of a bath or shower.

`bimowl light <model> [--lux 300 | --lamps] [--json]` tells for each room how bright its lights make a table in it, on the mean: their light spread evenly under the ceiling goes straight to
the table (750 high) and from surface to surface, by the size and height of the room and the colours of its ceiling, walls and floor (`finish`; 70, 50 and 20 % given back where nothing is written).
A light counts 1500 lm, bimowl's own guess, and 80 % of it is left after some years; `--lux` says how many lumens it lacks to be so bright. No daylight, furniture, floor lamps or glare,
and no number of what a room needs: none was read in the text of a standard. What the lamps give and take is said by types:
```
type lamp light lumens 1200 watts 10            # every light that names no type
type lamp SPOT lumens 600 watts 7
type lamp DOWN file "lamps/down.ies"            # lumens, watts and size from the file of its maker, beside this file
type lamp cove lumens 1000 watts 11             # each metre of a lit border (`finish … cove`); it lights the ceiling
points bath: SPOT x2 on north height 2400, SPOT centre, SPOT of basin            # a type in place of `light`; `of`: that of a piece, where it is
points bath: SPOT over basin                    # the light a basin has becomes a SPOT, as with `of`
points wc: SPOT                                 # one alone hangs in the middle
points living: SPOT x6                          # rows under the ceiling, half a step from the walls, inside a border, off the
                                                # void of a stair; they go round the other lamps and beams under the ceiling (W0575 where they cannot)
points office: PANEL for 500 lux                # as many as make it so bright with the other lamps, a few more where that makes even rows
rule room light min 100 for living              # lux; W0604 where the lamps of a room make less
rule room daylight min 2 for living            # percent of the light outside that half of the room has; W0632 where it is less
rule room sun min 2 on 03-21 for living        # hours of sun on that day (21 March without `on`); W0633 where it has less, and what is in the way
rule room light even 0.4 for office             # the darkest place by the mean; W0607 where it is less
rule room light glare max 20 for office         # how much its lamps with files dazzle (see below); W0608 where it is more
rule light watts max 500                        # all lamps together, `for office` those of a use; W0605 where they take more
rule light watts max 5 per m2 for office        # in each room; a use with a line of its own keeps to that
```
Where `for … lux` makes a room half as bright again as asked (one lamp too strong for the smallest of several rooms), `light` says it and how many lumens would do. Air that leaves a room by found ducts does so beside its lamps.
A lamp is a `spot` in the ceiling (90 mm) unless its type says `shape ring size 600`, `panel` (600), `line` (1200) or `pendant` (400): the plan of ceilings draws it in that size, with a legend of types, counts, lumens and watts.
`bimowl light <model> --lamps [--json]` is the list to order from: each type with its count, watts and rooms. The takeoff counts the same (`qto`, kind `lamp`; `map LAMP lamp type SPOT measure count` prices them; in `works` a lamp of another type in the same place is a new one), and an IFC of ours carries them
(`Bimowl_Lamp`: flux, power, shape and size of each light) and brings them back.
`file` takes IES LM-63 and EULUMDAT (.ldt) files, which makers offer for each lamp; what the line says itself counts more, and W0606 tells where it is more than a tenth off or the candela of
a file do not make its lumens. E0150 names a file that is not there, or its line that cannot be read. `bimowl light --file lamps/down.ies` tells what one holds: lumens, watts, beam, size.
`bimowl light <model> --day [<room>]` tells how much daylight comes to the table: percent of the light outside under the overcast sky of the CIE,
through windows, doors and walls of glass and skylights; of a room a map of percent. Glass lets 70 % through, what is frame is taken off; walls,
roofs, balconies and `site neighbour` stand in the way. Ceiling, walls and floor throw light back as their `finish` does, the ground 20 % of it; a house
outside is an eighth as bright as open ground would be. Trees, screens of blades, curtains and furniture are left out.

`bimowl draw <model> --level L00 --day` draws it: curves of 0.5, 1, 2, 3, 5 … percent over the plan, under the name of each room what half of it has;
`bimowl build <model> --no-ifc --glb day.glb --day` lays colours on the floors.

`bimowl light <model> --sun [<room>] [--on 03-21,06-21]` tells the hours of sun of every room with a window, of paving and of pools, as
`homes --sun` does for living rooms (21 December, March and June without `--on`); of one room also from when to when and what is in the way
longest. It needs `site latitude … longitude …`; a clear sky, no trees.

`bimowl light <model> --year [--hours 8-18] [--json]` tells what the lamps take in a year if they burn every day in these hours, and what daylight
saves of it: all lamps of a room are off while the sky makes half of it as bright as `rule room light min` asks (as its lamps do, without one). It needs
watts of the lamps, `site latitude … longitude … zone …` and `site sun <12 kWh/m2>`, and is a first estimate: no sun straight in, no blinds.
`heat --year` keeps its own fixed W/m2 for people and lamps.

`bimowl light <model> --points [<room>]` tells how bright it is from place to place: least, mean, most and how even in each room, and a map of numbers of one. Each lamp shines as its file says, one without by the cosine;
lines and panels are cut into small pieces, walls and columns stand in the way, and floor, walls and ceiling throw light back in patches, by their colours. The points lie at the height of a table, 500 mm and more from walls.
`bimowl draw <model> --level L00 --lux` draws it: curves of 100, 200, 300 … lux over the plan, the mean (least-most) under the name of each room; also as DXF (layer `E-LITE-LUXX`) and PDF. `bimowl build <model> --glb light.glb --lux`, and `Light` on the web page, colour the floors in eight steps from dark violet (under 50 lux) to yellow (1000 and more); a click on a room says how bright it is.
No furniture, daylight, glare or light through open doors; a lit border shines evenly up to the ceiling.
`bimowl light <model> --choose lamps --room office --lux 500 --even 0.6` tries every file of a folder in that room, in as many even rows as it takes, and lists count, watts, lux and how even, the fewest watts first; where that `points` line hangs lamps in several rooms (a name on two levels, or the use of another room) all have to get what is asked, and the worst is told;
where every lamp of a room has a file, `light` and `rule room light min` too take the mean of its places, else the lumens alone;
`--write` puts the first into the model: its `type lamp … file` and a `points` line. `--room L01/meeting` is the room of one level, as in `points L01/meeting: PANEL x6`.
**The whole building at once:** `bimowl light <model> --choose lamps [--write]` without a room lights every room that `rule room light min` asks light for and that has no lamps of a type yet, each by its rules (`light min`, `even`, `glare max`), and tells of each the lamp of the fewest watts and the next one, then watts in all.
Of lamps with files `--choose` and `--points` also say `glare`: the unified glare rating of the CIE by its formula, for one who sits (eyes 1200 mm up) with the back to the middle of a wall, the worst of these seats. Less is better (3 steps are just seen); it is for comparing lamps, not a proof; `--glare 20` leaves out those that dazzle more.
`bimowl light --file spot.ies -o spot.svg` draws the light of a lamp by angle.
In 3D (GLB, viewer, pictures) each has a body and a face that shines; a picture at `mood dusk` lights a room with typed lamps by just those, each by its lumens, a room without by usual ones of the picture.

`bimowl circuits` says which of them hang on which circuit. `furnish hall: fuseboard on east` puts the board of a home (`shape fuseboard`, 400x110, its top at 2000) where its circuits begin; without one they are told all the same. Lights and sockets
are apart and no circuit runs over two levels; hob, washer and boiler have one each, kitchens and wet rooms their own for sockets, the other rooms follow one another by nearness from the board on. At most 9 lights, or sockets in 7 places, hang on one, or as many as `rule circuit lights max 6`, `rule circuit sockets max 5 for kitchen` say (of rooms on one circuit the least counts). `rule circuit cable max 16000` warns where the way from a written board to a point is longer (W0597). `rule circuit lights min 2` and `rule circuit count min 4 from 50 m2` (lights and sockets together, homes over 50 m2 net) are for homes: the fullest circuits are divided until there are as many, and W0596 names homes with too few points for it. The usual numbers are
those of the Turkish rules for electricity in buildings (docs/RULES.md). Where a board stands, each circuit has its metres of cable and the way to its farthest point: up from
the board to 300 under the ceiling, along walls and over doors as pipes go, down to each point (switches of its lights too), to other levels over the board or in a `shaft … for power`. `qto`, `cost` (`map CABLE cable
measure length`, or `cable sockets`) and `changes` have them as `cable lights`, `cable sockets`, `cable machines`. After `works` a light, switch or socket stands that is where one was (30 mm), and so does cable that lies where one of its sort lay; `bimowl works` says for the electrician which
circuit gets what, in which rooms, and how much new cable, and the takeoff of the works has that cable. In the IFC a model with a board has its points, for each board an IfcDistributionSystem and for each circuit an IfcDistributionCircuit (`L1`, `S2`) with all that hangs on it. Breakers, sizes of cables and what protects a bath are for an electrician (D-009). Rooms that are no home have a board for each level.

## Products
```
type piece TOGO shape sofa size 1740x1020 height 700 model "files/togo.glb" maker "Ligne Roset" code "TOGO-2" price 98000 licence "this project only"
```
A real product is a `type piece` with any of these words; a catalogue is a file of such lines that a model
imports. bimowl brings no maker's model and fetches none: the files are yours.

| Word | What it is |
| --- | --- |
| `model "…"` | a .glb or .gltf file, from where the line is written. Pictures, films and `render --plan` show it in place of the plain piece, as large as it is; drawings, IFC and GLB keep the plain piece of `shape` and `size`, so the file is never passed on |
| `turn 90` | the file does not look to its front (+z, as the format wants): turned that far to the left, seen from above; 90, 180 or 270 |
| `scale 0.01` | metres to a unit of the file: 0.01 for one in centimetres |
| `maker`, `code` | in the takeoff and in IFC (Pset_ManufacturerTypeInformation) |
| `price` | of one, in the currency of the price book; `cost` takes it where no `map piece` of the book does |
| `licence` | your note on what the file may be used for |

`bimowl qto --by product` lists them all with their number. `check` compares the file with the model: W0545
it is more than 10 mm and 2 % larger or smaller (the hint says what to write), W0546 it cannot be read; a picture
then shows the plain piece. A style does not change a file. A basin's file hangs from the top, all else stands on the floor.

## Styles
```
style japandi                                 # one line for the whole model
style japandi: sofa sage, wood walnut         # the same with words of your own; looks or materials
style own: floor oak, fabric oat, cushion rust   # nothing but your own
```
A style sets the looks of rooms and of what stands in them where the model says nothing: warm-minimal,
japandi, stone-bronze, light-nordic, office-calm, office-club (assets/styles.bimowl). `--style <name>` tries
another one for one run with any command, such as `render --shot living --style stone-bronze`; words after `:` stay.

| Words | What they set |
| --- | --- |
| floor, walls, skirting | finishes of rooms one lives or works in (living, kitchen, bedroom, office, meeting, …), not of corridors, lobbies or cores |
| wet-floor, wet-walls | the same in bath, bathroom, shower, wc |
| door | wooden doors whose type has no look, those in outer walls too |
| wood, fabric, linen, stone, steel, carpet, sheer, clay, ceramic, paper, membrane | that stuff in all pieces; nothing in walls or structure changes |
| sofa, armchair, kitchen, rug, … (any piece but lamps) | what that piece is mostly made of; counts before the stuff |
| cushion, accent, throw, pottery | small things that only pictures have; `clay` is also their vases |

A `finish` line, a `look` on a type and a `look` line of the same name win over the style. Its floors and walls
are finishes like any other: they are in the takeoff by layer, in IFC and on `draw --colour --by finish`, and
the price book may map them. Materials of pieces stay what they are. Errors: E0143 no such style, E0016 no
such word, E0102 a second `style` line. For one room use `finish` with its name.
From an IFC the coverings of rooms (`IfcCovering` with a material) come back as finishes: a use of rooms gets what most of its rooms have, the drop of the
ceiling with it, and a room that differs has a finish of its own.

From a picture you like, let the agent read colours and materials, not things: name five to eight looks
and give them words. A photo of a room with pale oak, green velvet and black metal becomes
```
look pale-oak colour "cdb08a" rough 0.55 texture wood
look green-velvet colour "4f6350" rough 0.9
look black-iron colour "2a2a2a" rough 0.5 metal 1
look warm-white colour "ece5d9" rough 0.9
style own: floor pale-oak, walls warm-white, wood pale-oak, sofa green-velvet, steel black-iron
```
Only looks are taken over; the picture itself is not used or kept.

## Templates and overrides
```
template typical                    # elements of every level that uses it
  column C60 at */*
override L01..L10                   # applied after templates, in file order
  replace column at */* with C70    # change the type of matching elements
override L15
  remove column at B..G/2..5        # `at <refs>`: elements whose grid points are all in it
  remove space meeting
  window F15 on H between 1 and 6 each bay count 2    # overrides may also add
```
`remove`/`replace` select by `at <refs>`, by names, or `*`. A name is written as listed
(`remove window 1.C-D`); `core` also matches `core.1`, `core.2`, and `1` matches `1.A-H`; `guard*` matches all that begin so.
Grid points used by `at`: a column's intersection, the two ends of a wall or beam, the
corners of a slab or space, and the span ends of a door/window/opening placed `on … between`
(`remove window at C..D/1` removes the windows of bay C-D on axis 1).
Elements only appear inside blocks; a level uses at most one template, and a level without
`use` has only what overrides add. To vary one floor, `use` the shared template and write an
`override` for that level instead of copying the template.

## Elements (inside a block)
Each element has a stable ID `<level>/<kind>/<name>` (e.g. `L03/column/C-2`). Names come from
the placement where they can (shown below) or from `as <name>`; names must be unique per level
and kind and must not contain `/`.

| Statement | Name if no `as` |
| --- | --- |
| `column C60 at */* [lean 1500 south] [rotate 45] [height 2800]` | `A-1` per intersection |
| `wall W30 along 1, 6 from A to H [offset -150] [height 1100]` | `1.A-H` per axis |
| `wall W20 along 1 lean 500 south`, `loop …` or `circle … lean 500 out` (or `in`) | as the wall |
| `wall W20 from B/1+(0,1000) to B/2 [to C/2 …] as hall` | needs `as` |
| `wall W30 loop C/3 D/3 D/4 C/4 as core` (closed) | segments `core.1`, `core.2`, … |
| `wall W20 from A/1 arc 2000 to D/1 as front`, `loop A/1 arc 2000 D/1 D/3 A/3` | needs `as` |
| `wall W20 circle C/2 radius 6000` | quarters `C-2.1` … `C-2.4`, from the east to the left |
| `wall SKIN loop A/1 .. D/3 out 600 as skin` (or `loop` with corners, `out` moves every side) | `skin.1` … `skin.4` |
| `slab S25 within A/1 .. H/6 [margin 500]` | `A-1.H-6` |
| `footing P18 under column *`, `footing S9 under wall W30, core` (names or types) | as what is over it |
| `footing P18 under column D-1 deep 1500` (underside 1500 below the level) | as what is over it |
| `footing R12 within A/1 .. H/6 [margin 1500] as raft` (or `outline`, `circle`) | as a slab |
| `slab S25 outline A/1 C/1 C/3 A/3 as odd`, `outline A/1 arc 2000 C/1 C/3 A/3 as bow` | needs `as` |
| `slab S25 circle B/2 radius 9000` (also `space`, `void`) | `B-2` |
| `slab S20 within A/1 .. D/3 fall 33 north south [eaves 500]` (roof) | as for slabs |
| `slab V15 within A/1 .. D/3 vault 3000 along x [eaves 300]`, `slab D15 circle C/2 radius 6000 dome 4000` | as for slabs |
| `wall W20 along A, D under roof` | as for walls |
| `beam B50 along * [drop 100]` | one per bay: `1.A-B` |
| `beam B50 from A/1 to C/3 as diag` | needs `as` |
| `railing R11 along 1 from A to B [offset -1500]`, `from … to …`, `loop …`, `arc`, `circle` | as for walls |
| `balcony S15 on 1 between A and B depth 1500 [railing R11] [at 2800 width 3000] [each bay]` | `balcony.1.A-B` |
| `door D90 on 1 between A and B [at 1200 [from B]] [into hall] [hinge west] [each bay]` (the room its leaf opens to, the side it hangs on) | `1.A-B`; a second one in the bay, `at` another place `into` another room: `1.A-B.<room>` |
| `door D90 in hall at 500`, `door D90 in drum facing ne` (the part of a round wall, a loop or a chain that looks there) | that of the wall |
| `window F15 on 1 between A and H [each bay] [count 2] [sill 1000]` | `1.A-H`; `each bay`: `1.A-B`, …; `count`: `.1`, `.2` |
| `window SK9 at B/2+(0,-1500), C/2 [in roof]` (a skylight) | `B-2`, `C-2` |
| `window RB along 1, D [sill 1000]` (ribbon types only) | `1`, `D` |
| `opening on 1 between B and C size 1200x600 sill 900` | `1.B-C` |
| `void within C/3 .. D/4 [in A-1.H-6] as lift` | needs `as` |
| `space office within A/1 .. H/3 as open-s` | `A-1.H-3` |
| `stair [OAK] [width 1200] within well from south turn right [tread 280] [riser 175] [up to L02 or up half] [railing R11] as st` | two flights and a landing, or `straight` in place of `turn …`: one flight from that side of the region to the other, as wide as the region unless `width` says less; needs `as`; with a `type stair` it has its real body, a volume and a weight |
| `stair [OAK] [width 1200] from C/4+(400,-2000) to D/4+(-400,-2000) [riser 175] [up to L02 or up half] [railing R11 left] as st` | needs `as` |
| `ramp width 3500 from E/2+(0,2500) [arc 7000] to B/2+(0,2500) [thickness 200] [ease 3000 or for people] [up to L02] [railing R11 both] as car` | needs `as` |
| `dormer W15 on house to south at B, C width 1900 height 1700 window F12 [gable 60 or fall 15] [inset 1200] [offset 2000] [eaves 150] [as wide]` | `house.dormer-B.roof`, `.front`, `.east`, `.west`, `.window`, `.hole`; with `as`: `wide-B.roof` |
| `drain R100 on house [at A, C]` (gutters and downpipes of a slab with `fall` or `vault`) | `house.gutter-north`, `house.pipe-north-A` |
| `drain R100 on plate to north [at B, D] [overflow south] [fall 2]`, `… into riser-1, riser-2 …` (a flat slab) | `plate.outlet-north-B`, `plate.pipe-riser-1`, `plate.overflow-south` |
| `furnish living: sofa on south, armchair x2 beside sofa` (see Furniture) | `living.sofa`, `living.armchair.1` |
| `parking along 1 from A to F aisle north [6000] [size 2500x5000] [offset 2500]`, `from … to …` | `1.A-F` |

Meaning of the clauses:
- `fall 33 north south` (slabs): a roof that falls 33 % to each side named: one for a single pitch,
  two for a gable, four for a hipped roof. It sits on its level: its underside is there at the
  outline, and `eaves 500` carries it on past the outline, further down. `thickness` is square to
  the faces, `area` is that of the faces. The outline has straight sides and no corner that goes
  in (one slab per wing). A `void` in it has none either; it goes through upright.
- `drain R100 on house` (on the level of the roof): a gutter along each side the roof falls to, and downpipes from it, down
  the outer face of the walls to the ground, or to the roof below it. `at A, C`: at the axes named that cross a gutter;
  a gutter none of them crosses, and every gutter without `at`, gets as many as its water needs, from its left end on seen from
  outside, clear of doors, windows and balconies (`house.pipe-north-1`). Each point of a gutter drains to the nearest.
  More than a gutter or a pipe takes is W0579, a pipe before something that opens W0580. What they take is a check of common
  sense, not the design of a drain, from HR Wallingford SR 620 ("Manual for the design of roof drainage systems", 2003,
  https://eprints.hrwallingford.com/495/): a pipe a third full (10.1.1: 5.9 l/s for 80 mm, 10.7 for 100, 19.4 for 125), a level
  box gutter by its section and by how far its water runs (6.1.6: 4.7 l/s for 150x100 over 5 m, 3.7 over 20 m).
  The rain is `rule drain rain max 0.041`, in l/s on a m2 of plan (148 mm an hour, as in the examples there): put that of your
  place. Wind that drives rain on a slope, and how the water gets away in the ground, are not looked at.
- `drain R100 on plate to north` (a flat slab): outlets through that edge, and through a parapet on it, each with a pipe down
  the face outside; `at B, D` names their axes, without it there are as many as the water needs. `into riser`: an outlet beside
  that shaft, which must reach the roof and be `for … drain`, and a pipe in it to its foot. Both may stand in one line.
  Every point drains to the nearest outlet. `overflow south`: a hole of 300x100 in the parapet, 50 above the slab, for when the
  outlets are blocked; with `to north` and a parapet there is one beside the first outlet unless the line names another side.
  `fall 2` writes the percent beside the arrows on the plan; the wedge of screed or insulation is not modelled.
  An outlet takes 6.9 l/s with 35 mm of water round it, and outlets are not over 20 m apart (alwitra, Flat roof drainage, 2019,
  p. 3 and 26, https://alwitra.de/), or W0579. In a model with a `drain` line, a flat roof in a parapet (walls up to 1.5 m)
  without an outlet is W0581, a drained one without an overflow W0582.
- `vault 3000 along x` and `dome 4000` (slabs): a roof that is round, its crown so high above the level: a barrel whose axis
  runs along x or y, a cap over a circle or a rectangle. At most 0.8 of half the span high; stand it on walls of its own
  for more. It is made of flat faces of about 10°. `thickness` is measured upright, `area` is that of the faces. How thick a
  shell has to be is not looked at. Over a rectangle or a polygon a `dome` rises from every side, with an edge from each corner.
- `out 600` (a `loop` of walls with straight sides): every side so far outside. With `margin` on the slab a curtain wall runs
  past the slab edges, in front of columns: `slab S25 within A/1 .. D/3 margin 520`, `wall SKIN loop A/1 .. D/3 out 600`.
- `under roof` (straight walls): up to the roof on the same level, as a gable or a ridge wall, or else to the one on the level
  over it, as a wall between two rooms of an attic. The walls under the eaves are those of the storey below. A plain wall that
  goes through a roof is W0585, a door higher than its wall is there W0584.
- Walls of one level meet by themselves: at a corner the higher one goes through to the outer face, then one `under roof`, then
  the one written first; the other stops at it, as a low wall does that ends on a high one.
- `lean 500 south`, or `out`/`in` for a loop, a circle or an arc (walls): the head is that far beside the foot, over the
  height of the wall. Thickness is square to the faces, corners of a loop meet all the way up, quantities are those of the
  slanted wall. It takes one material or layers, no curtain wall, not `under roof` (E0110). Doors, windows and openings stand
  in straight ones only, square to the wall: `width` is along it, `height` up its slant, `sill` upright from the floor; one
  that reaches past a corner that closes in is W0503.
- `lean 1500 south [600 east]` (columns): the head is that far beside the foot. The foot is at the
  point; put what the head carries, and a column above it, at the head yourself:
  `at B/1+(0,-1500)`. The `section` is the level cut. `structure` says how hard it pushes its
  floors sideways; what holds that push is not looked at.
- `window SK9 at B/2` (no wall): a skylight, its middle over that point of the slab there, flat or falling. It lies in the
  slope, its `height` up it and its `width` level; its hole goes through upright. No `sill`, `count` or ribbon type. W0559 if
  it reaches over a ridge, a hip or the edge. It is daylight of the highest room under it, if no floor is between.
- `dormer W15 on house to south at B, C width 1900 height 1700 window F12` (on the level of the roof): a dormer over each
  axis (`offset` beside it), all from this line: a small roof of the type of the roof it stands in, a front and two cheeks of
  wall type W15, a window in the middle of the front, and the hole in the roof. `on` names a slab with `fall` to that side.
  Its window lights the room below:
  `radiator under house.dormer-B.window` there. The front stands over the low edge of the slab (its eaves left out) or `inset` so far up; `height` is from the
  underside of the roof there (the level, without `inset`) to that of the small roof, the window ends 100 below it
  (its own sill does not count; W0586 if it begins under the roof before it). `fall 10`
  (unless said) is one fall over the front, `gable 60` falls to both sides; `eaves 150`. It ends where its roof meets the
  other. E0110 if the front is too low or too narrow for the window, or it reaches a ridge, a hip, an edge or the one beside.
- `along` takes axes, ranges or `*`; `from`/`to` then name crossing axes. Without `from`/`to`
  the element spans the whole axis, split into one element per bay for beams.
- `offset` moves a wall perpendicular to its axis (+x for x axes, +y for y axes); a wall is
  centred on its line. Walls that end on that axis go on, or back, to it, and doors and windows keep their places: an outer wall
  lined inside by 166 mm keeps its outer face with `wall W30 along 1 offset 83` and `along 3 offset -83`.
- Walls and columns run from their level up to the next level unless `height` is given.
- A railing stands on the floor of its level, centred on its line; its height, posts and infill
  (bars at most 110 mm apart, glass, or open) come from the type. It is measured in metres.
- A wall type with `mullion`, `every` or `spandrel` is a curtain wall: mullions on the axes that
  cross it and between them at most `every` (1500) apart, transoms, glass, and an opaque panel of
  height `spandrel` (0) at the head, in front of the beams. Doors and openings cut it; it needs no
  windows. The takeoff gives `glass_area` and `mullion_length`.
  `panels clear x3, dark, stone shift 1` names the panels along the wall, over and over from its
  start, looks or materials; `shift` moves the row on by so many panels per storey. `spandrel 700
  dark` names the panel at the head. A look with `opacity` under 1 is glass, all else a solid
  panel; `qto --by layer` lists them (`dark on glass`, `stone on panel`), `bimowl facade` sums up.
- A wall type with `fins 50 every 600` or `louvres 40 every 300` is a screen of upright or level blades, so thick and at most
  so far apart, as deep as `thickness`: `type wall FN thickness 300 material aluminium fins 50 every 600`. It stands free in
  front of a facade (`wall FN along 1 offset -900`), carries nothing and is left out of `facade`. The takeoff gives the area
  it covers, `mullion_length` for the length of its blades, and their volume.
- A `look` is a surface: sRGB colour in quotes, `rough` (0.9), `metal` (0), `opacity` (1). Every
  type takes `look <name>`, a wall type also `outside` and `inside`; without one the surface looks
  like its material word (concrete, masonry, brick, glass, gypsum, plaster, wood, timber, steel,
  aluminium), which is a look too and can be declared anew. `outside` is the side without floor,
  or with nothing over its floor (a terrace); a wall between rooms shows `inside` twice, one with
  no floor on either side `outside` twice. On windows, doors and curtain walls `look` is
  for the frame, glass stays `glass`. Looks reach GLB and preview, never takeoff or cost.
  `texture` (brick, concrete, plaster, wood, grass, asphalt, paving, earth) gives the surface that
  pattern in `render`, in the mean colour of the look; material words have theirs already.
  `joints upright 120` (boards, seams of a metal roof), `joints lying 200`, `joints 1200x600` (panels, tiles)
  divides outer faces of walls and sloping roofs: in elevations, and in `render` with boards that are not quite alike;
  with `metal` over 0.3 a joint stands out, else it is a groove. They stand at multiples of their distance from the
  origin of the grid and level 0, so they meet from storey to storey. Nothing is counted by them, and they are not in the IFC. Errors:
  E0030 not a colour or not 0 to 1, E0129 unknown look; W0004 a look nothing uses.
- `layers` stand for `thickness` (their sum, centred on the axis; a slab hangs below its level)
  and `material`. The core is the thickest layer that can carry (concrete, masonry, brick, steel,
  timber, wood, stud; `stud 160 timber wool`: what the studs are of, timber or steel, then what is between them; timber
  takes 15 % of the layer, steel half a percent, in quantities, weight and U): it is the type's `material`, with `core_volume` in the takeoff, and what prices and structure use. The
  others are in `bimowl qto --by layer` and priced by `map … layer`. Without `outside`, `inside` or
  `look` the faces look like the outer layers. A partition's first layer is only the outside where
  the wall has one. Plans and sections fill layer by layer, with lines between them in the DXF and
  on sheets at 1:50; a slab shows its first layer above, its last below. Material words are free; known are also render, screed, stone, tile, board,
  stud, wool, eps, xps, membrane, carpet, paint, air (nothing to buy).
- `finish <use or room>, … [levels L00..L02] [floor <m>] [walls <m>] [skirting <m>] [ceiling <m> [drop <mm>] [border [<side>] <width> drop <mm> [cove]]]`: of each part the nearest line counts, a room before
  its use on a level before its use everywhere (`finish hall levels L00 ceiling board drop 230` leaves the landing alone, `finish house.hall floor oak` is one room); areas from the room as drawn;
  `walls` where a wall that is not a curtain wall stands at its edge, up to the ceiling (`drop`
  below the slab above), less doors, windows and openings; floor and ceiling less slab openings; `skirting` (80 mm high) in metres along these walls, less doors. A
  ceiling is also a body (12.5 mm) in GLB, preview and sections, and GLB and pictures show floor and walls as 3 mm coats; all are IfcCovering of the room.
  `finish living ceiling board drop 100 border 600 drop 300`: a band 600 wide along all walls, measured from their faces, hangs lower than the field in the
  middle, with an upright edge between; its takeoff has that edge too. Its lights hang in the field; its height is that of the larger part. Pipes and ducts are hidden by the part they are over.
  `border north 600 drop 300` (or `east`, `south`, `west`): a strip along that side only, from wall to wall; `check`, `show` and the hints of W0592 and W0599 name one where it would hide all that hangs there (up to 1200 wide and half of the room). `cove` lays a line of light in it (width 200 and 120 lower than the field at least): it lies in a trough 120 wide behind a lip and shines on the field through a gap of 100 or half the edge. It is in 3D, in pictures
  with `mood dusk` or `overcast`, in the takeoff (`light-strip` in metres), on the plan of ceilings and a light for the electrician (`<room>.cove`); IFC has the board with its trough, not the strip. W0600: no place for it (narrow, sloped or a hole of the slab across its edge).
  Under a slope the ceiling lies in it, `drop` measured upright, and the walls go up to it, with the fronts and cheeks of dormers; both have
  the area one would paint. The sides of a skylight are not counted.
  They have no load. W0005 a use no space has, W0526 a ceiling below a door or window head, or
  above the underside of a beam (one that hangs no lower than a `border` is flush with it).
- `site pit room 800 [slope 60 degrees]`: how the pit is dug: so much room round every footing, slab and cellar wall under the ground, sides of that slope
  (without it upright). `bimowl areas` then says the m3 dug, filled back and carried away: docs/RULES.md.
- `site` lines set the building on a plot; none of it is an element, a quantity or a cost. A
  neighbour's `size` is along the side by away from it, `gap` counts from the plot or from the far
  side of the street there, `at` from the west or south end of the side (default: its middle).
  `site trees south every 8000 height 7000 gap 2000` (these are the defaults) is a row inside the
  plot, `gap` from its edge (a side may have several rows, each with a `gap` of its own; of two trees less than 1500 apart, as at a corner, one stands); W0514 when it reaches into the building.
  `site hedge west [height 1800] [thick 600] [gap 300 [from house]] [at 0] [length 8000] [gate 1200 [at 3000]] [look hedge]`, `site fence …` (1200 high,
  80 thick, gap 50, posts and boards, look `timber`) and `site bed …` (earth with shrubs 500 high, 800 wide, gap 300, look `shrubs`) are rows along a side:
  `gap` is from the edge of the plot, with `from house` from the outer axis; `at` from the west or south end of the plot (or building) on that side, `length`
  alone stands in the middle. Paving, pools and ways go through a row, a `gate` opens it (without `at` it hangs where a path goes through, as wide as that at least; in the middle where none does); several gates are several `gate`s. They follow ground that
  falls. W0636 when hedges and fences leave no opening of 900 mm to any street. Their lengths are in `qto` and `cost` (`map … hedge`), not elements. The gate of a fence has leaves of the same boards, two over 1600 mm, and counts with its length.
- The way in: `site path to <door> [width 1400] [ramp] [look paving]` lays paving from the edge of the plot to a door of an outer wall, in line with it; nobody says where it lies, and
  it goes with the door. Where the floor is more than 40 mm higher or lower than the ground, a place of 1200 mm before the door with steps comes first (1500 mm and a ramp with
  `ramp`, or where a `rule ramp slope … for people` holds); on ground that falls the steps go on to the street. Gates, lamps, lists and cost take it as other paving.
  W0639 when paving for people comes from a street and ends at a wall while no other leads to a door.
- What keeps out of the way by itself: a tree whose trunk would stand in paving, a way or a pool, or within 500 mm of one, is not planted; a hedge or a bed within 1200 mm of the
  house opens before its doors. Paving without `at` lies before the middle of its side; W0640 when it ends before a part of a door.
- One tree alone: `site tree at patio.se height 6000`, 1500 (`gap`) off a corner (`.sw .se .ne .nw`) of `site paving … as patio`, of `pool` or of `house`; rows leave it its place.
- `draw --elevation south --garden`: trees, hedges and fences beside and behind the building, up to 7 m, and somebody 1750 tall; what stands before the front is left out. `shots` draws elevations so.
- What grows: `site trees … plant "Olea europaea"`, `site hedge … plant "Laurus nobilis" 2.5 per m`, `site bed … plant "Salvia" 7 per m2 plant "Stipa" 2 per m2`. Name and number are the
  author's, bimowl knows none. `draw --planting` marks them on the plot (T1, H1, B1) over a list with heights and numbers and what lawn, paving, water, beds and building cover; a
  set has the sheet where a plant is named. `qto` and `cost` then count trees (`map … tree`) and plants (`measure plants`).
- Lamps of the garden: `site lights paving|trees|pool|doors [north] [every 3000] [lamp POST]`, each by what it lights: posts along the longer side of paving, a spot at the foot
  of a tree, lamps under the water in the long wall of a pool, one beside each door to the garden. A side picks those there; `every` is for paving and pools; `lamp` names a
  `type lamp`, else they have bimowl's guess (500 lm 6 W, 700 lm 8 W, 1500 lm 18 W, 600 lm 7 W). They shine in pictures of the evening (`mood dusk`), stand on the site plan, count
  in `qto`, `cost` (`map … light`) and IFC; `stats` adds up their watts. W0638 when a garden has lamps and the path to the street is more than 5 m from one.
  `site pool south gap 7000 size 10000x4000 [at 2000] [rim 500] [depth 1400] [look pool]` and `site paving south [gap 0] size 15000x5000
  [at 0] [level -3000] [wall 250] [guard 1000] [look paving] [steps east] [drive west] [ramp south]` lie beside the building: `gap` from its outer axis, `size` along that side by away from it, `at` from the
  west or south end of that side (default: before its middle). A pool stands whole in a paving or beside it, both in the plot (else E0031).
  `site paving south size 9000x4000 as patio` is a region too: `space terrace within patio as terrace`, `region table of patio west 5000`.
  `depth` is that of its water: the pool then has walls and a floor of 200 mm in its `look`, one sees them through the water in GLB and pictures, and a section
  that cuts it reaches out to it and shows the ground; without it only the water is there. Neither is a quantity or a cost.
  `level` lays paving at a height of its own above project zero, a terrace or, with `look grass`, a level garden. `wall` is the thickness of the walls on
  each side where the ground is more than 200 mm higher or lower (their feet 800 mm under the lower side; none towards the building with `gap` under 500), W0569 without it. `guard` stands on them
  where one could fall 600 mm or more, W0570 without it. Plans, sections, GLB and pictures show them, `stats` and `qto` say their length, their volume and the earth dug and filled;
  `steps east [to street] [width 1200] [at 500]` are steps from that side of the paving down or up to the ground, `drive west …` a slope for cars (3500 wide), `ramp south …` one for people (1500 wide);
  `at` counts from the west or south end of that side (default: its middle), several may follow each other as the last words of the line. bimowl counts the risers and
  finds the length: risers of at most 170, treads of 300, a landing of 1200 after 16 risers, a drive of at most 15 % — its own guesses; `rule stair riser max 175`,
  `rule stair tread min …`, `landing min`, `flight max` and `rule ramp slope max 20` set yours. `to street` spreads them to the edge of the plot. A `ramp` climbs at most 8 %, and after each 500 mm of height it has a landing of 1500; `rule ramp slope max 6 for people`, `rise max …` and `landing min …` set yours,
  a rule without `for people` is for cars. With `guard` it has one on both sides however low it is: a handrail. The wall and the
  guard open there, a way that climbs has walls of its own beside it. E0031 when it does not fit or never meets the ground.
  A price book has lines for them (`map … terrace wall`, docs/PRICEBOOK.md), apart from the building; `qto --by element` and the spreadsheet list each part,
  and the IFC has them on the plot, in no storey. Read back from our IFC they have their bodies: `preview house.ifc --site` shows them with ground, streets, paving and pools, which the IFC has as `IfcGeographicElement`; neighbours, trees and the land around are not in it. Whether such a wall holds is not checked. Doors, columns and footings beside the building go by the height of a terrace there. The plan of the ground floor shows plot, paving, pools, streets and trees, cut at the edge of its sheet (on ground that falls each terrace is on the plan of the storey one steps out of, and sizes and axes go round it as far as the scale of the sheet allows)
  (whole in DXF); `draw --site` is a sheet of the whole plot with neighbours, distances to its edges and north.
  `site ground 8000 at -150 falls 3000 south` is a plane that falls 3000 mm from the north edge of the plot to the
  south edge; `at` is then its height along the outer axis on the high side, and `stats` says how high it is on both sides of
  the building. Trees and neighbours stand on it, streets run down with it, pools and paving are level at the height of the ground
  next to the building; past the plot it goes on level. Contours are not modelled.
  Which storey is above such ground is decided beside its walls: a cellar open to one side counts as a storey (`stats`, `brief`),
  its doors lead outside where the ground is within 1.5 m of its floor, and its plan shows the garden below the cut. Sections cut
  the ground, elevations show what stands out of it at each face, the site plan says how high it is at both edges. In rendered
  pictures houses, trees, lamps and grass around the plot stand on it too.
  Ground is cut out where a floor passes through it, and where it falls, through whole storeys. `preview --site` and GLB show it, `stats`
  gives its area; location and north go to the IFC. More looks: grass, earth, asphalt, paving. Errors:
  E0031 bad `site` line, E0130 said twice, or no ground or grid; W0510 reaches beyond the plot (once where walls and columns stand on its edge), W0644 the lowest floor in the air.
- A `shot` is a camera; directions are n, ne, e, se, s, sw, w, nw in plan. From outside it looks at
  the building, by default from as near as all of it fits; `distance` counts from its outer faces.
  `mood` is the light of a rendered picture: `day` (the default), `dusk` (after sunset, lamps on, the
  ground wet; `sun` then only says on which side the sky glows) or `overcast` (grey, no shadows, lamps
  on). The lamps belong to the picture and are in no other output. A picture in a room finds its
  exposure itself and shows furniture softer than the blocks of the model, boards and tiles with joints
  (floors with `texture wood`, materials with `tile` in the name), and small things that are only in the
  picture: cushions, books, a mirror over a basin, a screen on a desk. Around a `site ground` the
  picture has a town: blocks about as tall as the neighbours of the model (without any, in keeping
  with the building), trees, lamps along each `site street`, blades on `grass`. What the model says
  comes first and nothing stands between the camera and the building. These things are in no other
  output, and nobody's real street. `render --bare` leaves all of it out.
  `render --finish` may send the result to an image model of yours: docs/FINISH.md.
  In a room `look nw` stands in the opposite corner and `from <door>` in a door, looking across; a
  shot that names no `lens` gets 18 to 32 mm by the depth of the room. Films keep the plain blocks.
  Verticals stay vertical, unless `eye` is above the building: then it looks down. `sun` is month-day
  and clock time at the `site`. `bimowl shots` lists what comes out (a model without a `shot` line is seen from the side of its entrance, from above, from its garden and in its three largest furnished rooms; `--write` puts these lines in),
  `shots <model> -o <dir>` writes every shot, the site plan, the storeys and the four sides as PNG in one call, and
  `preview --shot street` draws it in perspective (no shadows);
  `render --shot street --draft` makes a photorealistic picture if Blender is installed;
  with `--services` it looks through the building at the pipes nobody wrote and the radiators, in the
  colours of the plans, on plain ground. Thin pipes are drawn thicker there, so that one sees them;
  1600 pixels at most.
  `render --path tour --draft` makes a film: the camera glides from shot to shot at one speed, and
  the film cuts where something solid is in the way or between outside and a room; a shot left on
  its own moves a little. Every shot has the same share of `seconds`. Errors: E0032 bad `shot`, mood or
  `path`, E0131 name given twice, unknown space, level or shot, a sun without `site latitude`;
  W0511 camera inside something, W0512 building not in the picture, W0513 sun below the horizon, W0643 high furniture right before the camera. Under each camera `shots` says what its picture shows (`building 45 %,
  pool 11 %, … not in it: terrace`). From outside without a `distance` it stands so that a pool on its side is in it too. In `shots` the evening has a
  dark sky, lit windows and warm rooms, and `overcast` a grey sky; faces of lamps are bright in every mood. A camera in a room stays in its corner but
  steps beside a wardrobe that would fill a side of the picture, and looks a little down where the ceiling would take more than a third of it.
- Windows and doors have a frame and panes without being told: 60 mm aluminium and a sash per
  1200 mm for windows, 50 mm wood and two leaves from 1400 mm on for doors. They show in GLB,
  preview, plans and elevations, and in the IFC with `build --detail high`; `glass_area` in the
  takeoff is the glass without the frames. E0128: the frame leaves no room for the panes.
- `opens` on a window type says how each of its panes opens; without it nothing is said. Only the lists show it, not
  the IFC nor the plans. `draw --areas` draws each storey once with its parts numbered, over tables of what is built, what counts for the floor ratio and what
  one can own; a set has it where the model has a `rule ratio`, `unit` or `shares` line. `draw --detail EW` cuts through a window of that outer wall at 1:20 (`all`: each type): layers with thickness and
  the U-value `heat` counts with, storeys that are alike once, what is left out broken; `--detail W18`, a type of window, draws
  its sill, head and jamb at 1:10. `draw --lists` draws each type of door and window once, seen from outside, over a table with sizes, sill
  (all that occur, the most common one drawn), leaves, panes, opening, material and number on each level; and a table of the rooms with area, clear
  height and finishes, where the same room on several levels is one row. The numbers are those of `qto`. Dashed lines run from the hinges to the handle;
  which side the hinges of a single door are on is not said. `--csv`: the rows, one for each type and one for each room. `--all` has the lists too.
- `draw --risers` draws heating, water and waste each from its source to the last piece, storey by storey: which pipe parts where, the size and
  the length of every piece, what each radiator gives and each tap takes. Not to scale; levels that are alike are drawn once (`L01..L26`), the sums below are those of
  `heat --pipes` and count each. Lengths for heating are those of the flow alone. Waste stacks are told at their foot (size, length, units); what else runs up in a shaft has no size. `--all` has them too, numbered from 901. A sheet `air` shows each shaft for air with the rooms it takes air from, the sizes of its ducts and the m3/h that go up.
- `draw --level L00 --power` is the plan for the electrician: signs of lights, switches, sockets and fixed connections over the plan in grey, beside each the
  circuit it hangs on (`bimowl circuits`), a dashed line from each switch to the lights of its room, the board as a box; `--tell` says it room by room. `draw --boards` draws every
  board as a diagram of one line: its circuits, what hangs on them and where, metres of cable; boards with the same circuits once. No breakers and no sizes of cables: those are for an electrician. `--all` has both where a `fuseboard` is written (plans in the 200s, boards in the 900s).
- `draw --level L00 --ceilings` is the plan of what one sees looking up, as if the floor were a mirror, so that it lies over the plan of the level: under the name of each
  room its ceiling and how high it is over the floor (`board +2640`, `slab +2840` where none is written), a line where that height changes and no wall stands, beams in sight (dashed, with their lower edge), lights with
  their distances from the walls (one in the middle has none), grilles of extract. A beam over a wall is not in sight. `--tell` says it room by room. `--all` has it, after the plans, for models with a `finish … ceiling` or a `points` line.
- `draw --room kitchen` (or `L00/bath`, `flat-1.bath`; a name or a use, all rooms it fits) draws a room at 1:20 or 1:25: its plan with a mark for each
  wall, and each wall from inside with what stands at it, doors, windows, skirting and tiles, with sizes in both directions. The plan has rows of sizes for what
  stands at the walls and how deep it is, for doors and windows, and for the room; no sizes of chairs, rugs, plants, lamps and curtains. What is too much for one sheet goes on
  several; a wall too long for a sheet is parted beside a window or a piece (`A 1/2`), and only the plan of a room too large for A3 is smaller, 1:50 or 1:100. A room with more than
  8 sheets has its walls smaller too (`--paper A2` or `A1`: larger, and more on one sheet). Rooms alike in everything are drawn once and named together. Points for water, waste, power and light have signs (see Points). Joints are 600 x 600 from the left corner and the floor, as
  in the pictures: a guess, not a laying plan. A round wall is unrolled, as long as its
  face in the room; one all the way round begins where the least is in its way. In a wall that leans the heights are upright, not along the wall. `sheets rooms kitchen, bath` in the model puts
  such sheets into `--all`, numbered from 801; E0111 no such room, E0102 one twice.
- A ribbon window has `height` and `every` (its widest pane) in place of `size` and fills its stretch
  of wall, past the columns: `window RB along 1, D` takes the whole wall on each axis, `on 1 between A
  and C` and `in <wall>` a part. No `at` or `count`. It stops at the wall that meets its end; where the
  ribbon of the same type and sill in that wall comes to the same right-angled corner, both go round it
  with one post. The takeoff and IFC list a type per width (`RB-17700`).
- A balcony hangs on an outer axis: a slab `slab/balcony.1.A-B` reaching `depth` beyond the outer
  face of the wall there, and with `railing` three railings `.1` to `.3` on its free sides. `at` and
  `width` place it in the span; `as <name>` replaces the word `balcony`. It is no floor area:
  `compare` lists it apart. `remove balcony 1.A-B` (or `*`) removes slab and railings together.
  Errors: E0127 an inner axis, or a balcony that does not fit.
- Slab tops are at the level elevation. A beam belongs to the level it carries; its top is
  at the level elevation minus `drop`.
- `on` takes exactly one axis (write one line per facade).
- Doors, windows and openings sit in a wall: `on 1 between A and B` finds the wall on axis 1 (or the side of a `loop` up to 500 beside it)
  covering that span, also a side of a `loop`; `in <wall>` names it (without `as` the door or window has the name of the wall). `at` is the distance from the axis named first (here A)
  to the near jamb, whichever way the wall runs; `at 1200 from B` counts from the other one. With `in <wall>` or between
  two rooms it counts from the wall's start, or from the end you name: `at 300 from north`. Without `at` the element
  is centred. `in drum facing ne` (n, ne, e, se, s, sw, w, nw) is for walls of several parts and for curved ones: the door is in the
  middle of what looks that way, in the part that does. A circle asked so has its four walls meet 22.5 degrees further round, so
  that none of the eight directions is at a joint; `in drum.1 at 2000` on the same circle then counts from there. `each bay` repeats per bay (`at` then counts in every bay), `count n` puts n evenly spaced per bay (or span).
- A door leaf opens to the side the plan draws, the same for all doors of a wall; `into <room>` names the room (or a region without one, such as that of a stair) it opens to,
  one of the two beside it. `hinge west` (or north, south, east) says on which side of the door the leaf hangs. IFC tells both
  (`OperationType`, seen from the door's own placement). A bath off a narrow hall opens into the bath. W0542 says where a leaf meets something, and with which jamb (`hinge`),
  how much further or to which side the door is free; that has been tried against all else on the level.
- `void` cuts the slab that contains it, or the slab named with `in`. Voids and wall
  openings are both counted as `openings` in the summary.
- Overlapping solids are reported by `bimowl clash`; a door over a window is not checked yet.
- A stair `within` a region turns: one starts from the side named, goes up to a landing at the other end and comes back to
  the right or left (default right) of the first flight. bimowl works out the steps; the landing takes what is left of the length.
  The region is the hole in the floor (`shaft stair-well within well levels …`); leave 1200 of floor before it. E0145 says how
  long or wide the region has to be: with 3 m storeys 2400 x 3440, with 3.6 m 2400 x 4000.
- A stair climbs from its level to the next one unless `up to <level>`; `from`→`to` is its
  walking line; its width defaults to 1200. A stair on the top level is an error, so a roof
  level usually has only a slab and parapet walls (`height 1100`).
- `railing R11 round flight as guard` stands on the edges of a hole (a region, or `A/1 .. B/2`): not along a wall or another guard within 350 mm, nor where a stair
  arrives or the next one starts. Its parts are `guard.1` to `guard.4`.
- `railing R11` in the line of a stair or ramp gives it guards that climb with it, 30 inside its
  edge: along the well of a stair that turns, else on both sides; `left`, `right` or `both` after
  the type (as one climbs) say otherwise. On the outer side of a stair that turns the guard goes round
  the landing. They are `st.right.1`, `st.right.2` … (one in a line: `st.right`), go with their stair, and
  count along their slope. `check` names a side with nothing to keep one back (W0577).
- A ramp is a sloping slab along its centre line, on the finished floor at both ends; `arc 7000`
  bends it as in walls, up to one turn. The slope is that of the centre line; the inner side of an
  arc is steeper. Whether a car can take the bend is not checked. It
  goes up like a stair, so a ramp into a basement is written on the basement. It needs a `void`
  above it until a car fits under the slab, and no beam across that is too low. Limits:
  `rule ramp slope max 15` (per cent, W0520; the Turkish parking regulation, as changed in 2021,
  allows 15 in public car parks and 20 in a building's own) and `rule ramp headroom min 2100` (mm
  above the ramp, W0521; bimowl's own value; under slabs, beams, ducts, pipes and trays). Look up your local rule.
- `ease 3000` makes a ramp half as steep for 3 m at both ends, and the rest steeper. Where a slope
  begins or ends by more than 17.8 % at once the belly of a car touches: 120 mm of air under 2700 mm
  between its axles, 4 x 120 / 2700 (W0626; bimowl's own car; `rule ramp break max 15`), on ramps 2200
  wide or more.
- `for people` makes it a ramp one walks or wheels up: straight, with a landing of 1500 after each 500 mm
  of height (`rule ramp rise max 350 for people`, `rule ramp landing min 1800 for people`), 8 % at most
  (W0520; `rule ramp slope max 6 for people`) and `rule ramp width min 1200 for people`. Limits without
  `for people` are for cars and do not touch it (W0005 where a model has ramps of the other sort only). Two ramps and a floor between them turn: `up half`.
- `arc 2000` after a corner of an `outline` bows the edge to the next corner: its middle is 2000 mm
  outside the straight edge (`arc -500`: inside). `circle <point> radius <n>` is a whole circle.
  IFC and DXF get true arcs. Everything else works with chords at most 10 mm off that enclose the
  true area, so areas and volumes are those of the arc. Plans tell each radius once.
- Walls and railings bow the same way: `arc 2000` before a `to` puts the middle of that stretch
  2000 mm to the right of the straight way (`arc -500`: to the left), in a `loop` outside of it.
  Doors and windows go `in <name>` with `at` or `count`, measured along the arc; `on <axis>` finds
  straight walls only. A curtain wall has flat panes between its mullions, all alike. The radius is
  at least 500 mm.
- A beam that ends at the foot of a column of the storey below that leans ends over its head: `beam B40 along 1` follows
  the heads. An upright column or a second one with the same foot leaves it at the point. A beam may also name the columns
  it lies on, `beam B40 from leg-1 to leg-2`, and have several parts: `from A/1 to leg-1 to D/1 as edge` is `edge.1`, `edge.2`.
- `beam B40 from A/1 arc 2000 to D/1 as bow` is one beam over all the columns under it; its spans
  are measured along the arc. Twisting is not looked at.
- `parking` is a row of bays side by side: the line is their back, `aisle` the side cars come from
  and how wide it is to be (6000 if not said; W0522 if something stands in it, or if you ask for
  less than 5000, a rule of thumb you change with `rule parking aisle min 4500`), `size` the width
  along the row and the depth of a bay. A line in a wall means the face of the wall. You do not
  count bays; on the storey at the ground a row may lie on the plot beside the building (`offset 6000`), clear of trees and pools: as many as fit stand between the columns, walls, ramps, stairs, voids and rows
  written before; `bimowl qto` and the plan say how many. The sizes are bimowl's own defaults.
- `check` drives a car into each bay with cars in all others: from each `site street` (from all
  sides without one) over the plot, through openings and doors at least 2300 wide and 2000 high, up and
  down the ramps (W0625 names the bays it does not get into and why). `bimowl cars <model>` tells for
  each row how: forwards, backwards, or only backing up on the way there. The car is 4800 x 1800 mm
  and its outer corner turns within 5800 mm (`rule parking turn min 6000`); these are bimowl's own, as
  is the 2200 mm it needs of a ramp. The ground outside counts as level and free but for trees and pools;
  two cars that meet, the way out and comfort are not looked at. Where a car passes but does not turn in,
  the hint names the column or wall without which it would (each near one was tried) and about how much
  is lacking. `bimowl draw <model> --level B1 --cars` (in `--all` for each level with bays) draws the strip
  the car sweeps into the worst bay, and a cross on bays nobody gets into (layers `A-PRKG-WAYS`, `A-PRKG-NONE`).
  W0627 names bays with less than 500 mm to walls or columns on both sides of the car.

- `bimowl access <model>` tells which rooms one reaches on wheels, from each `site street` (from all
  sides without one) over the plot, paving and its drives, through doors, along ramps and by lifts; `check`
  does so for a model with `rule room step max 20 [for office]` (W0628). A door needs 800 mm clear (its
  size less 100), what stands leaves 700 between, a slope climbs at most 8 %, a stair ends the way: bimowl's own numbers
  for a chair of 700 x 1200 mm, no standard's. Each bar is told once, with the rooms behind it,
  on the way that has the fewest. A home counts as one, by the room one reaches first.
  The force a door takes and the size of a lift's car are not looked at, nor furniture on the way.
- `rule room turn min 1500 [for hall, lobby]` asks for a free circle to turn in, in each room of these uses, `for one wc`
  in one of the building; `rule lift turn min 1500 [for P8]` before the door of a lift on each floor, its middle at most
  half of it beside the door. W0629 says how much lacks and which piece of furniture stands in it. Doors count as shut; a circle may
  reach into the next room where no wall is; rugs and what hangs do not count, a basin one could roll under does.

- `rule parking count min 4 for chairs` asks for bays with room for a wheelchair beside the car: 3300 wide or more
  (bimowl's own: a car of 1800 and 1500 beside it; `rule parking width min 3500 for chairs`), and
  `rule parking lift max 15000 for chairs` for the way from them to the nearest lift, over no ramp for cars and no other bay
  (W0631). Such a row is a line of its own: `parking along 3 from F to G aisle south size 3700x5000`. `bimowl access` says the metres
  of each row, and whether the car of a lift takes a chair: 800 x 1200 inside, a door of 800.
- `bimowl draw <model> --level L01 --access` (in `--all` where `rule room step` asks for ways on wheels) draws the shortest way into each room
  from where one comes onto the floor, the circles to turn in, the bays for chairs with their way to a lift, and a cross on each room without a way.
- `rule door beside min 500 [for D90]` asks for so much free width beside the handle, 1200 mm deep, where the leaf opens to (W0630),
  so that one in a chair pulls it open; the hint says whether the other `hinge` leaves room. Doors that slide, have two leaves or are lower than 1700 are left out.

## Rules
```
rules tr                                        # the limits of a country: `bimowl rules tr` prints them
rule room area min 12 for one living            # m2 net of walls; `one`: a home needs one like that
rule room headroom min 2000 for living        # under a slope its area counts from this height: 1800 without a rule
rule room width min 3000 for living, dining     # narrow side, mm net
rule room way max 30000 for office              # to a stair or outside, walked from the farthest point: `bimowl ways`
rule room step max 20 for office                # reached from the street on wheels, no step higher than this: `bimowl access`
rule room turn min 1500 for one wc              # the circle one turns in on wheels; `rule lift turn min 1500` before lifts
rule door beside min 500 [for D90]              # free beside the handle on the side the leaf opens to, 1200 deep
rule door width min 900 [for D90]               # in the clear; also height
rule stair width min 1200                       # also riser max, tread min, landing min, step min … max … (two risers and a tread)
rule stair width min 1000 for home              # one inside a home; also riser, tread, landing … `for home`
rule stair flight max 17                        # risers without a landing; `rise max 3000`: the height of them
rule stair headroom min 2100                    # over the steps, under the floor above: 2000 without a rule (W0554)
rule stair riser max 160 without lift           # only if the building has none; also `from 4 storeys`
rule railing height min 1100 [for R11]
rule ramp width min 2750                        # also slope, headroom, break
rule parking width min 2400                     # also depth, aisle, turn (radius of the car that is driven in)
rule ratio not stairs, lift, shaft, balcony max 20 percent of home   # what does not count for the floor ratio: docs/RULES.md
rule cars 1 for 3 homes up to 80 m2            # m2 gross; `rule cars 1 for 40 m2 of shop, office`: against the bays drawn (W0622)
rule trees 1 for 30 m2                         # of plot beside the building, against `site trees` (W0623)
rule room height min 2600 for office by "our standard, 2.1"   # `by` on any rule: comes back in the hint
```
W0547 names what misses its rules, once for each element, once for a type of door or railing (doors of shafts for pipes do not
count). Without a line nothing is said: bimowl has no such limits of its own. A line of the model wins over the same line of the
pack; E0144 no such pack. W0548: a stair stands behind walls and no door leads to it on
one of its levels. The home of a room is what stands before the last dot of its name (`flat-1.living`), else its level.
What a pack covers, and that it proves no compliance: docs/RULES.md. The other rules: Services, Furniture, Diagnostics.

## Diagnostics
Every error is `file:line:col severity CODE message`, often with a `hint:` line. Syntax codes
are `E00xx` (`W00xx` warnings); name and placement errors are `E01xx`. Fix the first error of a
line first: a line with an error is skipped, the next lines are still checked. A message
ending in `(×N)` comes from a template line and occurs on N levels.

`bimowl check <file|dir>` (a directory means `<dir>/main.bimowl`) prints the diagnostics and
one summary line such as `ok: 32 levels, 1,464 columns, …`; exit code 1 on errors. `--recount` lists instead the lines where
`at` counts from another axis than before 0.1.0.
`bimowl edit types.bimowl --line 4 --old '…' --new '…' floors/typical.bimowl --line 4 --old '…' --new '…' --check . --final` changes
lines of several files in one call, all or none; `edit . --rename S22 S20` gives a type another name wherever the model says it (not in
comments, a brief or a price book). With `--check` it also tells how many of the warnings stood there before.
`bimowl check <model> --mend` tries the hints that are an exact change (a door `into` a room, so many millimetres further, a stair of two flights)
and keeps what makes warnings go and brings none; `--write` puts them in. Before a building over a car park is drawn `bimowl cars --grid 28` (`--within 50x40` metres, `--column 600`) tells the smallest grids that hold so many bays with a ramp and a core. `bimowl cars <model> --lay <level>` lays out rows of bays, and a straight ramp with its hole, guard and gate if none leads there; `bimowl structure <model> --mend` gives slim types the sizes their hardest-worked members ask for; `bimowl core <model> <region>` lays out a stair, a lift and a lobby
in the walls of an empty core, which it writes too where none stand on the region, and up to a flat roof with a small house over the stair (`--no-roof`: not): it tries the sides they can stand on and takes the way `check` has least against, a door to a hall before one to a room.

After resolving, `check` lints the geometry (skip with `--no-lint`); warnings sit on the line
that made the element: W0501 collinear walls overlap, W0502 wall end on nothing (end walls on
walls or columns), W0503 door/window/opening past a joined wall end, W0504 column on no
column, bearing wall or held beam, W0505 spaces overlap, W0506 stair without a slab void above, W0507 element more
than 1 m outside the grid, W0508 railing without a floor beside it,
W0509 balcony without a door to it, W0557 balcony behind doors without glass from a room with no window to that side and no skylight, W0559 skylight over a ridge, a hip or the edge of its roof, W0560 columns on the highest level that carry nothing, W0561 doors, windows or openings of a wall that overlap, W0562 no way from outside to a stair on the ground floor but through a home (a balcony is no entrance; in a model of one home any outer door will do), W0563 bedroom one reaches only through another bedroom or any room only through a bath (what lies behind a bath: another bath, a sauna, a dressing room, a plant room), W0564 hole with nothing over it above a room (a stair or ramp through it, or walls on two sides, are a reason for it), W0565 door or window of an outer wall under ground that falls, W0566 stair without floor to stand on before its first or after its last step (800 mm, or its width if that is less; a wall, a railing, another flight or the edge of the floor is there), W0567 wall that ends at the glass of a window (one of three panes or more has a post to end at), W0568 stair with steps higher than 220 mm or less than 200 deep, unless a `rule stair riser` or `tread` says what is allowed, W0571 door that leads over the hole of a stair or into the air (one falls more than 600 mm; not at a lift or a shaft for pipes, nor where a railing stands before it), W0572 more than 400 mm of the edge of a hole in the floor of a room where one falls as deep and no wall, railing or flight stands within 500 mm (beside the last flight of a stair as well), W0577 the same along the side of a flight or ramp (not its landing), where one falls as deep on what lies beside it, W0573 no way on foot from a `site street` to any door, or to one that looks at the street: a step of more than 200 mm, a wall or a guard is in the way (ground steeper than 1 in 5 is no path, but for its last metre at the street), W0574 window that begins lower than the kitchen, wardrobe, shelf or washer before it, or than a desk where the sill is above 300 mm, W0575 point without a place, W0576 socket or switch near a bath or shower (both only of `points` lines), W0510 element beyond the plot,
W0511 to W0513 shots, W0514 trees, W0520 ramp too steep, W0626 ramp that breaks too sharply at its ends, W0521 too low above a ramp, W0522 parking aisle too narrow, W0523 row without a bay, W0625 bay no car gets into, W0627 bay where no door opens, W0628 rooms one does not reach on wheels, W0629 no room to turn, W0631 too few bays for chairs or too far from a lift, W0630 no room beside a handle, W0525 window or door cut off by the roof,
W0527 outer glass wall that stops short of the slab above, W0528 something in a shaft, W0529 no way into a shaft, W0530 room without a shaft near, W0531 wet room over a dry one, W0532 run with nothing over it, W0533 run through a ceiling, W0534 room lower than the rule, W0535 run through a bearing wall, W0536 column or wall ending above the ground on nothing, W0537 column a few mm proud of an outer wall, W0538 beam far wider than its column, W0540 piece of furniture without a place, W0541 to W0544 rooms that cannot be used (see Furniture), W0539 room nobody can enter: no way through doors, `opening`s down to the floor or open sides to a stair, a ramp, a stair well or lift, or the ground outside (rooms with no wall between them count as one; walls round a stair need a door too), W0526 ceiling below a door or window head or above a beam underside, W0515 beam end on nothing, W0516 slab side free for more than
a bay, W0517 bearing wall on nothing (a parapet may stand on a floor), W0637 one of masonry, 150 mm or more, that goes over more than 2 m without a wall or beam under it, W0518 slim and W0519 thick members (pre-sizing), W0550 footing that presses the soil too hard, W0551 column or bearing wall on the ground without a footing, in a model that has some, W0558 footing that presses on the soil beside a deeper one, W0579 more rain than a gutter, an outlet or a downpipe takes, W0580 downpipe before something that opens, W0581 flat roof in a parapet without an outlet, W0582 without an overflow, W0553 corridor one reaches only through an office, a bedroom or another room of somebody, W0554 too little height over the steps of a stair, W0555 homes of one type that differ, W0556 room of no home.

`bimowl structure --loads` follows rough loads down for pre-sizing: each piece of floor, wall and
beam goes to the nearest column or bearing wall below, to about 125 mm; unfactored, in kN. Own
weights come from the material word (kg/m3: concrete 2500, masonry and brick 1800, gypsum 900,
plaster 1300, glass 2500, wood 500, steel 7850, aluminium 2700, render 1800, screed 2000, stone
2600, tile 2200, board 750, studs 40 over their layer, wool 60, eps 20, xps 35, membrane 1100,
carpet 300), layer by layer, or `density` on a wall, slab,
column or beam type; a panel of a curtain wall named by a look counts as glass; where a slab, beam and
column overlap, all count. Floors add
`load <use>|* live 3.0 dead 1.5 [on L01..L05]` in kN/m2; bimowl has no values of its own. A room
without a line takes that of the space around it, then `*`; a line with `on` beats one without.
Balconies and roofs take `*`. Furniture weighs nothing of its own: it is part of the live load. Not in it: live load on stairs and ramps, wind, earthquake, anything on the
lowest level's ground. W0005 a use no space has.

`forms <topic>` ends with what each pack of `rules` asks of stairs, doors, rooms, lifts or bays, so that it is known before the first line is drawn.

`check` and `test --final` end with `try:` lines where one command does what is still to do: `core` for a region `core` in a building of three
floors or more without a stair, `cars --lay` for a floor of 300 m2 or more under the ground without bays, `structure --mend` for two slim
types or more. In this order: the bays go between the columns that stand, and sizes come last.

Pre-sizing (W0518 slim, W0519 all of a type thick) compares beams, slabs and columns of concrete and
timber, and bearing walls of timber and masonry, with rules of thumb; a quiet result does not mean a
member is strong enough. Change a limit, for all or for some types (then also for steel and the like). A
rule without types is meant for concrete: of timber and masonry it makes limits tighter, never wider:

| Rule | Default | From |
| --- | --- | --- |
| `rule beam span/depth max 14 min 5 [for B50]` | 5..14 | EN 1992-1-1 table 7.4N (max) |
| `rule beam bending max 2.4` (transfer beams) | 0..2.4 N/mm2 | 0.167 of 25 N/mm2 concrete at 0.9 of the depth, by 1.4 for the loads |
| `rule slab span/thickness max 30 min 12` | 12..30 | EN 1992-1-1 table 7.4N (max) |
| `rule slab punching max 0.6` (floors on columns without beams) | 0..0.6 N/mm2 | EN 1992-1-1 6.4.4 for 25 N/mm2 concrete with 0.5 % of steel, by 1.5 for links or studs, by 1.4 for the loads |
| `rule column push max 0.35` (leaning columns) | 0..0.35 | lean by height, about 19 degrees; bimowl's own guess |
| `rule footing pressure max 200 [for P18]` | none: W0550 needs it | the soil report |
| `rule footing slope max 58` | 0..58 % | IBC 1809.6: 30 degrees between the lower edges of two footings |
| `rule drain rain max 0.041` (gutters and downpipes) | 0.041 l/s on a m2 | the examples of HR Wallingford SR 620; your own from the weather service |
| `rule column stress max 10 min 1` | 1..10 N/mm2 | 0.4 of 25 N/mm2 concrete, load of `--loads` (max) |
| `rule beam span/depth max 13 for GL` (timber) | 5..13 | a deflection of 1/300 after creep (by 1.8) under 5 kN/m2, 11,000 N/mm2: joists 60 wide each 600 mm, or beams 200 wide each 3 m; bimowl's own |
| `rule slab span/thickness max 28 for CLT` (timber) | 12..28 | the same for boards laid crosswise, at 0.85 of that; bimowl's own |
| `rule column stress max 6 for GL` (timber) | 0..6 N/mm2 | 24 N/mm2 by 0.8 and 1.25, by 1.4 for the loads, 0.55 left for slender ones; bimowl's own |
| `rule wall stress max 1.0 [for W20]` | masonry 1.0, timber 3.0 N/mm2 | 5 N/mm2 by 2.5, by 1.4, 0.7 left; timber half of a column; bimowl's own. Load by the length doors and windows leave; not for studs |
| `rule wall height/thickness max 27`, `rule column height/thickness` | masonry 27, timber 25, studs 25 of their layer | EN 1996-1-1 5.5.1.4; timber: a slenderness of 87. Of the core; only walls a floor lies on; as high as the storey, floor included |

A pad or a strip lies under the slab of its level and under the beams that cross it, a raft under
the slab. What stands on a raft, or has a floor of a lower level under it, gets no pad or strip from
`under column *`, and a strip ends at a raft. With `deep 1500` the underside lies 1500 below the level;
the column or wall goes on down to the footing and counts as part of it. Beside a deeper footing (a
cellar, a step of the ground) W0558 says how deep. A slope is built in steps: a level for each, with a
floor and footings of its own; what has no lower floor under it stands on the ground.
Punching: what a floor hands to a column that carries it without a beam, by 1.15 (inside), 1.4 (edge)
or 1.5 (corner), over the thickness less 40 along a line around the column at twice that depth.
Footings (W0550): the load of `--loads` on them and their own weight over their area, evenly, in
kN/m2, on a raft with the floor and light walls that lie over it; moments, water and settlement are
not in it.

The lower limits are bimowl's own guess. Spans are clear: between supports for a beam (an overhang
counts twice), for a slab the way across at the point farthest from its supports; whole depths,
not effective ones. A `load`-less model is judged on its own weight. A brief can ask for
`require structure warnings = 0` (load path and pre-sizing, lines of `check`).

Transfer beams: a column or bearing wall may start on a beam of its own level (`beam T100 along 2
from C to F` under the first floor of a set-back tower) if both ends of that beam are held. Its
load goes to the supports beside it by the lever rule, each span on its own, through a second beam
too. `bending` is the moment of these loads by width x depth²; the floor on the beam and shear are
not in it, and a type that carries columns is never called thick for its span.

`bimowl structure` shows the load path behind W0504 and W0515 to W0517: what columns, bearing
walls, beam ends and slabs rest on. It says what touches what, not whether it is strong enough.
Bearing walls are concrete ones, and masonry in storeys without columns (elsewhere it is infill).
A beam end needs a column, a bearing wall or another beam's span, or the beam goes on past a
support; a slab may reach 1.5 m beyond what carries it. One missing column is one finding. The
lowest level with columns or bearing walls stands on the ground; foundations are not looked at. With
a basement under only a part of the building, what lies beside its floor at ground level (`site
ground`, else zero, within 1 m) stands on the ground too. A wall that carries nothing may stand on a
floor, and a skylight or pad lie on one.

`check` also looks at how members fit (geometry only): W0536 columns and walls that end up to 1 m above
`site ground` with no floor, beam or wall under them (a terrace slab is enough); W0537 columns that
stand proud of the outside of a wall by less than 50 mm, more is taken as meant; W0538 beams wider than
the column under them and their own depth together (our own sanity limit, no code's). Outside is the side of a wall without a floor, or without one over it; where
both have them, the side from which one sees out past all walls of the level. On ground that falls W0565 names doors with their
sill more than 300 mm, and windows with their sill at all, under the ground outside; a floor or a ramp in front of them is a court.

`bimowl build --analytical frame.ifc` writes a starting point for an engineer's own program: an
`IfcStructuralAnalysisModel` and the same as `frame-nodes.csv`, `-members`, `-surfaces` and
`-loads` (mm, kN, loads downwards, not factored). No analysis is done.
- Columns and beams are lines, floors and bearing walls surfaces, all on their axes and at level
  heights: a beam's depth, or a column a little beside the one below, leaves no gap. All joints are
  rigid and all feet fixed; releases and offsets are the engineer's choice.
- Load cases `own`, `dead` and `live` add up to those of `structure --loads`. Own weight is given as
  loads: do not add it again. What is no member (infill, balconies, stairs) loads the head of the
  column or wall that carries it. Openings in walls are not cut out; slabs on the ground are left out.

`bimowl clash` finds walls, slabs, columns, beams, stairs, ramps, ducts, pipes and trays whose solids overlap by more than
1 mm (C0001, located on the first element). These contacts are how a building is made and are
not clashes: wall joins and wall overlaps (W0501), slabs on walls, columns, beams and stairs,
a column on a beam's line, on a wall's line or holding a wall's end, a beam along a wall or with an end on it,
a wall ending under a beam, beams meeting at an end, footings that run into each other, a duct, pipe or tray that crosses a wall, a straight or round wall that crosses under a beam at least 2000 over its foot (it is
built round it). A partition half under a beam that runs beside it is a clash: give it `height` up to the beam's underside, or move it.
