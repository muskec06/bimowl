# Phase 10 / 00b — Labels that do not collide

**Goal:** A plan opened in CAD reads without moving texts by hand.

**Seen (2026-12-22, owner's AutoCAD 2024, residential-6 L01):**
- window tags on the west side lie on the room names (F15 over "bedroom");
- the flat's own label crosses doors of its rooms, door tags lie on door leaves and room names;
- narrow dimensions print over each other (250 beside 875);
- "corridor" lies on a column and "UP" on the core wall.

**To do**
- In bimowl-draw, so that SVG and DXF both gain: tags and room labels take the first free place of
  a few fixed ones (deterministic, D-011); narrow dimension texts step aside or onto a second row.
- A flat split into rooms gets its label where no door or wall is, or a smaller one line.
- A test that counts overlapping text boxes; target 0 on the three examples, or the rest named.

**Done when:** the count is in the test, a picture was looked at, dxf-check passes; push.

**Out of scope:** Furniture, new sheet layouts, title blocks.
