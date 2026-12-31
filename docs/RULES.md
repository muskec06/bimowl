<!-- SPDX-License-Identifier: AGPL-3.0-or-later -->
<!-- Copyright (C) 2026 Mustafa Keceli -->
# Rules of a country

`rules tr` in a model takes the limits of Turkish regulations that bimowl can measure. It is a file of ordinary `rule` lines
(`bimowl rules tr` prints it); a line of the model wins over the same line of the pack, and a hint names the article.

**This is no proof that a design meets the law.** It finds some faults early. What it does not look at is listed below, a
municipality may ask for more, and texts change: read the article before you rely on a number (D-009).

## What `rules tr` judges
Read on 24 December 2026 in the official consolidated texts:
**PAİY** [Planlı Alanlar İmar Yönetmeliği](https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.23722.pdf), changes up to 24.12.2026;
**EİTY** [the rules for electricity in buildings](https://www.mevzuat.gov.tr/mevzuat?MevzuatNo=10391&MevzuatTur=7&MevzuatTertip=5), articles 51 and 52 only, read on 29.12.2026;
**BGKKHY** the regulation on noise, see [Sound](#sound), read on 31.12.2026;
**BYKHY** [the fire regulation](https://www.mevzuat.gov.tr/MevzuatMetin/21.5.200712937.pdf), articles 24, 31 to 33, 38 to 41, 47, 48, annexes 3 to 5, version of 1.7.2025;
**OY** [Otopark Yönetmeliği](https://www.mevzuat.gov.tr/MevzuatMetin/yonetmelik/7.5.24408.pdf), changes noted up to 12.8.2023 (one of 27.12.2025
is said to touch article 10 and hospitals only; not read).

| Limit | Article | Said as | How bimowl measures |
| --- | --- | --- | --- |
| one living room 12 m2, 3.00 m wide | PAİY 29(1) | "1 oturma odası 3.00 metre 12.0 m2" | net of walls; the largest of a home counts, a home is what stands before the dot in `flat-1.living` |
| one bedroom 9 m2, 2.50 m | PAİY 29(1) | "1 yatak odası 2.50 metre 9.00 m2" | as above |
| kitchen 3.3 m2, 1.50 m; bath 3 m2, 1.50 m; wc 1.2 m2, 1.00 m | PAİY 29(1) | "1 tuvalet 1.00 metre 1.20 m2" | as above |
| halls and corridors 1.20 m | PAİY 29(3) | "Hol ve koridor genişlikleri 1.20 metreden az olamaz." | the way from door to door, round what stands there |
| rooms 2.60 m high | PAİY 28(4) | "iç yüksekliği, asma katlar hariç 2.60 metreden az olamaz" | clear, under ceiling and ducts |
| baths, wc, stores, passages 2.20 m | PAİY 28(5) | "iç yükseklik 2.20 metreye kadar düşürülebilir" | as above |
| doors 0.90 m wide, 2.10 m high | PAİY 39(1)a, c | "diğer mahallerin kapılarında 0.90 metreden az olamaz" | the size of the type less its frame |
| shared stairs and their landings 1.20 m | PAİY 31(1)a | "1.20 metreden, diğer yapılarda 1.50 metreden" | `width`, and the depth of the landing |
| 1.00 m for a stair inside a home | PAİY 31(1)a | "bağımsız bölüm içindeki merdivenler ise 1.00 metreden az olamaz" | a stair in a room of a home (`bimowl homes`); the article makes no exception for its steps |
| riser at most 180, tread at least 270, 2a+b 600 to 640 | PAİY 31(2)a, b | "2a+b= 60 ila 64 formülüne göre hesaplanır" | the flight as drawn |
| riser at most 160 without a lift | PAİY 31(2)a | "Asansörü olmayan binalarda basamak yüksekliği 0.16 metreden" | whether the model has a lift |
| at most 17 risers and 3.00 m without a landing | BYKHY 41(3), (6) | "17 basamaktan çok olmayan ve 4 basamaktan az olmayan aralıkla" | the longer flight; written for escape stairs, which shared stairs mostly are |
| a lift from 4 storeys on, two from 10 on | PAİY 34(1), (4) | "4 ve daha fazla olan binalarda ise asansör tesisi zorunludur" | storeys with rooms from the ground floor up; a house of one home needs none |
| 1.20 m free before its door | PAİY 34(2) | (sliding doors; 1.50 m before a leaf that swings out) | to the next wall or column, on every level |
| one car for a stretcher from 10 storeys on: 1.20 m, 2.52 m2, door 1.10 m | PAİY 34(5) | "alanı 2.52 m2'den" | each measure alone, on the best car |
| half of the lifts, one at least: car 1.20 m on its narrow side, 1.8 m2, door 0.90 m clear | PAİY 34(2) | "asansör kabininin dar kenarı 1.20 metre ve alanı 1.80 m2'den" | the type of the lift; the clear door is its size less the frame |
| railings 1.10 m | PAİY 38(1) | "en az 1.10 metre yüksekliğe kadar" | the type |
| ramps for cars 20 %, 2.75 m wide, 2.10 m under beams | OY 5(1)h 4 to 6 | "rampa eğimi % 20'den fazla olamaz" | a public car park: 15 % |
| bays 2.40 x 4.90 m, aisle 6.00 m | OY 5(1)h 7, 9 | "bu ölçü 6,00 metreden az olamaz" | the row as written; the text asks the aisle of 6.00 m where cars turn |
| baths and toilets have a window of 0.30 x 0.30 m, a shaft for air or a duct | PAİY 39(6), 32(9) | "net 0.30 metre x 0.30 metreden az olamaz", "havalandırma bacası ile veya mekanik havalandırma ile havalandırılması zorunludur" | the area of windows and doors to the open air, not their sides; W0598, `bimowl air`; that the shaft is 0.60 x 0.60 (32(3)) and serves four rooms of a storey at most (32(5)) is yours to see |
| at most 9 lights and 7 sockets on a circuit | EİTY 52(d)xiii | "bir fazlı devrelerde aydınlatma için 9, priz için 7'den fazla olmayacaktır" | places of sockets, two side by side count once; `bimowl circuits` keeps to it |
| two circuits of lights in a home | EİTY 52(d)xi | "Konutlarda en az iki adet aydınlatma linyesi bulunacaktır" | circuits are found, so they are made; W0596 where a home has one light only |

## What it does not judge
- EİTY: that the board of a home stands inside it (51(g); `bimowl circuits` says so where one stands on a landing), two sockets in a kitchen and in a living
  room over 20 m2 and one in other rooms and baths (52(c)viii, what `points` has by itself), circuits by load and voltage drop (52(d)xi, xii).
- From the same texts, but the model does not say enough: entrance doors 1.50 m and doors of flats 1.00 m (39(1)b, c), that a public building needs a lift
  from two storeys or 800 m2 on (34(4)), room left for a later lift with three storeys (34(1)), more than 20 flats, the emergency lift,
  ramps for people (30(12)), light shafts and the size of air shafts (32), storey heights at most (28(1)), daylight for living rooms and bedrooms (32(1)),
  the number of parking places (OY annex 1; write `rule cars`), winders.
- Fire and sound: see below what of it is judged and what is not.
- Accessibility (TS 9111) is a standard one has to buy; not read. Earthquake, energy, zoning plans: nothing.

## Fire
`rules tr` takes the regulation in force (2007/12937, **BYKHY**). A new one, Bina Yangın Yönetmeliği, was published on 27.11.2026 (Resmî Gazete 33443) and
takes its place on 1.1.2028; both were read on 31.12.2026. A model says how long its types hold (`fire REI 90 by "…"`) and how many people there are
(`people 10 m2 for office`): without minutes a note of `check` says that the rules of fire are not judged, without people nothing is said of widths.

| Limit | Article | How bimowl measures |
| --- | --- | --- |
| columns, beams, slabs 30, from 5 m on 60, from 21.5 m on 90, from 30.5 m on 120 | Ek-3/C, flats and offices | height from the ground to the level above the highest rooms; hotels, schools, shops, assembly and industry need 60 under 5 m too: write that line |
| walls between shop and home, round car parks and plant rooms 60, from 21.5 m on 90 | 24(2), Ek-3/B 6 | what lies between rooms (`bimowl qto --by between`); 90 is what the note allows for what bears nothing |
| stairwells 120, their doors 90, from 21.5 m on | 38(3), 47(3) | rooms called `stairwell`; lower buildings with protected stairs need them too (doors 60 up to 4 storeys) |
| compartments of offices 8000 m2, schools 6000, restaurants, galleries 4000, shops 2000 | Ek-4 | net area of rooms that burn together (`bimowl fire`); double or without limit with sprinklers |
| at most three storeys in one, from 21.5 m on, flats 30.5 | 24(4) | all storeys, though the text means those above that height |
| persons for each 500 mm: stairs 60, doors out 100; flats 30 and 50 | Ek-5/B | those of a level, each to its nearest exit |
| two exits over 50 persons, three over 500, four over 1000; flats two from 21.5 m on | 39(2), 48(5)b | on a level |
| two of them half the diagonal apart | 39(3) | diagonal of the corridors; 39(4) says half their length |
| dead end of a corridor 15 m | Ek-5/B | 20 with sprinklers |
| 45 m to a stair or outside for offices, schools, shops, restaurants | Ek-5/B, two ways | sprinklers 75, shops 60; where there is one way 15, sprinklers 30 and 25: `bimowl ways` tells which rooms have one, the rule for them is yours |
| doors out open outwards over 50 persons | 47(2) | the side its leaf turns to; `into outside` on its line |
| a protected stair over 50 persons on a level | 31(7) | half of them, so one of two |
| flats: one protected stair from 21.5 m on, two from 30.5 m on | 48(5)b, c | a stair whose compartment holds nothing but stairs |

**What the new regulation changes** in these limits: shafts 30, 60 or 120 by height (now 120), escape stairs 1000 wide at least (now 800), corridors 1200 wide and 2200
high (now 1100, 2100), schools 1500; two exits half a diagonal apart in every case (39/4); one door is enough for shops, offices and clinics of up to two storeys
with less than 50 people (32/4); hotel rooms 15 m2 a person (now 20). Minutes, areas of compartments, lengths of ways and the persons for each 500 mm are the
same in both. A building whose permit comes after 1.1.2028 needs these lines written, or a later pack.

**Not judged:** sprinklers (every limit is the one without them), the depth of basements and minutes in them, open car parks, fire lobbies and pressed air
(48(5)c, ç), smoke, lifts for the fire brigade, facades and roofs, materials, wards, hotels and industry beyond these lines, alarms and extinguishing.
Persons for each use by annex 5/A, for lines of your own: `people 10 m2 for office`, `people 1.5 m2 for classroom, restaurant, meeting`, `people 5 m2 for shop`,
`people 30 m2 for store, parking`; halls, classes and shows count net area, the other uses gross. **No word of this proves that a design meets the law** (D-009).

## Sound
**BGKKHY**: [Binaların Gürültüye Karşı Korunması Hakkında Yönetmelik](https://alomaliye.com/2017/05/31/binalarin-gurultuye-karsi-korunmasi-hakkinda-yonetmelik/) of 31.5.2017 with its
[annexes](https://www.resmigazete.gov.tr/eskiler/2017/05/20170531-7-1.pdf) and the [change of 31.5.2018](https://www.resmigazete.gov.tr/eskiler/2018/05/20180531-2.htm), which replaced
[table 3.5](https://www.resmigazete.gov.tr/eskiler/2018/05/20180531-2-1.pdf). New buildings need class C; a model says dB of its types (`sound Rw 54 C -1 Lnw 71 by "…"`), without any `check` notes that these rules are not judged.

| Limit, class C | Article | How bimowl measures |
| --- | --- | --- |
| between homes, or a home and what several share: DnT,w + C 52 dB; from shops, restaurants, plant 58 | Ek-3, table 3.4 | `bimowl sound`: what lies between and round it; the home listens, of two homes the smaller room |
| between the rooms of one home, to bedrooms and living rooms: 44 | table 3.4 | rooms called living, bedroom, bed, master, child, guest; a kitchen open to its living room is not told |
| schools, to class rooms and libraries: 52; from music, sports, workshops, plant 58 | table 3.4 | uses `classroom`, `class`, `library` |
| offices: 49 to open ones, 52 to meeting rooms; from plant 55 and 58 | table 3.4 | an `office` counts as an open one; between private ones write 52 |
| 14 dB less with a door between | article 11(3), changed in 2018 | wall and door together |
| steps: 54 dB from another home, class rooms, offices; 48 from shops, sports, plant; 62 within a home | table 3.5 of 2018 | L'nT,w in the room below, by the use of the one above |
| no loud room by a bedroom, class room, library, meeting room | Ek-2, table 2.1 | the plan alone, W0614; lifts, risers and baths of others are our own addition |

Work on standing buildings needs class D, which is 4 dB less strict: write those lines (`rule room sound min DnT 48 with C door 34 between home and others`).

**Not judged:** facades against noise from outside (table 3.1: one must know that noise), noise of machines and pipes (annex 4), echo in rooms (annex 6), hotels, dormitories, hospitals, special class rooms, steps heard beside and aslant, and who has to draw
up the acoustic report or project (article 5). The dB are a first estimate (docs/SOUND.md); the regulation wants a measurement or a calculation by an expert. **No word of this proves that a design meets the law** (D-009).

## Net and gross area of a home
`bimowl homes` measures by the definitions of PAİY 4(1)ğ, whether `rules tr` is in the model or not:

- **Gross**, 4(1)ğ 1: "Şaftlar, ışıklıklar, hava bacaları, galeri boşlukları hariç, bağımsız bölümün dış konturlarının çevrelediği alanı (Dış cephe
  haricindeki bölümlerdeki dış kontur, duvar orta aksı olarak belirlenir." So: to the outside of the facade, to the middle of a wall it shares with a
  neighbour, a corridor or a shaft beside it; holes in the floor are taken off. A column that stands out of the facade belongs to its outline.
- **Net**, 4(1)ğ 3: "İçerden bağlantılı piyesleri ile birlikte bağımsız bölümün içerisindeki boşluklar hariç, duvarlar arasında kalan temiz alanı".
  So: rooms less walls, columns, shafts and holes. The rooms add up to it; a garage and a plant room are measured
  but not in it, as the text says. Levels that a line joins are added, as the text says.
- Balconies and terraces are in neither and are printed on their own.

A room under a slope has its whole area in the net one; `homes`, the plan and the quantities also say how much of it is over 1.80 m high
(or what `rule room headroom min` says), and `rule room area min` looks at that part.

Not taken off, though the text does: plaster (up to 25 mm a face), what lies under 1.80 m below a stair. Walls are shared out in squares of
50 mm: straight ones come out exact, slanted ones within about 0.03 m2. The two sums with shares of common areas and with stores (2 and 4) are not computed.

By hand, flat-1 of examples/residential-6: 6.125 x 6.125 m from the outside of two facades to the middle of two walls, 0.125 m2 of columns
outside, less a shaft of 0.500 x 0.390 m: 37.45 m2 gross, as printed.

## What is built
`bimowl areas` adds up every level: under a floor or a roof to the outside of its walls, cellars too, and balconies and terraces (PAİY 4(1)oooo,
yapı inşaat alanı: "bütün katlarının alanını"). Holes over 12 m2 are courts and light wells and do not count; those of stairs, ramps, lifts
and shafts do. Each level is told apart in homes, rooms of no home, stairs, ramps, lifts and shafts. They take the walls as homes do above: all of a wall to the open air,
half of one between two of them. A core in a car park, a shaft in a room is taken off what it lies in, so that the parts add up to the level.
- `no name`: what no `space` and no `shaft` names, such as a corridor nobody wrote. Name it (`space corridor within …`): a permit asks what it is.
- An open gallery under a roof counts as roofed. What is laid on the ground (`site` terraces) is not in it, and a floor under a roof too low to
  stand in counts in full.
- How homes are told apart: docs/LANGUAGE.md, Homes. A gallery over a hall is in no home's area.
- What of it counts for the floor ratio is another question, answered next.

`draw --areas` puts all of it on sheets, SVG, PDF, DXF and DWG alike.

### Units
`areas --units` gives what PAİY 57(3) asks of each part one can own (bağımsız bölüm): net and gross as below, what goes with it (eklenti: rooms named after `with`), its part of
what is common (genel brüt: stairs, halls, shafts, plant, what no room names, shared out by gross area with balconies and stores), and all of it. The parts add up to
everything built. The text does not say by what the common area is shared out, nor whether a balcony is part of the gross area: here it stands beside it and counts in the total.
`shares 1000 by gross` proposes parts of the land, whole numbers that add up; units alike may differ by one, so choose a number the areas divide well. By law they go by
what each unit is worth (Kat Mülkiyeti Kanunu, which was not read for this): **it is a proposal for who writes the deed.**

## What counts for the floor ratio
```
rule ratio not stairs, lift, shaft                      # also ramp, balcony, and uses of rooms such as parking, plant
rule ratio not balcony max 20 percent of home           # of the net area of each home; or `max 70 m2` for all of it together
rule ratio not parking below ground apart               # only in cellars that lie in the ground on all sides; beside the line for all
rule ratio not all max 30 percent                       # what lines without `apart` leave out together
```
Without such a line every storey above ground counts and no cellar does. With one, everything `areas` finds counts, cellars and balconies too, less what
the lines leave out; `areas`, `stats`, the site plan and `require floor ratio` then say the same number. A part goes to one line, one with
`below ground` first. A cellar is below ground when the next floor lies at most 300 mm over the lowest ground beside it. The 30 percent are of what counts, not of
what a plan would allow (PAİY 5(8): "parselin toplam emsale esas alanının % 30’unu"), so a building that stays under its limit may be told a little too much.

`rules tr` has these lines (PAİY 5(8), 20(8), 21, 22, read 31.12.2026): balconies to 20 percent of the net area of a home, stairs, lifts and shafts, car parks and plant
rooms, 30 percent together; in cellars car parks, and stairs, lifts, shafts and plant, beside them. **It is a first count, not the one of a permit** (D-009). Not seen:
- shelters, a caretaker's flat, prayer and children's rooms, play and sports rooms, stores of flats in cellars: write a line for their use if they fit the articles;
- the smallest sizes to which lifts, shafts, stairs in cellars and escape stairs are free, twice the car park that is asked for, floors before the stair that belong to it;
- roof terraces of all, pergolas and pools in the garden, thick stone walls, floors for earthquake bearings, a garage inside a house (it counts with its home);
- what a plan or a town says instead.

## Earth, cars and trees
```
site pit room 800 slope 60 degrees       # room to work round what stands in the pit, and the slope of its sides from level; without `slope` upright
rule cars 1 for 3 homes up to 80 m2      # homes go to the line with the least that takes them, by gross m2; `1 for 1 home` takes the rest
rule cars 1 for 40 m2 of shop, office    # gross m2 of rooms of these uses
rule trees 1 for 30 m2                   # of the plot less what the building covers
```
`areas` ends with them (PAİY 57 asks the three sums of a permit: `--json` has them, `draw --areas` a table).
- **Earth:** at each place the pit goes down to the lowest that a footing, slab, wall or room near it needs, and up from there with the slope, round corners too. What the
  building fills, cellars with their air, does not go back. Earth is counted as it lies: on a lorry it is more. The earth of terraces is another sum (`stats`).
  Not seen: shoring, the pit of a lift, tanks, pipes and pools, what the soil really stands at (D-009).
- **Cars:** a part of a car is one more, once for the sum (OY 8(4)); bays are those of `parking`. `rules tr` has **no line for cars**: the numbers are in a table beside the
  regulation (annex 1) that was not read, and a town may ask more. Homes count by gross area (OY 8(3)).
- **Trees:** `rules tr` asks one for each 30 m2 (PAİY 23(6): "alanın her 30.00 m2’si için bir ağaç dikilir"); trees of `site trees` count. While none is drawn, `check` has a note and no warning. The text speaks of the ground the building
  stands on; bimowl takes what it covers, balconies too.

## Examples
examples/residential-6 has `rules tr` in its model, and `check` finds nothing against it: flats of 6 m by 6 m with a living room of 12.2 m2,
doors of 1000 mm (900 in the clear), a stair with a landing, a lift. Before that step it had 5.1 m deep flats and a stair of one steep flight.

The small house with the same line, answers written by a test:

```text
house/main.bimowl:41:3 warning W0547 door type D80 (5, first L00/door/to-kitchen) misses its rules: clear width 700 mm (min 900), clear height 2050 mm (min 2100)
  hint: change it, or write a line of your own: rule door width min …, rule door height min … (PAİY 39(1)c, rules tr) (PAİY 39(1)a, rules tr)
house/main.bimowl:48:3 warning W0547 L00/stair/stair misses its rules: riser 171 mm (max 160)
  hint: change it, or write a line of your own: rule stair riser max … (PAİY 31(2)a, rules tr)
ok with 2 warnings: 3 levels, 17 walls, 3 slabs, 1 opening, 6 doors, 11 windows, 7 spaces, 1 stair, 9 railings, 5 footings
note: rules of fire not judged, no type says how long it holds: `type column … fire R 60 by "…"`
note: rules of sound not judged, no type says its dB: `type wall … sound Rw 55 C -2 by "…"`
note: trees not judged, none is drawn and the rules ask 13: `site trees south every 5000`
```

The stair is one inside a home, where 1000 is enough; its steps are too high for a house without a lift, and the doors too narrow by this text.

## Warmth
`site climate 1` to `6` with `rules tr` takes the U-values that TS 825:2024 recommends, in W/m2K:

| Zone | wall | roof | floor | window |
| --- | --- | --- | --- | --- |
| 1 (Antalya) | 0.45 | 0.35 | 0.40 | 1.8 |
| 2, 3 (İstanbul: 3) | 0.40 | 0.30 | 0.35 | 1.8 |
| 4 (Ankara) | 0.35 | 0.25 | 0.30 | 1.8 |
| 5, 6 (Erzurum: 6) | 0.25 | 0.20 | 0.25 | 1.8 |

They were read on 28 December 2026 in a presentation of [İZODER](https://www.izoder.org.tr), the association of insulation makers; the standard has to
be bought and was not read. The zone of any other province is yours to look up. A floor over open air is held against the line for roofs,
glass walls against that for windows. What a permit asks for is the heat a building needs in a year, with thermal bridges and moisture:
nothing here works that out. `bimowl heat` lists the values (docs/LANGUAGE.md, Heat).

## How far to a stair
`bimowl ways <model>` walks from the farthest point of each room (400 mm off the walls, as article 32(6) says) round walls and holes to
the nearest stair or outside, and counts the ways there are; `--rooms` lists each room. `rules tr` takes the longest of
annex 5/B (see Fire); a stricter line is yours to write:

`rule room way max 30000 for office by "BYKHY annex 5/B, one way, sprinklers"`. In flats the way counts from the door of the flat (article 48(4)
speaks of it; bimowl measures from the farthest room, which is longer). A stair is taken as an exit whether it is a protected one or not (`rule exit protected`).

## What `rules de` judges
Circuits of homes: at least 3 for lights and sockets, 4 over 50 m2 net, 5 over 75, 6 over 100, 7 over 125, machines besides. The numbers are of
DIN 18015-2:2021-10 as [a table of Hager](https://hager.com/de/wissen/normen/din-18015) has them; the standard itself was not read.
Air out of kitchens, baths and toilets without a window: 40, 40 and 20 m3 an hour where a fan runs 12 hours a day or more, from table 1 of the
[Richtlinie über die Lüftung fensterloser Küchen, Bäder und Toilettenräume in Wohnungen](https://www.verkehrsministerium.bayern.de/assets/stmi/buw/baurechtundtechnik/27_richtlinie-lueftung-fensterloser-kuechen-baeder-toiletten.pdf)
as Bavaria publishes it (60, 60 and 30 for a fan one switches; 200 for a kitchen while one cooks). Stairs, fire and the size of rooms are
matters of each Land's building code and are not in the pack.

## Your own pack
A file with `rule` lines, imported: `import "../office-rules.bimowl"`. `by "…"` at the end of a line comes back in the hint.

```
rule room area min 14 for one living by "our standard, 3.2"
rule door width min 1000 for D110
rule stair width min 1500
rules tr
```

## Prices
No official unit prices come with bimowl: whether the price books of the ministry may be passed on was not settled (a search of 24.12.2026 found no
terms). Write your own book (docs/PRICEBOOK.md); an item can carry the official number as its code: `item <number> "…" unit m3 price …`.

Turkish programs for estimates and progress payments (AMP and others) work with an item number and a quantity. bimowl writes both:
`bimowl cost … --csv` and `--xlsx`. Whether one of them reads our file as it is has not been tried.
