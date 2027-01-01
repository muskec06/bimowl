Design a small drawing school from its brief alone (`brief.req`), as a new bimowl model in `main.bimowl`, so that its rooms
live from daylight:
- it stands at latitude 41.0, longitude 29.0, zone 3, on a plot with a street to the north; to the south, 8 m beyond the edge
  of the plot, a neighbour 30 m long, 12 m deep and 9 m high;
- two floors, `L00` and `L01`, and a flat roof; a stair; a structure that carries it;
- on each floor at least one studio (use `studio`) of 40 m2 or more, an office, a corridor and a wc;
- the rules for the light are in the model, so that `check` proves them: half of each studio has at least 3 % of the light
  outside, half of each office 1.5 %; each studio has at least 3 hours of sun on 21 March;
- lamps: 12 W of 1500 lm each where no other is named, and what the months bring there, kWh/m2 on level ground from January:
  50 70 115 145 185 200 215 190 150 100 60 45.
Finish when `check` has no warnings, `test . --final` ends with `done`, and say how many kWh a year the lamps take from 8 to 18
o'clock and how many of them daylight saves.
