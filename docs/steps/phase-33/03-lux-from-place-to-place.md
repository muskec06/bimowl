# Phase 33 / 03 — Lux from place to place

**Goal:** How bright it is here, not only on the mean.

**To do**
- A crate for the sums (`bimowl-lux`): a net of points on the table height of a room (0.5 m from the walls, step by the size of the room), direct light of each lamp by its candela, distance and angle; a lamp without a file shines by the cosine.
- Lines and panels are cut into pieces that are small against their distance. What stands in the way: walls of rooms that are not convex, columns; furniture not.
- What surfaces give back: floor, ceiling and walls cut into patches that light one another until nothing changes, by the colours the model has. The mean has to agree with `bimowl light` of now for even lamps.
- `bimowl light --points [room]`: least, mean, most and evenness (least by mean) for each room; `rule room light even 0.4 for office` checks it.
- Same input, same bytes: no order of threads in a sum.

**Done when:** one lamp over a point agrees with the formula by hand to 0.1 %, a room of even walls with the closed form of a sphere or cube to 2 %, and the house takes less than 5 s.

**Out of scope:** Glare, daylight, light through open doors.
