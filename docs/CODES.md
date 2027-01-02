<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# All codes

Every message is `file:line:col severity CODE message`, often with a `hint:` line. This is every code
bimowl can print; a test compares the list with the source. An error stops what it stands in, a warning
stops nothing.

## Writing (E00)
| Code | When |
| --- | --- |
| E0001 | a character the language does not have |
| E0002 | a tab before a statement: use spaces |
| E0003 | a text in quotes without its end |
| E0004 | a number that cannot be read |
| E0010 | unknown statement or element |
| E0011 | something else is expected here; the message says what |
| E0012 | words left over after the statement |
| E0013 | an indented line that belongs to no block |
| E0014 | an element outside a `template` or `override` |
| E0015 | unknown kind after `type` |
| E0016 | unknown word or property |
| E0017 | a type lacks a property it needs |
| E0018 | a word or property given twice |
| E0019 | a clause this element does not take |
| E0020 | an element lacks a clause it needs |
| E0021 | `remove` or `replace` inside a template |
| E0022 | a statement that may not stand in this block |

## Parameters and options (E002)
| Code | When |
| --- | --- |
| E0023 | a parameter defined twice |
| E0024 | unknown parameter |
| E0025 | a parameter that depends on itself |
| E0026 | division by zero |
| E0027 | `--set` or an option gives a value to a parameter the model lacks |
| E0028 | a name a parameter or region cannot have |
| E0029 | unknown option |

## Looks, site, shots, rules (E003)
| Code | When |
| --- | --- |
| E0030 | not a colour, or a value that is not between 0 and 1 |
| E0031 | a bad `site` line |
| E0032 | a bad `shot` or `path` |
| E0033 | a bad `rule`, or a language without names |

## Names and places (E01)
| Code | When |
| --- | --- |
| E0101 | unknown axis |
| E0102 | said twice: a level, type, look, option, … |
| E0103 | unknown level, or no level above to climb to |
| E0104 | unknown type |
| E0105 | two elements of one name on a level |
| E0106 | unknown template |
| E0107 | the element needs `as <name>` |
| E0108 | an x axis where a y axis is expected, or the other way round |
| E0109 | a range that cannot be counted |
| E0110 | a placement that does not suit the element |
| E0111 | nothing there to hold it: no wall for the door, no slab for the void, no such room |
| E0112 | the grid lacks axes in one direction |
| E0113 | as many axes as positions are needed |
| E0114 | files that import each other |
| E0115 | a file that cannot be read |
| E0116 | a second `building` |
| E0117 | section: unknown axis |
| E0118 | section: its ends are not across its axis |
| E0119 | section: a look along the cut |
| E0120 | section: a name used twice |
| E0121 | unknown region, or a point it does not have |
| E0122 | an empty region |
| E0123 | a region that is no rectangle, or a strip that does not fit |
| E0124 | a region that depends on itself |
| E0125 | rooms too long or too short for their region |
| E0126 | a room under its `min` or over its `max` |
| E0127 | a balcony on an inner axis, or one that does not fit |
| E0128 | a frame that leaves no room for the panes |
| E0129 | unknown look |
| E0130 | `site` said twice, or without ground or grid |
| E0131 | shot or path: a name used twice or unknown, a sun without a place |
| E0132 | a shaft on one level only, or named twice |
| E0133 | a run that cannot leave its shaft or reach its rooms |
| E0142 | furniture that goes by a piece that is not there |
| E0143 | unknown style |
| E0144 | unknown pack of rules |
| E0145 | the region is too small for a stair of two flights |
| E0146 | two axes, or two corners, on grids at different angles |
| E0147 | the mark of an `office` is not an SVG file |
| E0148 | a `board` names something the model does not have, or a word it does not know |
| E0149 | `works` in an imported file, or `--before` on a model without a `works` line |
| E0151 | a curtain wall that `bears` |
| E0152 | a `stairhead` that is not the topmost level, or has rooms |
| E0150 | the file of a `type lamp` is not there or cannot be read (its line is named), or it says no lumens or watts |

## Briefs (E03, T00)
| Code | When |
| --- | --- |
| E0301 | a requirement that cannot be read |
| E0302 | a comparison is expected |
| E0303 | a value that cannot be read |
| E0304 | a wrong unit |
| E0305 | unknown kind of element |
| E0306 | a measure this kind does not have |
| E0307 | `cost` without a price book |
| E0308 | said twice |
| E0309 | the price book has errors |
| T0001 | the model misses a requirement |

