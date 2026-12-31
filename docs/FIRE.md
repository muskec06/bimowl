<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Fire: what is reckoned and how right it is

bimowl finds early what a plan lacks. It is no proof for a permit, and nobody's safety may rest on it (D-009).

## What there is
| You ask | Command | It rests on |
|---|---|---|
| Do walls, doors, floors and structure hold long enough? | `bimowl check <model>`, W0609 | minutes that a type says (`fire REI 90 by "…"`), what lies on both sides, the `rule … fire` lines |
| Which rooms burn together? | `bimowl fire <model>`, `draw --level L00 --fire`, W0610 | open edges, holes in floors, and minutes of what lies between |
| How far is it to a stair or outside? | `bimowl ways <model>` | walked round walls, furniture is not in the way |
| Who leaves by which exit, and is it wide enough? | `bimowl ways <model> --people`, `draw --level L01 --ways`, W0611 | the `people` lines, each to the nearest exit |
| Are the stairs protected? | `rule exit protected`, W0612 | a compartment with nothing but stairs in it |
| How long does it take? | `bimowl ways <model> --jupedsim <folder>` | another program, see below |
| How does smoke spread? | `bimowl fire <model> --fds <file>` | another program, see below |

`rules tr` has the limits of the Turkish regulation with their articles ([Rules of a country](RULES.md)).

## What is left out
Smoke, heat and how a fire grows; sprinklers and alarms; what is pressed into stairwells, and lobbies before them; how long a type holds (a test of its maker
says so, never bimowl); joints, seals and pipes through walls; persons from the storeys above at the doors of the ground floor; people who cannot walk stairs;
furniture in the way; the time until somebody starts.

## Smoke and heat: FDS
The [Fire Dynamics Simulator](https://pages.nist.gov/fds-smv/) (public domain, NIST) reckons fires. bimowl writes the shell for it and nothing more:
```
bimowl fire examples/school --fds school.fds --level L00 --cell 200
```
Walls, floors, columns, beams, stairs and ramps are `OBST`, each with the name of its element; doors and openings are `HOLE` (open), windows stay shut; one `MESH` over all
with open sides, its cells a number FDS likes. Slanted walls come as rows of boxes, one cell high. There is no fire, no material, no sprinkler and no time in the file:
`T_END=0.0` only sets up, to be looked at in Smokeview. Tests here read the file back: the boxes of each wall, floor and column hold its volume within 3 %, doors go
through their walls, all lies in the mesh. **FDS itself was not at hand, so no file has been run in it yet.**

## People one by one: JuPedSim
[JuPedSim](https://www.jupedsim.org) (LGPL, Forschungszentrum Jülich) walks each person by itself. bimowl hands over where one can walk, exits, rooms and
their persons, and a script; nothing of JuPedSim is in bimowl.
```
bimowl ways examples/school --jupedsim out
pip install jupedsim
python out/escape.py out/escape.json --level L01 --save out/walks
```
Each level goes by itself: all start at once, take the nearest exit, and are gone when they step on a stair or pass a door out. `--save` writes files that the
viewer of JuPedSim and PedPy read, `--compare` puts the lengths of ways beside those of bimowl. Change the script as you like: speed, model, who goes where.

Run on 2026-12-31 with JuPedSim 1.4.3, 1.2 m/s, seed 1 (`escape.py` as above):

| Level | Longest ways beside `bimowl ways` | Persons by exit, JuPedSim / bimowl | Last one out |
|---|---|---|---|
| school L00 | +0.2 to +0.8 m in 10 rooms | 150, 90, 60 / 150, 90, 60 | 64 s |
| school L01 | +0.7 to +1.4 m in 11 rooms | 180, 150 / 180, 150 | 115 s |
| tower-30 L10 | -0.8 to +1.2 m in 5 rooms | 101, 58 / 86, 71 | 138 s |
| residential-6 L01 | +0.9 m in 5 rooms | 15 / 15 | 18 s |
| office L01 | +0.9 to +1.0 m in 2 rooms | 18 / 17 | 26 s |

JuPedSim's ways end 400 mm further on, on the first steps. In the tower the open floors are about as far from one stair as from the other; there a random place
decides. The comparison found a mistake: `ways` led over a railing from a balcony to that of the next flat, and no longer does. The seconds depend on the model of
walking: another one of JuPedSim (`AnticipationVelocityModel`) jammed for good before doors of 900 mm. They are no time to rely on.
