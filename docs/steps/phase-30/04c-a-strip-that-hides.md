# Phase 30 / 04c — A strip that hides a run

**Goal:** The ceiling hangs low only where a pipe or duct is, and the program says where that would do.

**To do**
- `border north 600 drop 300`: along one side of the room only, in every output, read back from IFC.
- The checks of waste and ducts (W0592, W0599, notes) know that a run over a border is hidden by its drop.
- A hint where such a strip would hide all, and the rest of the room could stay high.

**Done when:** a hall under a bath is quiet with a strip, by hand in a test.

**Out of scope:** Two strips in one room, strips not along a wall.
