# Phase 22 / 05a — Heat by room

**Goal:** What a room needs on the coldest day, as a first estimate.

**To do**
- `bimowl heat --rooms`: losses of each room through its own share of the envelope and to unheated neighbours, to the ground, and by air, at a design
  temperature the model says (`site cold -12`); `rule room temperature min`, `rule room air min`.
- Floor over open air held against the limit of roofs (open point of 21/04b).
- Sums by home and building; the total agrees with `bimowl heat`.

**Done when:** the villa has a figure for each room, checked by hand for two of them.

**Out of scope:** Radiators (05b), pipes, boilers, certificates, cooling.
