# Phase 8 / 01c — Preview order

**Goal:** The SVG preview shows what a viewer would see. Today faces are painted in the order of
their centre depth, so partitions of the top floor show through the roof of residential-6 and
floors cover the walls in front of them (found in 01b; it was there before).

**To do**
- Work out per pixel which face is in front, and paint every face before the ones that hide it;
  drop faces nobody sees (this replaces the pixel culling of D-025).
- A test that compares the painted picture with the per-pixel answer on the three examples.
- tower-30 stays under 500 KB and about as fast as today.

**Done when:** wrong pixels only in thin strips where solids run into each other, on the three
examples; push.

**Out of scope:** Shadows, perspective, transparency.
