# Phase 8 / 01 — Railings and balconies

**Goal:** The parts that make a facade look like a building exist in the model, not only in a render.

**To do**
- `type railing R11 height 1100 post 50 every 1200 infill glass|bars material steel` and
  `railing R11 along …` / `from … to …` / `loop <region>` with the placements walls already have.
- `balcony B15 on 1 between A and B depth 1500 railing R11 [each bay]`: a slab outside the facade
  and its railing on the free sides, one line per facade, hosted by the level like a slab.
- IFC (`IfcRailing`, `IfcSlab`), GLB, plans and elevations, takeoff (railing m, balcony m2), cost,
  clash and lint rules; the IFC reader brings both back.
- `compare`: a balcony slab must not turn the facade behind it into an inner wall (`summary`).
- residential-6 gets balconies in its typical floor.

**Done when:** residential-6 has railed balconies in IFC, drawings and preview; goldens and evals
pass; push.

**Out of scope:** Curved railings, stair handrails (note them as open).
