Design a small block of flats for a building permit from its brief (`brief.req`), as a new bimowl model in `main.bimowl`. The plot is 30 m from west
to east and 30 m from north to south, 900 m2; a street runs along its south side. Three storeys with two flats each on either side of a landing with a
stair; no lift, no cellar. Each flat has a living room with a balcony to the south, a kitchen, two bedrooms, a bath and a hall; every room but
the hall and the bath has a window. A concrete frame, an insulated outer wall of layers, an insulated roof and floor on the ground, its foundation, a flat roof with
a parapet. The town says, and the model has to say it too: of what is built stairs do not count for the floor ratio, balconies do not count up to 20 percent
of the net area of their flat, both together at most 30 percent; one car for each flat; one tree for each 50 m2 of plot beside the building. So draw
the bays, on the plot north of the building, and the trees. The pit is dug with 600 mm to work in and sides of 60 degrees. The land is shared out in 600 parts by
gross area. Finish when `check` (without warnings), `test . --final` and `clash` are clean; the brief cannot see cars, trees, earth or shares, so
look at `./bw areas .` and `./bw areas . --units` too.
