# Phase 8 / 01a — Railings

**Goal:** Railings are elements of the model, in every output. (Step 01 was split: balconies are 01b.)

**To do**
- `type railing R11 height 1100 post 40 every 1200 infill bars|glass|open material steel` and
  `railing R11 along …` / `from … to …` / `loop <region>` with the placements walls already have.
- IFC (`IfcRailing`), GLB, plans and elevations, takeoff (m), cost; the IFC reader brings it back;
  lint: a railing without a floor beside it.

**Done when:** a model with the three infills passes the IFC, round-trip and DXF oracles; goldens; push.

**Out of scope:** Balconies (01b), curved railings, stair handrails (note them as open).
