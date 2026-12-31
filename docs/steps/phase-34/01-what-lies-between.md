# Phase 34 / 01 — What lies between

**Goal:** The model knows for each wall, slab, door and window which rooms it lies between.

**To do**
- `bimowl-geom` (or a crate of its own): for each piece of a wall the room on either side, for a slab the rooms below and above, m2 of each pair; outside and "nobody's" are sides too. One function that heat (which has a part of it), fire, sound and energy use.
- `bimowl show <id>` tells the sides of a wall; `bimowl qto --by between` adds up m2 by pair of uses and type.
- Homes and other parts: which wall is between two homes, a home and the stair, a home and a shaft.

**Done when:** areas of a flat building between homes agree with a count by hand, and `bimowl heat` gives the same numbers as before from the shared function.

**Out of scope:** Any rule or number of fire.
