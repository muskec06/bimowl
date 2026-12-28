# Phase 21 / 04 — A house one can heat

**Goal:** The layers of walls, floors and roofs say how well a building keeps its warmth, and `check` says where it misses the limit of its place.

**To do**
- Heat conductivity of the materials we know, with their source; `U` of each outer wall, roof, ground floor, window and door from its layers and types; a value of one's own on the type.
- `bimowl heat <model>`: U-values with areas, the mean of the envelope, what loses most. Said to be a first estimate, no certificate (D-009).
- Limits by climate zone as rules one can set; those of TS 825 in `rules tr` as far as a public source can be read and named.
- `ThermalTransmittance` in the IFC; a column in the lists of types.
- Split into 04a (values and command) and 04b (limits, IFC, lists) if it gets long.

**Done when:** a wall and a roof computed by hand agree; the villa has its insulation.

**Out of scope:** Yearly demand, plant, condensation, thermal bridges, any certificate.
