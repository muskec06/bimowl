<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Heat and damp: what is reckoned and how right it is

bimowl finds early where a wall is thin, cold or wet inside. It is no certificate and takes the place of nobody who signs (D-009).

## What there is
| You ask | Command | It rests on |
|---|---|---|
| What does each wall, roof and window let through? | `bimowl heat <model>`, W0578 | thickness of layers, W/mK by word or `conducts`, `u` of windows |
| What does each room need on the coldest day? | `bimowl heat <model> --rooms` | the same, `site cold -12`, air by the hour |
| What does each room need cooled on a hot day, and when? | `bimowl heat <model> --cool`, W0617 | the same, `site hot 36`, `site latitude`, glass by where it looks |
| How many kWh does heating take in a year? | `bimowl heat <model> --year` | the same, `site months` and `site sun`, glass by where it looks, `g` of windows |
| What does a program made for it say? | `bimowl heat <model> --idf <file>`, `--gbxml <file>` | rooms, faces between them, layers, windows |
| What would who makes the certificate measure again? | `bimowl heat <model> --areas` | heated area and volume, the envelope by where it looks |
| Does water gather inside a wall or roof? | `bimowl heat <model> --damp`, W0616 | the same layers, how vapour gets through each |

## What a year needs
```
site latitude 39.9 longitude 32.9
site months -0.5 1 5.5 11 16 20 23.5 23.5 18.5 13 7 2          # mean degrees outside, from January
site sun 50 70 115 145 185 200 215 190 150 100 60 45           # kWh that fall on a square metre of level ground
type window F18 size 1800x1500 sill 900 u 1.1 g 0.55           # g: share of the sun its glass lets through; also on doors and glass walls
```
Both lines come from the weather service of the country, or from a file of weather: `bimowl heat Ankara.epw` prints them from an EPW file you have.
Month by month, as EN ISO 13790 does it and as [TABULA](https://episcope.eu/fileadmin/tabula/public/docs/report/TABULA_CommonCalculationMethod.pdf) explains it with examples:

1. What goes out through the envelope, to the ground, to rooms nobody heats and with the air: what `--rooms` reckons, at the mean degrees of the month.
2. What comes in: sun through glass by the side it looks to, of which trees, reveals and curtains leave 0.6 (0.8 on a flat pane) and a slanting way
   through the glass 0.9, `g` 0.6 where the type says none; 3 W/m2 of people, lamps and machines.
3. Of that so much is of use as the building can keep: (1 - y^a) / (1 - y^(a+1)), y being gains over losses and a = 1 + hours/15; the hours are 45 Wh/m2K times the
   floor over what all of it lets through for a degree.
4. Heating is the rest. Homes are reckoned each by itself, as if those beside were as warm.

Sun on an upright pane is made from that on level ground: what comes straight by the way of the sun on the middle day of the month, the share of the sky after
Collares-Pereira and Rabl, equal from all of it, and 0.2 thrown back by the ground.

Left out: cold bridges (TABULA adds 0.05 to 0.15 W/m2K on all of the envelope), nights with less heat, neighbours and one's own balconies in the way of the sun, heat won
back from air, hot water, boilers and pumps, cooling (see below). So the number is good to compare two walls or two plans; how far it may be off, see below.

## Warm floors
```
finish living floor oak-boards warm 150     # pipes of 16 mm in the screed, 150 apart; `warm` alone: 150
finish bath floor tile warm 100
```
`heat --rooms` tells for each what it has to give, how warm its water has to be for that, and metres of pipe in loops:
```
  L00/space/villa.living: warm floor of 47.3 m2, pipes every 150: 37 W/m2 with water of 33 C (78 at most), 379 m in 4 loops
```
- **What it gives:** the usual formula for wet systems, pipe 16 x 2 under 45 mm of screed: W/m2 for each K the water is warmer than the room, by the space between pipes and what lies on the floor. Tile and stone count 0.01 m2K/W,
  vinyl 0.02, wood 0.09, carpet 0.12, by the word of the finish.
- **At most:** 100 W/m2, a floor 9 K over its room (29 C in a living room, 33 in a bath), and no water over 45 C, which loses 5 K on its way.
- **Where:** the room without what stands on the floor for good: kitchens, wardrobes, baths, showers, tanks. Without a manifold metres are counted by area, no loop longer than 100 m, 10 of them for the way there and back; with one, area, metres and loops are those that are laid (docs/PIPES.md).
- **Loops:** `furnish hall: manifold on south` lays them (docs/PIPES.md, Loops of warm floors).
- Radiators in the same room give what the floor does not. `check` tells a room where both are too little (W0583).
- The formula is that of EN 1264, known by heart; its text was not read and no table of a maker was held against it. What a floor over a cold cellar loses downward, and cold strips under windows are left out.

## What a room needs cooled
`site hot 36` (degrees outside at three in the afternoon of the day cooling is sized for) and `site latitude …`; then `bimowl heat <model> --cool` tells W, W/m2, the hour, what a unit would have to give and
what brings most for each room people stay in, `--json` all 24 hours. Baths, halls, stairs and stores are not cooled.

1. A clear day of July (of January south of the equator): sun by its height and side at each hour, straight, from the sky and from the ground (ASHRAE's clear sky).
2. Through glass comes its `g` with the same 0.6 for curtains as for a year, less the more aslant the sun meets it (1 - 0.18 (1/cos - 1)); walls and roofs take up 0.6 of the sun on them, and what does not go
   back to the air (25 W/m2K) comes in by their U.
3. Outside it is 10 C cooler at night. Living rooms and kitchens have 8, 20 and 2 W/m2 of people, lamps and machines by day, evening and night, bedrooms 1, 1 and 6, others 20, 2 and 2.
4. Floors and walls give heat back later: the simple hourly way of EN ISO 13790 (five resistances, one mass), the same day over and over, kept at 26 C all day. The mass is one of its classes by what slabs and
   walls of the level weigh: light under 150 kg/m2 of slab, medium under 300, heavy, and very heavy with walls of 150 kg/m2 and more.

These figures are known by heart; the text of the standard was not read. Hours are by the sun: 12 when it stands highest. Left out: moisture, what a cool ground takes, warm rooms beside, balconies and
neighbours as shade, and the low sun of September on the south side.

`type piece AC25 shape cooler size 800x200 height 300 cools 2500`, `furnish living: AC25 on west as cooler`: a unit high on a wall; without `cools` it counts 2,500 W. `check` names a room whose units
are too small (W0617) where the model has `site hot` and `site latitude`.

## The air that ducts bring
```
people 10 m2 for office
demand office air 36 per person             # m3/h; brought by a duct into the room or a `shaft … for air` within reach
demand wc air 100 per room                  # goes out: rooms one washes or cooks in, or with a `rule room extract`
```
`heat --rooms` and `heat --cool` add a line for it, `heat --pipes` counts it into the boiler (so does W0618), `test --final` says it:
```
  air that ducts bring: 1,136 m3/h, 8885 W more to warm it to 20 C, by its unit and not by radiators
```
```
type piece AHU shape air-unit size 1800x900 height 1500 air 1200 recovers 75 percent   # what its maker says; without the words nothing is judged
furnish plant: AHU on north
```
- **A unit that gets heat back:** of the air it brings a quarter is then left to warm and to cool; as much goes back through it as it brings. What fans of baths take out besides gives nothing back.
  Several units count by the air each moves. W0624: they move less than their rooms are brought.
- **Its ducts** are found: `bimowl air` (docs/LANGUAGE.md).
- **How much:** what is brought to all rooms or what goes out of the others, the larger of both: what goes out has come in. All rooms at once, full of people.
- **What it takes:** 0.34 Wh for a m3 and a degree, from `site cold` to 20 C, from `site hot` to 26 C.
- **Apart from the rooms:** the unit does it, not the radiators. What the rooms lose by gaps (`rule room air`, half their volume an hour) stays theirs beside it; in a tight house with such
  ducts less is right, e.g. `rule room air min 0.1 for office`.
- **Left out:** moisture (in a wet summer as much again), heat of the fan, hours with fewer people.
- **In a year:** `heat --year` tells the kWh beside those of the rooms, month by month from `site months`, with what the fans take; all day, or `--hours 8-18`.
- Fans of baths alone, with no room that is brought air, are not counted here: what they take comes by the gaps.

### Ours beside EnergyPlus
The same day (36 C, clear, 39 or 38 north), the same people, curtains and U, ours over what EnergyPlus 24.2 says; worked by hand on 2026-12-31, not in CI. The ground counts nothing in both.

| Example | Worst hour, W: ours | EnergyPlus | Ratio | Ratio over the day |
|---|---|---|---|---|
| one room, window to the south | 651 | 547 | 1.19 | 1.06 |
| one room, window to the east | 740 | 694 | 1.07 | 1.04 |
| villa, all rooms | 5 906 | 4 663 | 1.27 | 0.97 to 1.24 by room |
| office, all rooms | 6 799 | 5 390 | 1.26 | 1.17 to 1.29 by room |

So ours is up to a third too much in the worst hour, more on a cool ground (1.5 for the villa with 10 C under it), and its worst hour may be some hours late. That leaves room for the moisture a unit takes out
too, which nobody has reckoned here.

## Files for other programs
`bimowl heat <model> --idf house.idf` writes input for [EnergyPlus](https://energyplus.net) 24.2, `--gbxml house.xml` the same building as [gbXML](https://www.gbxml.org) 6.01 for
the many programs of building services that read it.
```bash
energyplus -w Ankara.epw -d out house.idf
```
- Each room is a zone with what `--rooms` keeps it at and the air it changes, 3 W/m2 inside, warmed by an ideal source: no boiler, no cooling. Garages and the like
  are zones nobody heats; balconies are outside.
- Walls stand on their middle lines, parted where the room beside them changes, with windows and doors where they are; arcs go by chords of a metre. Floors and roofs are
  rectangles. What borders a place inside that is no room lets nothing through. Doors between rooms, skylights, neighbours and balconies as shade are left out.
- Layers keep their thickness, W/mK and weight; J/kgK are usual ones. A type with `u` is one layer without weight. Glass has the `g` of its type times the share of glass.
- Tried: examples house, villa, office, residential-6 and bend run without a severe error; all examples hold against the schemas 6.01 and 8.01 of gbXML, and outer walls add up to
  those of `bimowl heat` within 1 to 5 %.

### Ours beside EnergyPlus
kWh a year with the hours of Golden, Colorado, that come with EnergyPlus (cold, very sunny, 1829 m high); ours from the lines that `bimowl heat <file>.epw` prints:

| Example | Ours | EnergyPlus | Without sun, air of sea level: ours | EnergyPlus |
|---|---|---|---|---|
| one room, 27 m2 | 3 877 | 2 351 | 4 529 | 4 666 |
| villa | 24 956 | 13 893 | 36 202 | 37 797 |
| house, no insulation | 83 948 | 48 402 | 86 694 | 73 162 |

What goes out agrees within 4 % where walls are insulated. **The sun makes the difference:** we take 0.54 of it for trees, reveals and curtains, EnergyPlus shines on clean glass and
warms the walls outside too. With our 0.54 on the glass and air of sea level it says 22 805 for the villa. So where the sun is strong our number is much too high, and a file for
EnergyPlus is the better answer. Sun on upright panes, made from level ground, was held against the hours of five places in America: south 2 to 9 % too much over a year, east 9 to 26, north
4 to 13.

## What a certificate asks
Who makes an energy certificate (in Turkey an EKB with BEP-TR) draws the building once more over the plans and types the rest. `bimowl heat --areas` has it from the model, `--csv areas.csv` or
`--json` with one row for each entry: `entry,of,looks,value,unit,from`. It gives no class and sends nothing.

| Entry | From |
|---|---|
| `place`: latitude, longitude, north, climate zone | the `site` lines |
| `building`: homes, heated area | the rooms, between walls; garages and the like are left out |
| `building`: heated volume, envelope; A/V in the text | slabs without balconies times the height of the storey, or the outlines of the rooms if these are more; outer faces |
| `storey`: height of each with heated rooms | the levels |
| `area`, `glass`: of each part and type, by eighth of the compass, `up`, `down` or `earth` | where the outer side of its wall looks, with `north` of the site; a round wall by its pieces |
| `U`, `g` | the type, its layers, or a usual value: the column `from` tells which |
| `layer` in mm, `conducts` in W/mK, by number from outside or above | the type, `conducts` or a usual value |

Said to be missing, with the line that mends it: place, climate zone, U-values and `g` that are only usual ones. Never in a model: plot and address, year of the permit, boiler and fuel, hot
water, cooling, panels and heat pumps, cold bridges, shade of neighbours and trees; lamps and ducts are in `bimowl light` and `bimowl air`.

What is asked was gathered from papers on BEP-TR (areas, heated volume, A/V, storey height, U-values, systems; heated by the hour after EN ISO 13790) and not from its handbook, which could not be
opened: a certifier has not tried the table yet. The method of TS 825 may measure volume otherwise.

## Damp in a wall
In winter vapour goes outward through the layers. Where they are colder than the vapour bears, water stays between them; in summer it goes again.
```
wall               BR          0.41 gathers between brick and wool (max 1.0), dry again after 45 days
roof               S24         stays dry inside it
```
- The method is that of two periods (Glaser, DIN 4108-3): 90 days of 20 degrees inside with 1168 Pa of vapour and -5 outside with 321 Pa,
  then 90 days of 1200 Pa on both sides and 1700 Pa where the water is, 2000 Pa under a roof.
- At most 1.0 kg/m2 may gather, 0.5 where neither layer beside it takes up water, and 90 days have to dry it. `check` warns with W0616.
- `--damp` tells too where the inner face is under 12.6 degrees on such a day: there mould grows long before a wall is wet (DIN 4108-2).
- How much a layer holds vapour back is a number, mu: so many times as much as air of the same thickness. The list by word is in
  [LANGUAGE](LANGUAGE.md); `vapour brick 8` says another, `vapour foil sd 100` the metres of air that a foil is worth.
  Of two usual values the one counts that is worse: the lower inside of the water, the higher outside of it.
- Put a foil on the warm side, or the insulation outside.

## What it is checked against
The three examples of DIN 4108-3 as [ubakus.de](https://www.ubakus.de/berechnung-des-feuchteschutzes/) retells them:

| Example | Gathers, kg/m2 | Ours | Dry after days | Ours |
|---|---|---|---|---|
| wall of wood with wool | 0.269 | 0.270 | 36.7 | 36.9 |
| flat roof | 0.032 | 0.031 | 80 | 79 |
| old wall with wool inside | 0.872 | 0.869 | 24.5 | 23.0 |

The days of the last are 6 % off: there water lies in a zone and not in one plane, which we dry from its middle.

`--year` is held against a room worked out by hand (in the tests), and the share that is of use against the example of TABULA (a block of flats of 1958 to 1968: 0.94).

## What is left out of damp
Rain and splash, water built in, damp from the ground, wind through gaps in a foil, corners and other cold bridges, baths and pools, what a material
stores and draws. A roof that is planted or has its water above the insulation, and wood outside a tight layer, ask for a simulation hour by hour.

## Where the numbers come from
| Number | From | Sure? |
|---|---|---|
| pressures, days, limits, resistance of surfaces | DIN 4108-3 as ubakus.de tells it | read there; the text itself not |
| mu by word | ISO 10456 and DIN 4108-4 as the [German Wikipedia](https://de.wikipedia.org/wiki/Wasserdampfdiffusionswiderstand) prints them | read there; `glass` and metals as good as tight, `gravel`, `soil` a wide guess |
| 2.0e-10 kg/(m s Pa) through air | known by heart | the examples come out right with it |
| 0.6, 0.8 and 0.9 of the sun, 3 W/m2, 45 Wh/m2K, 0.34 Wh/m3K | TABULA, table 1 and chapter 2 | read there |
| a = 1 + hours/15 for months | EN ISO 13790, known by heart; TABULA has 0.8 + hours/30 for a whole season | the text itself not read |
| sun on a wall from sun on the ground | Liu and Jordan, Klein, Collares-Pereira and Rabl, known by heart | held against hours of weather, above |
| J/kgK of materials | ISO 10456, known by heart | the text itself not read |
| 12.6 degrees for mould | DIN 4108-2, known by heart | a common number |
