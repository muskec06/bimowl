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
- The measure's unit must equal the item's unit.

A piece whose type says its own `price` (docs/LANGUAGE.md, Products) needs no lines here: it counts under
its `code`, unless a map of the book matches it.

Measures per kind (from `bimowl qto`):

| Kind | Measures |
| --- | --- |
| wall | length (m), height (m), gross_side_area, net_side_area (m2, one face), volume (m3), glass_area (m2), mullion_length (m), core_volume (m3) |
| slab, space | area (m2), perimeter (m), volume (m3); slab also core_volume (m3) |
| column, beam | count (pcs), length (m), volume (m3) |
| door, window, opening | count (pcs), area (m2) |
| stair | count, risers (pcs), length (m) |
| parking | count (bays), area (m2, without the aisle) |
| ramp | count, length (m, in plan), area (m2, in plan), volume (m3) |
| railing | length, height (m) |
| duct, pipe | length (m), surface (m2) |
| tray | length (m) |

Arithmetic: each element's quantity is rounded to 0.001 of its unit; an item's amount is
quantity × price, rounded to 0.01 once per item. Openings are already deducted from their
hosts and are never reported as unpriced.

Diagnostics: E0201 syntax, E0202 duplicate item, E0203 unknown item, E0204 unknown kind,
E0205 measure not available for the kind, E0206 unit mismatch or unknown unit, E0207
currency missing or conflicting, E0208 unreadable file; W0201 elements no map prices (one
per kind and type, or layer, with a count), W0202 a map that matches no element.

Export: `bimowl cost <model> --prices <book> --csv budget.csv --xlsx budget.xlsx`. The CSV
is UTF-8 with a byte-order mark and CRLF line ends (one row per item and a TOTAL row); the
XLSX has a "Budget" sheet (total as a SUM formula) and a "Takeoff" sheet (one row per
element, then one per layer or finish). Both are byte-identical across runs.
