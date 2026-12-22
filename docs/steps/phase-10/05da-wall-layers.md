# Phase 10 / 05da — Walls and slabs of layers, rooms with finishes: language and quantities

**Goal:** Say what a wall is made of, not only how thick it is: render, insulation, brick, plaster,
boards on studs. One line, and quantities, cost, weight, IFC and drawings follow.

**Why:** The famous buildings of 05c (docs/reports) all failed here: a wall has one material, so
plaster, boards, paint and cladding are colours and never quantities.

**Done here (split: the visible part is 05db)**
- `type wall … layers render 20, wool 80, masonry 200, plaster 15`, `board 12.5 x2`, `stud 75 wool`;
  slabs from the top down. Thickness is the sum; the thickest layer that can carry is the core.
- `finish <use>, … floor tile walls paint ceiling board drop 400`: areas from the room, walls less
  what stands in front of them, doors, windows and openings.
- `qto --by layer`, `core_volume`, `map … layer [on …]` in price books, weights layer by layer,
  pre-sizing by the core, IfcMaterialLayerSet with every layer out and back in.
- examples/office: checked against IfcOpenShell, the Khronos validator and by hand.

**Out of scope:** Thermal, sound or fire values; brackets, anchors, studs one by one.
