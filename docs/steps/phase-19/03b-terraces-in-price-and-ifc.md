# Phase 19 / 03b — Terraces in the price and the IFC

**Goal:** What a terrace costs, and terraces in the model one hands over.

**To do**
- Terraces in the price: walls (`map … terrace wall`), guards, steps and drives, earth dug and filled; in the spreadsheet too. They belong to the site, not to the building: a line of their own, not in the price for a m2 of floor.
- Walls, railings, steps and drives in the IFC, in the site and not in a storey; `import` reads them back.
- Guards beside steps are one sloped line, not a piece for each tread (`terraces.rs`, `way`).

**Done when:** the numbers of `slope` (03a, counted by hand) are the same in `qto`, the spreadsheet and the IFC read back.

**Out of scope:** Strength of the walls (D-009); drainage.