## Price books (E02)
| Code | When |
| --- | --- |
| E0201 | a line that cannot be read; the hint shows how it goes |
| E0202 | an item or work defined twice, or an item in two works |
| E0203 | a `map` or `work` with an item, or an `after` with a work, that is not in the book |
| E0204 | unknown kind of element |
| E0205 | a measure this kind does not have |
| E0206 | unknown unit |
| E0207 | two currencies |
| E0208 | a book that cannot be read |
| E0209 | `schedule` with a book without `work` lines |
| E0210 | a line of `homes.state` that cannot be read |

## Reading IFC (E06, W06)
| Code | When |
| --- | --- |
| E0601 | the file does not follow the STEP syntax |
| E0602 | an entity defined twice |
| E0603 | a reference to an entity that does not exist |
| E0604 | not a STEP file, or a part of it is missing |
| E0605 | a schema that is not supported |
| E0606 | no storeys |
| E0607 | no unit of length |
| W0601 | an element without a body |
| W0602 | elements bimowl has no kind for, or that are not read (sockets, switches and lights of other tools; coverings without a material) |
| W0603 | an opening that is not cut |
| W0604 | a room whose lamps make it less bright than `rule room light min` asks |
| W0605 | lamps take more watts than `rule light watts max` allows, or no type says how many |
| W0606 | a `type lamp` says other lumens or watts than its file, or the candela of a file do not make its lumens |
| W0607 | a room is lit less evenly (its darkest place by the mean) than `rule room light even` asks |
| W0608 | the lamps of a room, all with files of their makers, dazzle more than `rule room light glare max` allows |
| W0609 | the type of a wall, slab, door, window, column or beam says to hold less in a fire than a `rule … fire min` asks where it stands, or says nothing |
| W0610 | a compartment, that is rooms nothing holds a fire between, is larger or over more levels than a `rule compartment` lets it be |
| W0611 | a level has too few exits, too little width of them, none far enough from another, a corridor with one way only for too long or a door that opens against too many people, by `rule exit` |
| W0612 | a level has fewer protected stairs than `rule exit protected` asks for |
| W0613 | the type of a wall, slab, door or window says to keep out fewer dB of sound than a `rule … sound min` asks where it stands, or does not say it |
| W0614 | a loud room, a lift or a riser lies beside, over or under a room that wants quiet, with no dB said of what is between; without `rule quiet`: rooms to sleep in |
| W0615 | from room to room it is louder than `rule room sound` or `rule room steps` lets it, the rooms stand open to each other, or a type does not say the dB to tell |
| W0616 | water gathers inside an outer wall, a roof or a floor over open air in winter, more than it may or than dries in summer (`heat --damp`) |
| W0617 | units that cool (`cools`) less than their room needs on the hottest day (`site hot`), a first estimate |
| W0618 | a boiler whose `watts` are less than its rooms need on the coldest day with the air that ducts bring, or than hot water asks for, a first estimate |
| W0619 | a boiler that keeps fewer `litres` of hot water than its persons take in a day, a first estimate |
| W0620 | the tanks of the building keep less cold water than `rule piece litres min … for tank` asks for its persons |
| W0621 | a room with a warm floor and no `manifold` in its home on its level, where another floor has one: no loop is laid |
| W0622 | fewer bays than the cars that `rule cars` lines ask |
| W0623 | fewer trees on the plot than `rule trees` asks for |
| W0624 | units for air (`air-unit`) that move less than the rooms they bring air to ask for, by the `demand … air` lines |
| W0625 | parking bays no car gets into, or a whole level of them: no way from the street down the ramps and along the aisles, or no room to turn in (`bimowl cars`) |
| W0626 | ramp as wide as a car needs that changes its slope at its ends by more than `rule ramp break max` (17.8 % without one): its belly touches; `ease 3000` |
| W0627 | parking bay where no door of a car opens: less than 500 mm to walls or columns on both sides of it |
| W0628 | rooms one does not reach from the street on wheels, for a model with `rule room step max`: a step, a stair, a narrow door, a steep ramp or a gap ends the way (`bimowl access`) |
| W0629 | no free circle to turn in where `rule room turn min` or `rule lift turn min` asks for one: what lacks, and the piece that stands in it |
| W0630 | less room beside the handle of a door than `rule door beside min` asks, on the side its leaf opens to |

