From its brief (`brief.req`), as a new bimowl model in `main.bimowl`: design a house for a family of four in Ankara, two storeys and a flat roof, that keeps its warmth. Below a living room of at least
25 m2 with the dining table, a separate kitchen, a wc and a hall with the stair; above three bedrooms, a bath and a hall. No garage.
Turkish rules hold, and so do the U-values recommended for the place: Ankara lies in zone 4. The owner buys hollow brick that conducts
0.33 W/mK and windows and doors of which the maker gives a U-value of 1.3; say so in the model, so that nothing is guessed. The house
stands on ground that is level, 100 mm below the floor. Furnish the living room, the kitchen, the bedrooms, the bath and the wc.
Finish when `check` (without warnings), `test . --final` and `clash` are clean, and look at `./bw heat .` too: nothing in it may be over its limit or a usual value.
