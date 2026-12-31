# Phase 37 / 03b — Units that cool

**Goal:** Each room has a unit that fits what it needs cooled, and the W are held against EnergyPlus.

**To do**
- Units of `type item … cools <W>` against `bimowl_heat::cool`, sizes to choose from; a warning for one that is too small.
- `heat --cool` beside EnergyPlus once, by hand, with the file of 36/03 and the same clear day; the table in docs/HEAT.md.

**Done when:** a room with a unit too small is told; docs/HEAT.md says how far ours is off.

**Out of scope:** Moisture, chillers, ducts for cooled air, pipes of cooling agent.
