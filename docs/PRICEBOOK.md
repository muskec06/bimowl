# bimowl price book

A price book turns quantities (`bimowl qto`) into money (`bimowl cost`). It belongs to the
user: bimowl ships no real prices (D-015). One statement per line, words separated by
spaces, `"quoted text"` keeps spaces, `#` starts a comment. Sample: examples/sample.prices.

```
currency TRY                                   # required, once (imports must agree)
import "walls.prices"                          # another book, relative to this one
item CONC-WALL "Reinforced concrete walls" unit m3 price 4000
map  CONC-WALL wall material concrete measure volume
map  PLASTER   wall type W2* level L0* measure net_side_area
```
- `item <code> "<description>" unit <m|m2|m3|pcs> price <number>`: price per unit, at most
  two decimals. Codes are unique.
- `item <code> "<description>" unit <…> [price <number>] carbon <kg> [from "<source>"]`: kg of CO2 (equivalent) for
  one unit, as the user read it in a declaration of a maker or a database; less than nothing for what has taken some in.
  A book of carbon alone needs neither prices nor a currency. bimowl ships no values (D-329); those of the sample are made up.
- `energy heat|power carbon <kg for a kWh> [from "<source>"]`: what a year gives off (`bimowl carbon --years 50`): a kWh of heat as rooms
  get it, so the boiler or heat pump is in the value, and one of current.
- `map <code> <kind> [type <pat>] [level <pat>] [material <pat>] measure <measure>`: every
  element of that kind whose type, level and material match adds its measure to the item.
  Patterns use `*` for any text. An element may count toward several items (concrete and
  formwork, wall and plaster). Space type = usage; kinds without a type match type `-`.
  A room inside a space that the same map already prices (a room of a flat) is not priced again.
- `map <code> layer [on wall|slab|floor|walls|skirting|ceiling] [type <pat>] [level <pat>] [material <pat>]
  measure area|volume|length`: layers of walls and slabs beside their core (`on wall`, `on slab`; type =
  wall or slab type) and finishes of rooms (`on floor`, `walls`, `ceiling`; type = usage, area
  only; `skirting` only in length). Two sheets count twice in area. The core is priced as the wall or slab itself, whose `volume` here is that of the core. A room
  needs no price of its own when one of its finishes has one. Example: examples/office.
- `map <code> down <kind> …` (or `down layer …`) prices what is taken down in a model with a `works` line
  (docs/LANGUAGE.md), and only that; the other maps price what is built. A hole broken into a wall or slab is there
  twice, as that piece of the wall and as an `opening`: price one of them. Pipes and pieces that go need theirs too: examples/sample.prices. Example: tests/fixtures/refit/refit.prices.
- `map <code> hedge|fence|bed [material <pat>] measure <measure>`: rows of `site hedge`, `site fence` and `site bed`.
- `map <code> light measure count`: lamps of `site lights`.
- `map <code> tree measure count`: trees that name a `plant`; `map <code> hedge|bed measure plants`: what a hedge or a bed takes, where its line says how many.
- `map <code> terrace wall|guard|steps|drive|ramp|cut|fill [material <pat>] measure <measure>`: what terraces beside the
  building need (`site paving … level …`): walls that hold earth, guards, steps, drives, ramps for people, earth dug and filled in. They are on the
  plot: lines of their own marked `(site)`, even if the item is one of the building too, and `cost` says how much of the total
  they are. A book may have these lines for buildings without a terrace; they are not reported then.
- The measure's unit must equal the item's unit.

A piece whose type says its own `price` (docs/LANGUAGE.md, Products) needs no lines here: it counts under
its `code`, unless a map of the book matches it.

Measures per kind (from `bimowl qto`):

| Kind | Measures |
| --- | --- |
| wall | length (m), height (m), gross_side_area, net_side_area (m2, one face), volume (m3), glass_area (m2), mullion_length (m), core_volume (m3) |
| slab | area (m2), perimeter (m), volume (m3), core_volume (m3) |
| space | area (m2, to the middle of the walls where it is drawn so), net_area (m2, between the walls, without holes in the floor), high_area (m2, what of it is high enough under a slope), perimeter (m), volume (m3) |
| column, beam | count (pcs), length (m), volume (m3) |
| door, window, opening | count (pcs), area (m2) |
| stair | count, risers (pcs), length (m) |
| parking | count (bays), area (m2, without the aisle) |
| ramp | count, length (m, in plan), area (m2, in plan), volume (m3) |
| railing | length, height (m) |
| duct, pipe | length (m), surface (m2) |
| tray | length (m) |
| terrace wall | length (m), volume (m3) |
| terrace guard | length (m) |
| terrace steps | count, risers (pcs), length (m, in plan), area (m2, in plan) |
| terrace drive, terrace ramp | count, length (m), area (m2, in plan) |
| hedge, fence | length (m), without gates |
| bed | length (m), area (m2) |
| terrace cut, terrace fill | volume (m3), as it lies: not loosened |