## Warnings about a file (W00 to W03)
| Code | When |
| --- | --- |
| W0001 | an empty block |
| W0002 | a parameter nothing uses |
| W0003 | an option that changes nothing |
| W0004 | a look nothing uses |
| W0005 | a use no space has, or a `rule ramp` that speaks of none of the ramps |
| W0101 | a level without elements |
| W0102 | an offset that leads out of the grid, where no floor is |
| W0103 | an `override` line that matches nothing |
| W0104 | a door or window that does not fit its wall |
| W0201 | an element without a price |
| W0202 | a `map` line that matches nothing |
| W0203 | items with quantities that no `work` line does |
| W0204 | a home that no `price home` line has a price for a m2 of |
| W0205 | a `price home` line that fits no home |
| W0206 | a line of `homes.state` for a home that is not there |
| W0207 | an item that counts something and has no price |
| W0301 | a brief without a name |

## How the building fits together (W05, C00)
| Code | When |
| --- | --- |
| W0501 | two walls on one line overlap |
| W0502 | a wall ends on nothing |
| W0503 | a door, window or opening reaches past the end of its wall |
| W0504 | a column stands on nothing that carries |
| W0505 | two spaces overlap |
| W0506 | a stair without an opening above it |
| W0507 | an element more than 1 m outside the grid |
| W0508 | a railing without a floor |
| W0509 | a balcony without a door |
| W0510 | an element beyond the plot |
| W0511 | a camera inside something, or outside its room |
| W0512 | a picture without the building |
| W0635 | a picture in which trees, hedges or fences of the plot hide more than a third of the building, or most of a terrace or a pool before it or of the door to the street |
| W0636 | hedges and fences leave no way into the plot from a street |
| W0637 | a wall of masonry that carries goes over more than 2 m with neither wall nor beam under it |
| W0638 | the garden has lamps, yet the path to the street is more than 5 m from one |
| W0639 | paving for people comes from a street and ends at a wall, and no other leads to a door |
| W0640 | paving by the house lies before a part of a door only |
| W0641 | a hedge or a fence runs through the trunks of the trees of its side |
| W0642 | a picture, a mirror, a panel, a radiator or a device that hangs on a side of the room without a wall |
| W0643 | a wardrobe or a shelf right before a camera takes a tenth of its picture or more |
| W0644 | the lowest floor lies far above the ground with nothing below it |
| W0513 | a sun below the horizon |
| W0514 | the building grows into the trees |
| W0515 | a beam end on nothing |
| W0516 | a side of a slab is free for more than a bay |
| W0517 | a bearing wall on nothing |
| W0518 | a slender member, or a floor that a column would punch through (pre-sizing) |
| W0519 | a type that is thick everywhere (pre-sizing) |
| W0631 | fewer bays with room for a chair beside the car than `rule parking count min 4 for chairs` asks, or farther from a lift than `rule parking lift max 15000 for chairs` |
| W0632 | half of a room has less daylight than `rule room daylight` asks, or the room has no window to the open air |
| W0633 | a room has fewer hours of sun than `rule room sun` asks on its day, or the model does not say where it stands |
| W0634 | a slab over rooms in a model without a column or bearing wall |
| W0520 | a ramp steeper than the rule (15 %, one `for people` 8 %) |
| W0521 | too low above a ramp |
| W0522 | a parking aisle too narrow |
| W0523 | a row in which no bay fits |
| W0525 | a window or door cut off by the roof |
| W0526 | a ceiling below a door or window head, or above the underside of a beam |
| W0527 | a glass wall that stops short of the slab above |
| W0528 | something in a shaft |
| W0529 | a storey without a way into the shaft |
| W0530 | a room without the shaft it needs, or too far from it |
| W0531 | a wet room over a dry one |
| W0532 | a run with nothing over it |
| W0533 | a run that comes through the ceiling |
| W0534 | a room lower than the rule |
| W0535 | a run through a bearing wall |
| W0536 | a column or wall that ends above the ground |
| W0537 | a column a few millimetres proud of its wall |
| W0538 | beams far wider than their column |
| W0539 | a room nobody can enter |
| W0540 | a piece of furniture without a place |
| W0541 | a piece in a wall, a column, a shaft or another piece |
| W0542 | a door blocked by a piece, a column, a shaft in the corner of a room, a stair (also a flight lower than its leaf) or the leaf of another door |
| W0543 | a way through a room that is too narrow |
| W0544 | too little free before a piece |
| W0545 | the file of a product has another size than the model says |
| W0546 | the file of a product cannot be read |
| W0547 | a room, door, stair, railing, ramp or parking bay misses a `rule` of the model or its pack |
| W0548 | a stair behind walls without a door on one of its levels |
| W0549 | a lift that does not fit its shaft, or has no door on a level |
| W0550 | a footing that presses the soil harder than `rule footing pressure` allows |
| W0551 | a column or bearing wall on the ground without a footing, in a model that has some |
| W0552 | what goes through a duct or pipe goes faster than `rule duct speed` or `rule pipe speed` allows |
| W0553 | a corridor one reaches only through an office, a bedroom or another room of somebody |
| W0554 | too low over the steps of a stair: 2000 mm, or `rule stair headroom min` |
| W0555 | two homes of one type (`home … type A`) are not the same; the first room that differs is named |
| W0556 | a room to live or sleep in that belongs to no home, in a model with `home` lines |
| W0557 | a balcony whose doors have no glass, from a room without a window to that side or a skylight |
| W0558 | a footing so near a deeper one that it presses on the soil beside it (`rule footing slope`) |
| W0559 | a skylight over a ridge, a hip or the edge of its roof |
| W0560 | a column on the highest level that carries nothing |
| W0561 | two doors, windows or openings of one wall overlap |
| W0562 | no way from outside to a stair on the ground floor, or only through somebody's home |
| W0563 | a bedroom one reaches only through another bedroom, or a room only through a bath |
| W0564 | a hole in the highest roof over a room, with no walls round it |
| W0565 | a door or window that opens into the ground, on ground that falls |
| W0566 | no free floor before the first step of a stair or after its last one |
| W0567 | a wall that ends at the glass of a window |
| W0568 | a stair too steep to walk |
| W0569 | paving higher or lower than the ground beside it, with nothing that holds the earth |
| W0570 | an edge of paving one could fall down, without a guard |
| W0571 | a door that leads over the hole of a stair, or into the air |
| W0572 | an edge of a hole in the floor of a room, without a guard, a wall or a flight |
| W0573 | no way on foot from the street to a door |
| W0574 | a window that begins lower than the worktop, desk or wardrobe before it |
| W0575 | a point of a `points` line without a place: no wall there, or a door or window in it |
| W0576 | a socket or switch of a `points` line within 600 mm of a bath or shower, or a fixed connection over one |
| W0577 | the side of a flight, ramp or landing one could fall from, without a guard or a wall |
| W0578 | a wall, roof, floor, window or door that lets more warmth through than its `rule heat`, or of a material nobody knows; a room over or under a gap that belongs to no room |
| W0579 | more rain comes to a gutter, an outlet or a downpipe than that takes, or outlets more than 20 m apart |
| W0580 | a downpipe before a door, a window or an opening |
| W0581 | a flat roof in a parapet without an outlet, in a model with a `drain` line |
| W0582 | a drained roof in a parapet without an overflow |
| W0583 | a room whose radiators and warm floor give less than it needs on the coldest day (`site cold`), a first estimate |
| W0584 | a door, window or opening that goes up higher than its wall is there |
| W0585 | a wall that goes through a roof that falls and stands more than 500 mm over it |
| W0586 | the window of a dormer that begins under the top of the roof before it; a higher dormer or a lower window |
| W0587 | the landing of a stair runs across the glass of a window |
| W0588 | a room to live in that is lower than 1.80 m (or `rule room headroom min`) on more than half of its floor |
| W0589 | a radiator no way leads to for the pipes of its boiler |
| W0590 | a floor without a layer on top that covers the pipes of a boiler or a water meter |
| W0591 | a tap no way leads to for cold or hot water, or a point for waste |
| W0592 | a waste pipe whose fall does not fit between slab and ceiling |
| W0593 | a stack for waste whose shaft ends over a room |
| W0594 | a waste pipe that goes through a beam |
| W0595 | a piece under a slope where one cannot stand up (1800 mm) or sit (1300 mm) |
| W0596 | a home with too few points for the circuits `rule circuit … min` asks for |
| W0597 | a point farther from its board than `rule circuit cable max` lets the cable be |
| W0598 | a room without enough window, a shaft for air or a duct, where `rule room window` or `rule room extract` asks for air |
| W0599 | extract or supply without a way to its shaft, a unit for air without one, more air than a round duct in the shaft takes, or a ceiling too high for the ducts over it and what they go under (`rule room extract`) |
| W0600 | a ceiling whose `border` found no place: the room is too narrow, has a slope or a hole of the slab lies across its edge |
| C0001 | two solids overlap |

What the limits are and where they come from: docs/LANGUAGE.md, under Diagnostics and Furniture.
