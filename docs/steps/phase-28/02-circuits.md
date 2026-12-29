# Phase 28 / 02 — Circuits from a board

**Goal:** Sockets, lights and fixed connections of a home are told by circuit, without a line for each.

**To do**
- A piece `board` (shape `board`) beside the entrance, one per home, as the water has its meter.
- Circuits found from `bimowl_points::points`: a fixed connection alone, the kitchen's sockets, wet rooms, the other sockets and lights by neighbouring rooms, at most so many points each.
- How many points a circuit takes is a `rule` of the model, our usual number said as a guess (D-009). Found so far, second-hand: the Turkish rules for electricity in buildings, article 52, at most 9 lights or 7 sockets on a circuit of one phase, lights and sockets apart, washer, dishwasher and boiler each alone (a commentary of EMO quotes it; the text in force is to be read); DIN 18015-2 at least 3 circuits up to 50 m2 of a flat, 4 to 75, 5 to 100, 6 to 125, 7 above (a table of Hager). They go to `rules tr` and `rules de` with their source.
- `bimowl circuits`: per board one line each: name, rooms, points, what hangs on it. Homes without a board are told once.

**Done when:** the villa and `flats-40` have a table a reader can follow, tested; the same on every run.

**Out of scope:** Breakers and cable sizes as a design, cables' ways (03).
