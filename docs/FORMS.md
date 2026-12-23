<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Statement forms by topic

What the language card (docs/AGENT-PROMPT.md) has no room for. `bimowl forms <topic>` prints one
section; a test resolves each block. Everything in full: docs/LANGUAGE.md.

## services
Shafts, what rooms need from them, and main ducts, pipes and trays. Nothing is sized, and there are no
limits but the `rule` lines you write.
```bimowl
building "Services"
grid x A..C every 6000
grid y 1 2 3 at 0 5000 7200
type slab S20 thickness 200 material concrete
type beam B30 section 300x500 material concrete
type wall W10 thickness 100 material gypsum
type door D90 size 900x2100
type duct SUP section 400x200 medium air          # width x height, or diameter 200; [sleeve 25]
type duct EXH diameter 200 medium air
type pipe WW diameter 110 medium drain material plastic
type tray T20 section 200x60 medium power
needs wc water, drain                             # uses of spaces, then what they need from a shaft
needs office air, power
rule room shaft max 7000 for drain                # mm in plan; without `for`: every medium
rule room height min 2500                         # clear, also under runs; [for corridor]
rule wet over not office                          # no wet room over a room of these uses
finish office, corridor ceiling board drop 800    # hides what hangs over it
region riser within B/2+(-900,0) .. B/3
shaft riser within riser levels L00..RF for air, water, drain, power   # start of line; opens the slabs above, no `void`
level L00 at 0 use typ
level L01 at 3600 use typ
level RF at 7200 use roof
template typ
  slab S20 within A/1 .. C/3
  beam B30 along 1, 2, 3
  wall W10 along 1, 2, 3
  wall W10 from riser.sw to riser.nw as hatch-wall
  wall W10 along A, B, C
  door D90 in hatch-wall as hatch                   # each storey needs a way into the shaft
  door D90 on 2 between A and C each bay at 500      # and a way into every room (W0539)
  door D90 on B between 1 and 2
  door D90 on A between 2 and 3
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

## furniture
Pieces of furniture and sanitary ware, by room and relation. A piece is counted, drawn, exported and
rendered. `check` tells what stands in a wall, a door leaf or another piece, and ways that are too narrow
(W0541 to W0544); your own widths: `rule room passage min 900 for corridor`, `rule piece front min 900 for kitchen`.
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
type piece SOFA3 shape sofa size 2400x950 look fabric   # own size; sofa, bed, … are known without a type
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
template roof
  slab S20 within A/1 .. B/3
```

## site
The plot, what stands around it, the sun and pictures.
```bimowl
building "Site"
grid x A..B every 6000
grid y 1..2 every 6000
site ground 6000 south 8000 at -150         # plot: 8000 mm beyond the axes south, 6000 elsewhere
site latitude 41.0 longitude 29.0 zone 3    # for the sun
site street south width 10000
site neighbour west gap 3000 size 12000x15000 height 9000
site trees south every 8000 height 7000 gap 2000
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
template r
  slab S20 within A/1 .. B/2
```
`preview --shot street` draws what the camera sees; `shots` says it in words; `preview --site`.
