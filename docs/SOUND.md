<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Sound: what is reckoned and how right it is

bimowl finds early where a plan is loud. It is no proof for a permit and takes the place of nobody who measures or signs (D-009).

## What there is
| You ask | Command | It rests on |
|---|---|---|
| Does a wall, floor, door or window keep out what I ask of it? | `bimowl check <model>`, W0613 | dB that a type says (`sound Rw 52 C -2 by "…"`), what lies on both sides, the `rule … sound` lines |
| How much quieter is it in the next room? | `bimowl sound <model>` | the same dB, areas, masses, edges, and the air of the room that listens |

`bimowl sound` adds up all that lies between two rooms: 8 m2 of wall with 50 dB and a door of 2 m2 with 30 dB are 36.8 dB together. It takes the smaller room as the one that listens, and
tells the worst pairs first, with what lets most through:
```
40 dB, with C 39: home | stairwell, door D90 Rw 32 lets 90 % of it through, 6 % goes round; L00/space/flat-1.living | L00/space/stair, 17.3 m2, 45 m3
```

## How
- Of parts with areas S and dB R side by side: `R = -10 lg(sum of S 10^(-R/10) / sum of S)`.
- From the wall to the room: `DnT,w = R - 10 lg(3.1 S / V)`, V the air of the room between its walls, floor and ceiling. So one has it in a room that sounds for half a second.
- Ways round, by the simplified method of ISO 15712-1 (EN 12354-1): at each edge of length l a side wall or floor (F, f) meets the wall or floor between the rooms (D). Sound takes three ways
  there, Ff, Fd and Df, each with `Rij = Ri/2 + Rj/2 + Kij + 10 lg(S / l)`, and all are added to what comes straight.
- Kij is what the corner keeps back, by `M = lg(mass of what crosses / mass of the side wall or floor)`: where both go on past each other `8.7 + 17.1 M + 5.7 M^2` (Ff) and `8.7 + 5.7 M^2` (Fd, Df),
  where one ends `5.7 + 14.1 M + 5.7 M^2` and `5.7 + 5.7 M^2`. Masses come from thickness and `density`.
- `with C` takes `Rw + C` of each part, if all say it.

These formulas are made for each tone by itself or for bare, heavy, stiffly joined walls. With one number for all tones, as here, the sum of a wall and a door is an estimate.

## How right
The guide named below prints two examples step by step: rooms beside each other with 47 dB and over each other with 51 dB. Tests here get both within 0.6 dB, and each single way to the whole
dB. The same rooms as a model find the same edges. The guide says of its method for concrete and masonry that it agrees with the detailed one within about 1.5 dB. **No measured building was compared.**

## What is left out
**Ways by light parts.** Gypsum walls, timber and glass follow other rules. Where such a wall or floor meets the one between two rooms, or says no dB, it is named and the value is told as
"at most". A type's dB count with its screed and lining on every way, though a floating screed helps less on some. Where the masses differ a lot (a thin wall under a thick floor) the formulas are weakest.
Also left out: joints, pipes and sockets, holes round ducts; elastic layers in corners; steps from above (`Lnw` is kept and shown, not reckoned); noise from outside and of plant; echo in a room.
Rooms with a gap between them, such as a wall that ends under the ceiling, are listed as open and get no number. None of this is a proof against the limit of a regulation.

## Sources
- `DnT,w = R'w - 10 lg(3.1 S / VE)`: equation 8 of a brochure of German brick makers on DIN 4109, [Baulicher Schallschutz](https://www.luecking.de/wp-content/uploads/2020/07/baulicher_schallschutz_2016.pdf).
- Ways round: National Research Council Canada, [Guide to calculating airborne sound transmission in buildings](https://nrc-publications.canada.ca/eng/view/object/?id=74d6f3a0-fb04-4b01-99d2-f6a24c7791fc), RR-331, 2nd edition 2016, section 2.4.
  It prints the values of Kij, not the formulas; those here are the ones widely given for Annex E of the standard, and make each value of these examples.
- EN ISO 717 (Rw, C, Ctr) and EN ISO 12354-1 (from parts to buildings) are bought texts and have not been read.
