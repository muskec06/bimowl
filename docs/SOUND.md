<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Sound: what is reckoned and how right it is

bimowl finds early where a plan is loud. It is no proof for a permit and takes the place of nobody who measures or signs (D-009).

## What there is
| You ask | Command | It rests on |
|---|---|---|
| Does a wall, floor, door or window keep out what I ask of it? | `bimowl check <model>`, W0613 | dB that a type says (`sound Rw 52 C -2 by "…"`), what lies on both sides, the `rule … sound` lines |
| How much quieter is it in the next room? | `bimowl sound <model>` | the same dB, areas, and the air of the room that listens |

`bimowl sound` adds up all that lies between two rooms: 8 m2 of wall with 50 dB and a door of 2 m2 with 30 dB are 36.8 dB together. It takes the smaller room as the one that listens, and
tells the worst pairs first, with what lets most through:
```
36 dB, with C 35: corridor | home, door D100 Rw 32 lets 87 % of it through; 5 pairs, worst L01/space/corridor | L01/space/flat-1.hall, 8.7 m2, 19 m3
```

## How
- Of parts with areas S and dB R side by side: `R = -10 lg(sum of S 10^(-R/10) / sum of S)`.
- From the wall to the room: `DnT,w = R - 10 lg(3.1 S / V)`, V the air of the room between its walls, floor and ceiling. So one has it in a room that sounds for half a second.
- `with C` takes `Rw + C` of each part, if all say it.

Both formulas are made for each tone by itself. With one number for all of them, as here, the sum of a wall and a door is an estimate.

## What is left out
**Ways round.** Floors, side walls and facades carry sound past the wall, so a building has less than `bimowl sound` tells: little where a door is the weakest part, several dB between two
good walls. Do not hold these numbers against the limit of a regulation. Also left out: joints, pipes and sockets, holes round ducts; steps from above (`Lnw` is kept and shown, not reckoned);
noise from outside and of plant; echo in a room. Rooms with a gap between them, such as a wall that ends under the ceiling, are listed as open and get no number.

## Sources
- `DnT,w = R'w - 10 lg(3.1 S / VE)`: equation 8 of a brochure of German brick makers on DIN 4109, [Baulicher Schallschutz](https://www.luecking.de/wp-content/uploads/2020/07/baulicher_schallschutz_2016.pdf).
- EN ISO 717 (Rw, C, Ctr) and EN ISO 12354-1 (from parts to buildings) are bought texts and have not been read.
