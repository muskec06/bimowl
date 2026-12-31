<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Sound: what is reckoned and how right it is

bimowl finds early where a plan is loud. It is no proof for a permit and takes the place of nobody who measures or signs (D-009).

## What there is
| You ask | Command | It rests on |
|---|---|---|
| Does something loud lie by a bedroom? | `bimowl check <model>`, W0614 | the plan alone: lift shafts, risers, loud uses and baths of others; `rule quiet` names other rooms |
| Does a wall, floor, door or window keep out what I ask of it? | `bimowl check <model>`, W0613 | dB that a type says (`sound Rw 52 C -2 by "…"`), what lies on both sides, the `rule … sound` lines |
| How much quieter is it in the next room? | `bimowl sound <model>` | the same dB, areas, masses, edges, and the air of the room that listens |

| Is that enough? | `bimowl check <model>`, W0615 | the same numbers, held against `rule room sound` and `rule room steps`, yours or those of `rules tr` |
| Where? | `bimowl draw <model> --level L00 --sound` | walls and doors in the colour of their dB, red where less than asked; under each room the least DnT,w and the loudest steps |
| How loud are steps from above? | `bimowl sound <model>`, "steps from above" | `Lnw` of the bare slab, `dLw` of its layers or of the covering above, masses, the air of the room below |

`bimowl sound` adds up all that lies between two rooms: 8 m2 of wall with 50 dB and a door of 2 m2 with 30 dB are 36.8 dB together. A room of a home listens to one that is none (a stair, a shop), else the smaller of the two, and
tells the worst pairs first, with what lets most through:
```
43 dB, with C 41: home | stairwell, door D90 Rw 32 lets 90 % of it through, 6 % goes round; L00/space/stair | L00/space/flat-1.living, 17.3 m2, 79 m3
```

## How
- Of parts with areas S and dB R side by side: `R = -10 lg(sum of S 10^(-R/10) / sum of S)`.
- From the wall to the room: `DnT,w = R - 10 lg(3.1 S / V)`, V the air of the room between its walls, floor and ceiling. So one has it in a room that sounds for half a second.
- Ways round, by the simplified method of ISO 15712-1 (EN 12354-1): at each edge of length l a side wall or floor (F, f) meets the wall or floor between the rooms (D). Sound takes three ways
  there, Ff, Fd and Df, each with `Rij = Ri/2 + Rj/2 + Kij + 10 lg(S / l)`, and all are added to what comes straight.
- Kij is what the corner keeps back, by `M = lg(mass of what crosses / mass of the side wall or floor)`: where both go on past each other `8.7 + 17.1 M + 5.7 M^2` (Ff) and `8.7 + 5.7 M^2` (Fd, Df),
  where one ends `5.7 + 14.1 M + 5.7 M^2` and `5.7 + 5.7 M^2`. Masses come from thickness and `density`.
- `with C` takes `Rw + C` of each part, if all say it; a way round by a wall that says no C counts with its Rw.
- `bimowl sound <model> --csv rooms.csv` writes a row for each part between two rooms: rooms, volume, type, area, dB, what comes out and what is asked. With it one can go on in a program of acoustics; which of
  them read such a table has not been tried.

- Steps, by the simplified method of EN 12354-2 (DIN 4109-2): `L'n,w = Ln,w - dLw + K`, with `K = 0.6 + 5.5 lg(mass of the bare floor / mean mass of the walls under it)`, and none where the walls are heavier.
  The mean is by length along the edge of the room below; light walls are left out of it. In the room below it is `L'nT,w = L'n,w - 10 lg(0.032 V)`. Less is better.
- `dLw` is asked of the slab type (a floating screed) and of the floor the room above wears; of the two only the better counts. Where neither says it, the floor is named as "no dLw".

The formulas of airborne sound are made for each tone by itself or for bare, heavy, stiffly joined walls. With one number for all tones, as here, the sum of a wall and a door is an estimate.

## How right
The guide named below prints two examples step by step: rooms beside each other with 47 dB and over each other with 51 dB. Tests here get both within 0.6 dB, and each single way to the whole
dB. The same rooms as a model find the same edges. The guide says of its method for concrete and masonry that it agrees with the detailed one within about 1.5 dB. **No measured building was compared.**

The step formula gets the floor of a worked example in a book of brick makers: 200 mm of concrete, 29 dB for the screed, 43 dB below; here within 0.7 dB, for the book rounds K to a whole dB.
The book adds 3 dB before it holds this against a limit; `bimowl sound` does not.

## What is left out
**Ways by light parts.** Gypsum walls, timber and glass follow other rules. Where such a wall or floor meets the one between two rooms, or says no dB, it is named and the value is told as
"at most". A type's dB count with its screed and lining on every way, though a floating screed helps less on some. Where the masses differ a lot (a thin wall under a thick floor) the formulas are weakest.
Also left out: a second wall behind a gap that belongs to no room (both walls count side by side, not one behind the other), joints, pipes and sockets, holes round ducts; elastic layers in corners; steps heard beside or aslant, on stairs and from below; the bass of steps (CI); noise from outside and of plant; echo in a room.
Rooms with a gap between them, such as a wall that ends under the ceiling, are listed as open and get no number. None of this is a proof against the limit of a regulation.

**No Lnw at hand?** For bare concrete of 100 to 600 kg/m2 the same book gives `164 - 35 lg m`: 70 dB for 200 mm. bimowl does not fill it in; write it with `by "164 - 35 lg 480"`, so that one sees it is no test.
A light floor (timber) says how loud it is at least: neither K nor a `dLw` measured on concrete holds for it.

## Sources
- What is loud and what wants quiet: annex 2 (table 2.1) of the Turkish [regulation on protection of buildings against noise](https://www.resmigazete.gov.tr/eskiler/2017/05/20170531-7-1.pdf), 31.5.2017. It calls plant, sports, music, restaurants and shops loud; bedrooms, class rooms,
  libraries, meeting rooms and private offices most sensitive. Lifts, risers and baths by bedrooms are not in it: practice of planning, not a limit.
- Steps: UNIPOR, [Schallschutz 2010](https://www.dbz.de/download/365316/Schallschutz2010_Unipor_WEB.pdf), equations 15, 16 and 54 and example 7.2.3; the same method, by DIN 4109-2 of 2018, is told by
  [Baunetz Wissen](https://www.baunetzwissen.de/bauphysik/fachwissen/schallschutz/nachweis-der-trittschalldaemmung-in-gebaeuden-nach-din-4109-2-2018-6470599). `0.032 V` follows from the two reference rooms: 10 m2 of absorption, and half a second.
- `DnT,w = R'w - 10 lg(3.1 S / VE)`: equation 8 of a brochure of German brick makers on DIN 4109, [Baulicher Schallschutz](https://www.luecking.de/wp-content/uploads/2020/07/baulicher_schallschutz_2016.pdf).
- Ways round: National Research Council Canada, [Guide to calculating airborne sound transmission in buildings](https://nrc-publications.canada.ca/eng/view/object/?id=74d6f3a0-fb04-4b01-99d2-f6a24c7791fc), RR-331, 2nd edition 2016, section 2.4.
  It prints the values of Kij, not the formulas; those here are the ones widely given for Annex E of the standard, and make each value of these examples.
- EN ISO 717 (Rw, C, Ctr) and EN ISO 12354-1 and -2 (from parts to buildings) are bought texts and have not been read.
