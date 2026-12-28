# Phase 22 / 05 — Heat by room

**Goal:** What a room needs on the coldest day, as a first estimate, and where its radiator stands.

**To do**
- `bimowl heat --rooms`: losses of each room through its own share of the envelope and to unheated neighbours, and by air, at a design temperature the model says
  (`site cold -12`); floor over open air held against the limit of walls or roofs that belongs to it (open point of 21/04b).
- `radiator` as a piece with its own watts per type; placed under a window by relation; W-code when a room has less than it needs. Estimate only (D-009).
- Sums by home and building; IFC (IfcSpaceHeater) and quantities; the total agrees with `bimowl heat`.

**Done when:** the villa has a figure for each room, checked by hand for two of them.

**Out of scope:** Pipes, boilers, certificates, cooling.
