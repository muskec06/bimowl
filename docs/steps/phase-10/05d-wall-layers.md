# Phase 10 / 05d — Walls and slabs of layers, rooms with finishes

**Goal:** Say what a wall is made of, not only how thick it is: render, insulation, brick, plaster,
boards on studs. One line, and quantities, cost, weight, IFC and drawings follow.

**Why:** The famous buildings of 05c (docs/reports) all failed here: a wall has one material, so
plaster, boards, paint and cladding are colours and never quantities.

**To do**
- `type wall EXT layers render 20, wool 80, masonry 200, plaster 15`: from outside to inside; the
  thickness is the sum. `type wall P1 layers board 12.5 x2, stud 75 wool, board 12.5 x2`.
  The core (the layer that bears: concrete, masonry, stud) decides load path and clash material.
- `type slab` the same, from the top down: `layers tile 15, screed 50, concrete 200, plaster 10`.
- `finish <space type> floor tile walls paint ceiling board drop 400`: what a room wears; areas from
  the room, less its openings. The ceiling void is what phase 11 needs.
- Take-off and price book by layer; weights by layer; IfcMaterialLayerSet with all layers; layer
  lines in plans at 1:50; faces of the outer and inner layer in GLB and preview.

**Done when:** one example has layered walls, partitions and finishes; the sums of the layers equal
the wall; IDS and IFC checks pass; push. If too big: NNa language and quantities, NNb IFC and drawings.

**Out of scope:** Thermal, sound or fire values; brackets, anchors, studs one by one.
