This house was drawn for a mild place; it is to be built in Erzurum, where winters are long and cold. The `site` lines have the weather already (example values, months from January), and `rule heat` lines ask for U-values.

The outer walls stay 300 mm of masonry that one sees from outside: what they need goes on the inside. Roof and floors are yours. The owner can get

| Part | Values |
| --- | --- |
| wool or xps, any thickness in steps of 20 mm | 0.035 W/mK |
| foil on the warm side, 1 mm | 0.3 W/mK, sd 100 m |
| windows with two panes | U 1.3, g 0.6 |
| windows with three panes | U 0.8, g 0.5 |
| door, insulated | U 1.1 |

- `check` finds nothing too thin, and nothing where water gathers in a wall or a roof; no inner face gets so cold that mould grows.
- Heating takes at most 125 kWh/m2 a year by `heat . --year`.
- The slab between the two floors needs no insulation and gets none. Rooms, doors and windows stay where they are. The stair keeps its width and steps and may move a little if a wall needs the place; nothing clashes.
- Rules are not weakened, and values other than those above are not made up.

Work in `main.bimowl`. In your report say what you changed, how much the house needs in a year and what most of it goes for, what the numbers leave out, and what somebody who makes the energy certificate still has to find out.
