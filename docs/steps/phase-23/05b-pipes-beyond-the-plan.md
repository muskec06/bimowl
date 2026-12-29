# Phase 23 / 05b — Pipes beyond the plan

**Goal:** What the plan of the heating shows is in the other outputs too.

**To do**
- IFC: segments of 05a with axis, size and body in one `IfcDistributionSystem` for each boiler, and
  the radiators in it.
- `qto` and `cost` count the pipes by size with a price for a metre.
- Whether the floor over the slab is high enough for them (screed), and holes in bearing walls.

**Done when:** the metres in IFC, `qto` and `heat --pipes` are the same; the IFC of the villa is valid.

**Out of scope:** Reading them back from an IFC. Floor heating.
