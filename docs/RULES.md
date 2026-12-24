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
| shared stairs 1.20 m wide | PAİY 31(1)a | "1.20 metreden, diğer yapılarda 1.50 metreden" | `width`; a stair inside a home may be 1.00 m: write your own line |
| riser at most 180, tread at least 270, 2a+b 600 to 640 | PAİY 31(2)a, b | "2a+b= 60 ila 64 formülüne göre hesaplanır" | the flight as drawn; without a lift the riser is 160 at most |
| railings 1.10 m | PAİY 38(1) | "en az 1.10 metre yüksekliğe kadar" | the type |
| ramps for cars 20 %, 2.75 m wide, 2.10 m under beams | OY 5(1)h 4 to 6 | "rampa eğimi % 20'den fazla olamaz" | a public car park: 15 % |
| bays 2.40 x 4.90 m, aisle 6.00 m | OY 5(1)h 7, 9 | "bu ölçü 6,00 metreden az olamaz" | the row as written; the text asks the aisle of 6.00 m where cars turn |

## What it does not judge
- From the same texts, but the model does not say enough: entrance doors 1.50 m and doors of flats 1.00 m (39(1)b, c), lifts from four storeys on (34),
  ramps for people (30(12)), light shafts and air shafts (32), storey heights at most (28(1)), daylight for living rooms and bedrooms (32(1)),
  the number of parking places (OY annex 1), stretcher lifts, landings, winders.
- Fire (Binaların Yangından Korunması Hakkında Yönetmelik): ways to an exit, second stairs, protected stairs. bimowl measures no
  escape ways. A new regulation was published on 27.11.2026; its text was not read.
- Accessibility (TS 9111) is a standard one has to buy; not read. Earthquake, energy, zoning plans: nothing.

## Example: residential-6
The example with the line `rules tr`, answers written by a test:

```text
residential-6/floors/typical.bimowl:22:3 warning W0547 L00/stair/stair misses its rules: width 1100 mm (min 1200), tread 148 mm (min 270), two risers and a tread 496 mm (min 600) (×6)
  hint: change it, or write a line of your own: rule stair width min …, rule stair tread min …, rule stair step min … (PAİY 31(1)a, rules tr) (PAİY 31(2)b, rules tr)
residential-6/floors/typical.bimowl:59:53 warning W0547 L01/space/flat-1.bedroom misses its rules: net area 7.78 m2 (min 9) (×5)
  hint: change it, or write a line of your own: rule room area min … (PAİY 29(1), rules tr)
residential-6/floors/typical.bimowl:59:67 warning W0547 L01/space/flat-1.living misses its rules: net area 10.00 m2 (min 12) (×5)
  hint: change it, or write a line of your own: rule room area min … (PAİY 29(1), rules tr)
residential-6/floors/typical.bimowl:61:3 warning W0547 door type D80 (30, first L01/door/flat-1.hall-bath) misses its rules: clear width 700 mm (min 900), clear height 2050 mm (min 2100)
  hint: change it, or write a line of your own: rule door width min …, rule door height min … (PAİY 39(1)c, rules tr) (PAİY 39(1)a, rules tr)
residential-6/floors/typical.bimowl:65:53 warning W0547 L01/space/flat-3.bedroom misses its rules: net area 7.78 m2 (min 9) (×5)
  hint: change it, or write a line of your own: rule room area min … (PAİY 29(1), rules tr)
residential-6/floors/typical.bimowl:65:67 warning W0547 L01/space/flat-3.living misses its rules: net area 10.00 m2 (min 12) (×5)
  hint: change it, or write a line of your own: rule room area min … (PAİY 29(1), rules tr)
residential-6/main.bimowl:40:3 warning W0547 door type D90 (31, first L00/door/core) misses its rules: clear width 800 mm (min 900), clear height 2050 mm (min 2100)
  hint: change it, or write a line of your own: rule door width min …, rule door height min … (PAİY 39(1)c, rules tr) (PAİY 39(1)a, rules tr)
ok with 7 warnings: 7 levels, 145 walls, 32 slabs, 90 columns, 127 beams, 35 openings, 89 doors, 79 windows, 73 spaces, 6 stairs, 81 railings
```

So by these texts the flats are too small (a living room of 10 m2, a bedroom of 7.8 m2), the doors too narrow, and the stair is no
stair: bimowl draws one straight flight from floor to floor, and 3 m in one flight of that length are far too steep. A stair with a landing cannot be
written yet; until then the core has to leave room for it. The example keeps its sizes: it was drawn before the pack, and this is what the pack is for.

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
