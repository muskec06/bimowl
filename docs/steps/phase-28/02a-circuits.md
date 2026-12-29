# Phase 28 / 02a — Circuits from a board

**Goal:** Sockets, lights and fixed connections of a home are told by circuit, without a line for each.

**To do**
- A piece `fuseboard`, one per home, as the water has its meter.
- Circuits found from `bimowl_points::points`: a fixed connection alone, the kitchen's sockets, wet rooms, the other sockets and lights by neighbouring rooms, at most so many points each.
- `bimowl circuits`: per board one line each: name, rooms, points, what hangs on it. Homes without a board are told once.

**Done when:** the villa and `flats-40` have a table a reader can follow, tested; the same on every run.

**Out of scope:** Breakers and cable sizes as a design, cables' ways (03), numbers from a rule (02b).