Arithmetic: each element's quantity is rounded to 0.001 of its unit; an item's amount is
quantity × price, rounded to 0.01 once per item. Openings are already deducted from their
hosts and are never reported as unpriced.

## What a home is offered for
```
price home 60000 gross                       # a m2 of gross area, or of `net`
price home 75000 gross type E                # the last line that fits a home counts
price home 20000 balcony                     # a m2 of balcony or terrace; without it they are not counted
price home +1.5% storey                      # for each storey over the lowest one with homes
price home +5% looks s*                      # s, se or sw is among the sides it looks to
price home -5% level L00
price home round 1000                        # to the nearest thousand
```
Every line takes `type`, `level`, `rooms` (`rooms 2+1`) and `looks`, with `*` for any text; a home on two levels is on both. Price = (area × price + balcony ×
price) × (100 + all per cents that fit) / 100: per cents are added up, not multiplied. Areas are those of `bimowl homes`, to 0.01 m2.
`bimowl homes <model> --prices <book>` lists every home with what its price is made of, and the sum; `--csv` and `--json` have the same. `cost` and `schedule`
print the sum beside what the building costs, `compare` a row for each variant; `catalogue`, `catalogue --web` and `board` show the prices to buyers if given the book.
It is an estimate from your numbers and no valuation: bimowl has no prices, and what is left after the cost has no land, fees, taxes or interest in it.
Example with made-up numbers: examples/homes.prices.

## What stands when
```
week 6                                        # working days; 5 if nothing says
work frame    CONC-SLAB 160, CONC-COL 50, CONC-WALL 60       # items, and units done in a day
work walls    GYP-WALL 90   after frame gap 2                # once the frame is two storeys ahead
work facade   CURTAIN 110   after frame gap 3
work finishes SCREED 300, DOOR 12   after walls after facade
work lifts    LIFT 0.2      after frame all                  # once the whole frame stands
```
A `work` is one crew that goes up the building: it does its items on the lowest level that has any, then on the next. A level takes
the sum of quantity / units a day, rounded up to whole days. It starts when the crew is free and each work it waits for is
done on that level (`gap N`: also on N above it; `all`: everywhere); a work that has nothing on a level passes on what it waits
for itself. Two crews are two lines, or one line with twice the units.

`bimowl schedule <model> --prices <book> [-o plan.svg] [--json]` prints a bar for each work and the money of every four weeks,
which adds up to `bimowl cost`; the SVG has a row for each level. `bimowl preview <model> --week 20 --prices <book>` draws
what stands at the end of that week. Terraces are done with the lowest level. What has no price comes with the last work of its level. The units a day are yours: bimowl has none, and knows no
holidays, weather, curing or cranes.

Diagnostics: E0209 no `work` line, W0203 items that no work does; E0201 syntax, E0202 duplicate item, E0203 unknown item, E0204 unknown kind,
E0205 measure not available for the kind, E0206 unit mismatch or unknown unit, E0207
currency missing or conflicting, E0208 unreadable file; W0201 elements no map prices (one
per kind and type, or layer, with a count), W0207 an item without a price, W0202 a map that matches no element, W0204 homes without a price
for a m2, W0205 a `price home` line that fits no home.

`bimowl carbon <model> --prices <book> [--json]` adds up the kg by the same `map` lines: by item, for a m2 gross, and what is not
in it: items without a value, elements no item with a value takes. It is a sum of what the sources say and no certificate: whether
a value holds the making alone or a whole life is for the book.
`--years 50 [--hours 8-18]` adds what heating (`heat --year`), the air ducts bring, fans and lamps (`light --year`) give off by the `energy` lines; what the
model does not say enough for is named and left out.

`bimowl draw <model> --carbon --prices <book>` draws the table with a bar for each item; `require carbon <= 400 kg/m2` in a brief (docs/BRIEF.md) sets a limit.
`bimowl compare <model> --swap W30=W30T --prices <book>` shows what another type would change: cost, kg of CO2 and, with `site months`, the kWh of
heating, without writing anything; `--swap W30=W30T,S20=S22` changes two at once, a second `--swap` is a column of its own.

Export: `bimowl cost <model> --prices <book> --csv budget.csv --xlsx budget.xlsx`. The CSV
is UTF-8 with a byte-order mark and CRLF line ends (one row per item and a TOTAL row); the
XLSX has a "Budget" sheet (total as a SUM formula) and a "Takeoff" sheet (one row per
element, then one per layer or finish, then one per part of a terrace). Both are byte-identical across runs.
