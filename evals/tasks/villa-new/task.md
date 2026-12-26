Design a villa for one family from its brief (`brief.req`), as a new bimowl model in `main.bimowl`. It stands near Izmir (latitude 38.32,
longitude 26.30, zone 3) on a plot with a street along its north side. Ground floor: an entrance hall with the stair, a living room and a
kitchen that both open to the garden in the south through wide glass doors, a guest toilet and a laundry. Upper floor: a landing, three
bedrooms and a bathroom; a balcony on the south side that the bedrooms open to. Every bedroom has a window or a glass door. The stair ends at
the upper floor, under a flat roof with a parapet; a skylight in that roof lights the landing. Bearing walls of masonry on strip footings, the whole house one home.
Outside: a paved terrace along the south side before the glass, a pool beyond it, and a row of trees along the east side, none of
them in the way of another. Define a shot `garden` that looks at the house from the south over the pool. Finish when `check` (without
warnings), `test . --final` and `clash` are clean; the brief cannot see garden, skylight or shot, so look at `./bw stats .` too.
